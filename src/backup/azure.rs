// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Minimal Azure Blob Storage client for off-cluster backups, the counterpart of
//! [`super::s3::S3Client`]: block-blob uploads (Put Block / Put Block List), HEAD, and
//! whole or streamed reads. Requests are signed with the storage account's Shared Key.
//!
//! Differences from S3 that the caller does not see: there is no "create upload" call
//! (blocks are staged until the list is committed) and no abort (staged blocks that are
//! never committed are discarded by Azure after seven days), and a blob cannot be locked
//! per object through this client; use a container immutability policy instead.

use super::s3::sigv4::{hmac_sha256, uri_encode};
use super::s3::{xml_tag, ObjectMeta, PreparedRequest};
use anyhow::{anyhow, bail, Context, Result};
use base64::Engine;
use chrono::{DateTime, Utc};

/// Storage service version sent with every request (fixed, so signatures are stable).
pub const API_VERSION: &str = "2023-11-03";

#[derive(Clone)]
pub struct AzureConfig {
    /// `https://<account>.blob.core.windows.net`, or a path-style emulator URL such as
    /// `http://azurite:10000/devstoreaccount1`.
    pub endpoint: String,
    pub account: String,
    pub container: String,
    /// The account key, base64 as shown in the portal.
    pub account_key: String,
}

impl std::fmt::Debug for AzureConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AzureConfig")
            .field("endpoint", &self.endpoint)
            .field("account", &self.account)
            .field("container", &self.container)
            .field("account_key", &"<redacted>")
            .finish()
    }
}

pub struct AzureClient {
    cfg: AzureConfig,
    key: Vec<u8>,
    http: reqwest::Client,
}

/// Block id for part `number`: base64 of a fixed-width counter (Azure needs equal-length ids).
pub fn block_id(number: u32) -> String {
    base64::engine::general_purpose::STANDARD.encode(format!("{number:08}"))
}

/// The `Put Block List` body committing blocks in order.
pub fn block_list_body(parts: &[(u32, String)]) -> String {
    let mut s = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?><BlockList>");
    for (_, id) in parts {
        s.push_str(&format!("<Latest>{id}</Latest>"));
    }
    s.push_str("</BlockList>");
    s
}

fn azure_error(status: reqwest::StatusCode, body: &str) -> anyhow::Error {
    let code = xml_tag(body, "Code").unwrap_or("Unknown");
    let msg = xml_tag(body, "Message").unwrap_or("");
    // The message runs on to a RequestId/Time line; the first line is the useful part.
    anyhow!(
        "Azure Blob error {status}: {code} {}",
        msg.lines().next().unwrap_or("")
    )
}

/// The Shared Key string to sign (exported for tests). `headers` are the request headers
/// as sent, lower-cased by the caller; only `x-ms-*`, `content-type` and `content-length`
/// matter. `resource_path` is the URL path exactly as sent (already percent-encoded).
pub fn string_to_sign(
    method: &str,
    account: &str,
    resource_path: &str,
    query: &[(String, String)],
    headers: &[(String, String)],
    content_length: usize,
) -> String {
    let get = |n: &str| {
        headers
            .iter()
            .find(|(k, _)| k == n)
            .map(|(_, v)| v.as_str())
            .unwrap_or("")
    };
    let mut canon_headers: Vec<(String, String)> = headers
        .iter()
        .filter(|(k, _)| k.starts_with("x-ms-"))
        .map(|(k, v)| (k.clone(), v.trim().to_string()))
        .collect();
    canon_headers.sort();
    let canon_headers: String = canon_headers
        .iter()
        .map(|(k, v)| format!("{k}:{v}\n"))
        .collect();

    let mut q: Vec<(String, String)> = query
        .iter()
        .map(|(k, v)| (k.to_ascii_lowercase(), v.clone()))
        .collect();
    q.sort();
    let mut resource = format!("/{account}{resource_path}");
    for (k, v) in q {
        resource.push_str(&format!("\n{k}:{v}"));
    }

    let len = if content_length == 0 {
        String::new()
    } else {
        content_length.to_string()
    };
    // VERB, Content-Encoding, Content-Language, Content-Length, Content-MD5, Content-Type,
    // Date (empty: x-ms-date is used), If-Modified-Since, If-Match, If-None-Match,
    // If-Unmodified-Since, Range.
    format!(
        "{method}\n\n\n{len}\n\n{}\n\n\n\n\n\n\n{canon_headers}{resource}",
        get("content-type")
    )
}

