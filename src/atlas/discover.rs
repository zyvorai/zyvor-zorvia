// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Find an Atlas gateway running in the same cluster, so the Storage page can say "Atlas is here,
//! add a token to connect" instead of only "not configured".
//!
//! Detection never connects anything: Zorvia still needs `ATLAS_URL` and a service-account token
//! to use Atlas. It only looks for a Service named `atlas-gateway` and asks its unauthenticated
//! `/version` route whether it really is Atlas.

use k8s_openapi::api::core::v1::{Service, ServicePort};
use kube::api::{Api, ListParams};
use serde::Serialize;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The Service name the Atlas chart and manifests give the gateway.
const GATEWAY_SERVICE: &str = "atlas-gateway";
/// Atlas's plain-HTTP gateway port, used when the Service port has no recognisable name.
const GATEWAY_HTTP_PORT: i32 = 5110;
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);
const CACHE_TTL: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Discovered {
    pub namespace: String,
    pub service: String,
    /// What to put in `ATLAS_URL`.
    pub url: String,
    /// The version `/version` reported, when the gateway answered as Atlas.
    pub version: Option<String>,
    /// True only if `/version` answered with the Atlas gateway's name.
    pub verified: bool,
}

/// The `http://` port of the gateway: a port named `http`, else 5110.
fn pick_http_port(ports: &[ServicePort]) -> Option<i32> {
    ports
        .iter()
        .find(|p| p.name.as_deref() == Some("http"))
        .or_else(|| ports.iter().find(|p| p.port == GATEWAY_HTTP_PORT))
        .map(|p| p.port)
}

/// `Some(Discovered)` (not yet verified) for a Service that looks like the Atlas gateway.
fn candidate(svc: &Service) -> Option<Discovered> {
    if svc.metadata.name.as_deref() != Some(GATEWAY_SERVICE) {
        return None;
    }
    let ns = svc.metadata.namespace.clone()?;
    let port = pick_http_port(svc.spec.as_ref()?.ports.as_deref().unwrap_or(&[]))?;
    Some(Discovered {
        url: format!("http://{GATEWAY_SERVICE}.{ns}.svc.cluster.local:{port}"),
        namespace: ns,
        service: GATEWAY_SERVICE.to_string(),
        version: None,
        verified: false,
    })
}

/// The gateway's version from a `/version` body, only if it names itself `atlas-gateway`.
fn parse_version(body: &serde_json::Value) -> Option<String> {
    if body.get("name")?.as_str()? != GATEWAY_SERVICE {
        return None;
    }
    Some(body.get("version")?.as_str()?.to_string())
}

async fn probe(url: &str) -> Option<String> {
    crate::tls_provider::install_default();
    let http = reqwest::Client::builder()
        .timeout(PROBE_TIMEOUT)
        .user_agent(format!("zorvia/{}/atlas-detect", env!("CARGO_PKG_VERSION")))
        .build()
        .ok()?;
    let body: serde_json::Value = http
        .get(format!("{url}/version"))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;
    parse_version(&body)
}

async fn discover_uncached(client: kube::Client) -> Option<Discovered> {
    let services: Api<Service> = Api::all(client);
    let list = services.list(&ListParams::default()).await.ok()?;
    let mut found = list.items.iter().find_map(candidate)?;
    if let Some(version) = probe(&found.url).await {
        found.version = Some(version);
        found.verified = true;
    }
    Some(found)
}

static CACHE: Mutex<Option<(Instant, Option<Discovered>)>> = Mutex::new(None);

/// Look for an Atlas gateway Service in the cluster. The answer, including "none", is kept for a
/// minute because the Storage page asks on every refresh. Any failure (no permission to list
/// Services, no cluster) reads as "none found".
pub async fn discover(client: kube::Client) -> Option<Discovered> {
    if let Some((at, value)) = CACHE.lock().ok()?.as_ref() {
        if at.elapsed() < CACHE_TTL {
            return value.clone();
        }
    }
    let value = discover_uncached(client).await;
    if let Ok(mut cache) = CACHE.lock() {
        *cache = Some((Instant::now(), value.clone()));
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn svc(name: &str, ns: &str, ports: serde_json::Value) -> Service {
        serde_json::from_value(json!({
            "metadata": {"name": name, "namespace": ns},
            "spec": {"ports": ports}
        }))
        .unwrap()
    }

    #[test]
    fn finds_the_gateway_service_and_builds_the_in_cluster_url() {
        let s = svc(
            "atlas-gateway",
            "atlas",
            json!([{"name": "http", "port": 5110}, {"name": "https", "port": 5443}]),
        );
        let d = candidate(&s).unwrap();
        assert_eq!(d.url, "http://atlas-gateway.atlas.svc.cluster.local:5110");
        assert_eq!(d.namespace, "atlas");
        assert!(!d.verified && d.version.is_none());
    }

    #[test]
    fn an_unnamed_5110_port_is_still_the_http_port() {
        let s = svc("atlas-gateway", "storage", json!([{"port": 5110}]));
        assert_eq!(
            candidate(&s).unwrap().url,
            "http://atlas-gateway.storage.svc.cluster.local:5110"
        );
    }

    #[test]
    fn other_services_and_https_only_services_are_ignored() {
        assert!(candidate(&svc(
            "atlas-gateway-https",
            "atlas",
            json!([{"port": 5443}])
        ))
        .is_none());
        assert!(candidate(&svc("postgres", "atlas", json!([{"port": 5110}]))).is_none());
        assert!(candidate(&svc(
            "atlas-gateway",
            "atlas",
            json!([{"name": "https", "port": 5443}])
        ))
        .is_none());
    }

    #[test]
    fn only_a_body_that_names_the_atlas_gateway_counts_as_atlas() {
        assert_eq!(
            parse_version(&json!({"name": "atlas-gateway", "version": "0.13.7", "api": "v1"})),
            Some("0.13.7".into())
        );
        assert_eq!(
            parse_version(&json!({"name": "nginx", "version": "1.0"})),
            None
        );
        assert_eq!(parse_version(&json!({"status": "ok"})), None);
        assert_eq!(parse_version(&json!("atlas-gateway")), None);
    }

    #[tokio::test]
    async fn a_cluster_that_cannot_be_reached_reads_as_not_found() {
        // The cache is process-wide, so use a client no test relies on.
        let client = crate::kube::KubeClient::unreachable_for_tests().client();
        assert_eq!(discover_uncached(client).await, None);
    }
}