impl AzureClient {
    pub fn new(cfg: AzureConfig) -> Result<Self> {
        let key = base64::engine::general_purpose::STANDARD
            .decode(cfg.account_key.trim())
            .context(
                "the Azure account key is not valid base64 (copy it from the portal as shown)",
            )?;
        let ep = cfg.endpoint.trim_end_matches('/');
        if !(ep.starts_with("https://") || ep.starts_with("http://")) {
            bail!("Azure endpoint must start with http:// or https://");
        }
        let http = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(15))
            .timeout(std::time::Duration::from_secs(600))
            .build()
            .context("build http client")?;
        Ok(Self { cfg, key, http })
    }

    /// Path part of the endpoint (empty for `https://acct.blob.core.windows.net`, the account
    /// name for a path-style emulator URL).
    fn base_path(&self) -> String {
        let ep = self.cfg.endpoint.trim_end_matches('/');
        let rest = ep.split_once("://").map(|x| x.1).unwrap_or(ep);
        match rest.find('/') {
            Some(i) => rest[i..].to_string(),
            None => String::new(),
        }
    }

    /// `scheme://host[:port]` of the endpoint, without any path.
    fn origin(&self) -> String {
        let ep = self.cfg.endpoint.trim_end_matches('/');
        let base = self.base_path();
        ep[..ep.len() - base.len()].to_string()
    }

    /// Build and sign a request for `blob` (relative to the container).
    pub fn prepare(
        &self,
        method: &'static str,
        blob: &str,
        query: &[(String, String)],
        extra_headers: &[(String, String)],
        content_length: usize,
        now: DateTime<Utc>,
    ) -> Result<PreparedRequest> {
        if blob.is_empty() || blob.starts_with('/') || blob.contains("..") {
            bail!("invalid object key '{blob}'");
        }
        let path = format!(
            "{}/{}/{}",
            self.base_path(),
            self.cfg.container,
            uri_encode(blob, false)
        );
        let mut headers: Vec<(String, String)> = extra_headers
            .iter()
            .map(|(k, v)| (k.to_ascii_lowercase(), v.clone()))
            .collect();
        headers.push((
            "x-ms-date".into(),
            now.format("%a, %d %b %Y %H:%M:%S GMT").to_string(),
        ));
        headers.push(("x-ms-version".into(), API_VERSION.into()));
        let sts = string_to_sign(
            method,
            &self.cfg.account,
            &path,
            query,
            &headers,
            content_length,
        );
        let sig = base64::engine::general_purpose::STANDARD
            .encode(hmac_sha256(&self.key, sts.as_bytes()));
        headers.push((
            "authorization".into(),
            format!("SharedKey {}:{sig}", self.cfg.account),
        ));
        let mut url = format!("{}{}", self.origin(), path);
        if !query.is_empty() {
            let q: Vec<String> = query
                .iter()
                .map(|(k, v)| format!("{}={}", uri_encode(k, true), uri_encode(v, true)))
                .collect();
            url.push('?');
            url.push_str(&q.join("&"));
        }
        Ok(PreparedRequest {
            method,
            url,
            headers,
        })
    }

    async fn send(
        &self,
        method: &'static str,
        blob: &str,
        query: &[(String, String)],
        extra: &[(String, String)],
        body: Vec<u8>,
    ) -> Result<reqwest::Response> {
        let prepared = self.prepare(method, blob, query, extra, body.len(), Utc::now())?;
        let m = reqwest::Method::from_bytes(method.as_bytes())?;
        let mut req = self.http.request(m, &prepared.url);
        for (k, v) in &prepared.headers {
            req = req.header(k, v);
        }
        req = req.body(body);
        req.send().await.with_context(|| format!("{method} {blob}"))
    }

    async fn ok_or_err(resp: reqwest::Response) -> Result<reqwest::Response> {
        if resp.status().is_success() {
            return Ok(resp);
        }
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        Err(azure_error(status, &body))
    }

    fn etag(resp: &reqwest::Response) -> String {
        resp.headers()
            .get("etag")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .trim_matches('"')
            .to_string()
    }

    /// Upload a small blob in one request.
    pub async fn put_object(&self, key: &str, body: Vec<u8>, content_type: &str) -> Result<String> {
        let extra = [
            ("x-ms-blob-type".to_string(), "BlockBlob".to_string()),
            ("content-type".to_string(), content_type.to_string()),
        ];
        let resp = self.send("PUT", key, &[], &extra, body).await?;
        Ok(Self::etag(&Self::ok_or_err(resp).await?))
    }

    /// Nothing to start on Azure: blocks are staged under the blob name. The returned id is
    /// a placeholder kept so callers share one flow with S3.
    pub async fn create_multipart(&self, _key: &str) -> Result<String> {
        Ok("azure-block-blob".into())
    }

    /// Stage block `number` (1-based). Returns its block id, which `complete_multipart` needs.
    pub async fn upload_part(&self, key: &str, number: u32, body: Vec<u8>) -> Result<String> {
        let id = block_id(number);
        let q = [
            ("comp".to_string(), "block".to_string()),
            ("blockid".to_string(), id.clone()),
        ];
        let resp = self.send("PUT", key, &q, &[], body).await?;
        Self::ok_or_err(resp).await?;
        Ok(id)
    }

    pub async fn complete_multipart(&self, key: &str, parts: &[(u32, String)]) -> Result<()> {
        let q = [("comp".to_string(), "blocklist".to_string())];
        let extra = [("content-type".to_string(), "application/xml".to_string())];
        let resp = self
            .send("PUT", key, &q, &extra, block_list_body(parts).into_bytes())
            .await?;
        Self::ok_or_err(resp).await?;
        Ok(())
    }

    /// Staged blocks are discarded by Azure if never committed; there is nothing to call.
    pub async fn abort_multipart(&self, _key: &str) -> Result<()> {
        Ok(())
    }

    /// `None` when the blob does not exist.
    pub async fn head_object(&self, key: &str) -> Result<Option<ObjectMeta>> {
        let resp = self.send("HEAD", key, &[], &[], Vec::new()).await?;
        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let resp = Self::ok_or_err(resp).await?;
        let h = resp.headers();
        let get = |n: &str| h.get(n).and_then(|v| v.to_str().ok()).map(String::from);
        Ok(Some(ObjectMeta {
            size: get("content-length")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0),
            etag: Self::etag(&resp),
            checksum_sha256: None,
            retain_until: get("x-ms-immutability-policy-until-date"),
            lock_mode: get("x-ms-immutability-policy-mode"),
        }))
    }

    pub async fn get_object(&self, key: &str) -> Result<Vec<u8>> {
        let resp = self.get_object_response(key).await?;
        Ok(resp.bytes().await?.to_vec())
    }

    pub async fn get_object_response(&self, key: &str) -> Result<reqwest::Response> {
        let resp = self.send("GET", key, &[], &[], Vec::new()).await?;
        Self::ok_or_err(resp).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn client(endpoint: &str) -> AzureClient {
        crate::tls_provider::install_default();
        AzureClient::new(AzureConfig {
            endpoint: endpoint.into(),
            account: "acct".into(),
            container: "vm-backups".into(),
            account_key: base64::engine::general_purpose::STANDARD.encode(b"0123456789abcdef"),
        })
        .unwrap()
    }

    fn at() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 20, 10, 30, 0).unwrap()
    }

    #[test]
    fn block_ids_have_equal_length_so_azure_accepts_them() {
        assert_eq!(block_id(1).len(), block_id(49_999).len());
        assert_ne!(block_id(1), block_id(2));
        let raw = base64::engine::general_purpose::STANDARD
            .decode(block_id(7))
            .unwrap();
        assert_eq!(raw, b"00000007");
    }

    #[test]
    fn block_list_commits_blocks_in_part_order() {
        let body = block_list_body(&[(1, "AAA=".into()), (2, "BBB=".into())]);
        assert!(body.contains("<Latest>AAA=</Latest><Latest>BBB=</Latest>"));
        assert!(body.starts_with("<?xml"));
    }

    #[test]
    fn string_to_sign_follows_the_shared_key_layout() {
        let headers = vec![
            ("x-ms-version".to_string(), API_VERSION.to_string()),
            (
                "x-ms-date".to_string(),
                "Sun, 20 Dec 2026 10:30:00 GMT".to_string(),
            ),
            ("x-ms-blob-type".to_string(), "BlockBlob".to_string()),
            ("content-type".to_string(), "application/json".to_string()),
        ];
        let sts = string_to_sign(
            "PUT",
            "acct",
            "/vm-backups/a/b.json",
            &[
                ("comp".into(), "block".into()),
                ("BlockId".into(), "QQ==".into()),
            ],
            &headers,
            12,
        );
        assert_eq!(
            sts,
            format!(
                "PUT\n\n\n12\n\napplication/json\n\n\n\n\n\n\nx-ms-blob-type:BlockBlob\nx-ms-date:Sun, 20 Dec 2026 10:30:00 GMT\nx-ms-version:{API_VERSION}\n/acct/vm-backups/a/b.json\nblockid:QQ==\ncomp:block"
            )
        );
    }

    #[test]
    fn empty_body_signs_an_empty_content_length() {
        let sts = string_to_sign("GET", "acct", "/c/b", &[], &[], 0);
        assert!(sts.starts_with("GET\n\n\n\n\n"));
    }

    #[test]
    fn requests_carry_date_version_and_a_shared_key_signature() {
        let c = client("https://acct.blob.core.windows.net");
        let p = c.prepare("GET", "vm/a b.json", &[], &[], 0, at()).unwrap();
        assert_eq!(
            p.url,
            "https://acct.blob.core.windows.net/vm-backups/vm/a%20b.json"
        );
        let h = |n: &str| {
            p.headers
                .iter()
                .find(|(k, _)| k == n)
                .map(|(_, v)| v.clone())
        };
        assert_eq!(h("x-ms-version").as_deref(), Some(API_VERSION));
        assert_eq!(
            h("x-ms-date").as_deref(),
            Some("Sun, 20 Dec 2026 10:30:00 GMT")
        );
        assert!(h("authorization").unwrap().starts_with("SharedKey acct:"));
        // Same input, same signature.
        let again = c.prepare("GET", "vm/a b.json", &[], &[], 0, at()).unwrap();
        assert_eq!(
            h("authorization"),
            again
                .headers
                .iter()
                .find(|(k, _)| k == "authorization")
                .map(|(_, v)| v.clone())
        );
    }

    #[test]
    fn emulator_urls_keep_the_account_in_the_path_and_the_signed_resource() {
        let c = client("http://azurite:10000/acct");
        let p = c
            .prepare(
                "PUT",
                "x.bin",
                &[("comp".into(), "block".into())],
                &[],
                4,
                at(),
            )
            .unwrap();
        assert_eq!(
            p.url,
            "http://azurite:10000/acct/vm-backups/x.bin?comp=block"
        );
        assert_eq!(c.base_path(), "/acct");
    }

    #[test]
    fn a_different_key_or_time_changes_the_signature() {
        let a = client("https://acct.blob.core.windows.net");
        let mut cfg = a.cfg.clone();
        cfg.account_key = base64::engine::general_purpose::STANDARD.encode(b"another-key-here!");
        let b = AzureClient::new(cfg).unwrap();
        let sig = |c: &AzureClient, t| {
            c.prepare("GET", "k", &[], &[], 0, t)
                .unwrap()
                .headers
                .into_iter()
                .find(|(k, _)| k == "authorization")
                .unwrap()
                .1
        };
        assert_ne!(sig(&a, at()), sig(&b, at()));
        assert_ne!(sig(&a, at()), sig(&a, at() + chrono::Duration::seconds(1)));
    }

    #[test]
    fn rejects_bad_keys_endpoints_and_object_names() {
        crate::tls_provider::install_default();
        let bad_key = AzureClient::new(AzureConfig {
            endpoint: "https://a.blob.core.windows.net".into(),
            account: "a".into(),
            container: "c".into(),
            account_key: "not base64 !!".into(),
        });
        assert!(bad_key.is_err());
        assert!(AzureClient::new(AzureConfig {
            endpoint: "a.blob.core.windows.net".into(),
            account: "a".into(),
            container: "c".into(),
            account_key: base64::engine::general_purpose::STANDARD.encode(b"k"),
        })
        .is_err());
        let c = client("https://acct.blob.core.windows.net");
        assert!(c.prepare("GET", "../x", &[], &[], 0, at()).is_err());
        assert!(c.prepare("GET", "/x", &[], &[], 0, at()).is_err());
    }

    #[test]
    fn config_debug_hides_the_key() {
        let c = client("https://acct.blob.core.windows.net");
        assert!(!format!("{:?}", c.cfg).contains("MDEyMzQ1"));
    }

    /// Live round trip against a real endpoint (Azurite or an Azure storage account); run with
    /// `ZORVIA_TEST_AZURE_ENDPOINT`, `_ACCOUNT`, `_KEY`, `_CONTAINER` set and `--ignored`.
    /// The container must exist.
    #[tokio::test]
    #[ignore = "needs a live Azure Blob endpoint (Azurite works)"]
    async fn live_round_trip_with_blocks_head_and_get() {
        crate::tls_provider::install_default();
        let env = |k: &str| std::env::var(format!("ZORVIA_TEST_AZURE_{k}")).expect(k);
        let c = AzureClient::new(AzureConfig {
            endpoint: env("ENDPOINT"),
            account: env("ACCOUNT"),
            account_key: env("KEY"),
            container: env("CONTAINER"),
        })
        .unwrap();
        let key = format!(
            "zorvia-test/{}/disk with space.img",
            Utc::now().timestamp_millis()
        );
        assert!(
            c.head_object(&key).await.unwrap().is_none(),
            "fresh key must be absent"
        );

        // Three blocks, the last one short, like a disk upload.
        let parts: Vec<Vec<u8>> = vec![
            vec![1u8; 5 * 1024 * 1024],
            vec![2u8; 5 * 1024 * 1024],
            vec![3u8; 1234],
        ];
        let up = c.create_multipart(&key).await.unwrap();
        assert!(!up.is_empty());
        let mut ids = Vec::new();
        for (i, p) in parts.iter().enumerate() {
            let n = i as u32 + 1;
            ids.push((n, c.upload_part(&key, n, p.clone()).await.unwrap()));
        }
        // Not visible until the block list is committed.
        assert!(c.head_object(&key).await.unwrap().is_none());
        c.complete_multipart(&key, &ids).await.unwrap();

        let want: Vec<u8> = parts.concat();
        let meta = c.head_object(&key).await.unwrap().expect("committed blob");
        assert_eq!(meta.size, want.len() as u64);
        assert_eq!(c.get_object(&key).await.unwrap(), want);

        let small = format!("{key}.json");
        c.put_object(&small, b"{\"ok\":true}".to_vec(), "application/json")
            .await
            .unwrap();
        assert_eq!(c.get_object(&small).await.unwrap(), b"{\"ok\":true}");

        // A wrong key is refused with Azure's own error, not a hang.
        let mut cfg = c.cfg.clone();
        cfg.account_key = base64::engine::general_purpose::STANDARD.encode(b"wrong-key-wrong-key");
        let bad = AzureClient::new(cfg).unwrap();
        let err = bad.get_object(&small).await.unwrap_err().to_string();
        assert!(err.contains("403"), "{err}");
    }
}
