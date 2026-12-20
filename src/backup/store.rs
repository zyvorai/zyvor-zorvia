// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! The object store a backup goes to: S3 (and S3-compatible stores) or native Azure Blob.
//! The agent, restore and key-check code talk to [`ObjectStore`], which has the S3 client's
//! method names, so the same flow runs against either.
//!
//! The Job picks the store with `BACKUP_PROVIDER` (`s3`, the default, or `azure`).

use super::azure::{AzureClient, AzureConfig};
use super::s3::sigv4::Credentials;
use super::s3::{ObjectLock, ObjectMeta, S3Client, S3Config};
use anyhow::{anyhow, bail, Result};

#[derive(Debug, Clone)]
pub enum StoreConfig {
    S3(S3Config),
    Azure(AzureConfig),
}

impl StoreConfig {
    /// Read the store settings from `BACKUP_*` and credential env vars.
    /// `honour_checksum_flag`: the backup run lets `BACKUP_S3_CHECKSUMS=false` turn the
    /// per-upload checksum off; restore and key checks always leave it on.
    pub fn from_lookup(
        get: &impl Fn(&str) -> Option<String>,
        honour_checksum_flag: bool,
    ) -> Result<Self> {
        let opt = |k: &str| get(k).filter(|v| !v.trim().is_empty());
        let req = |k: &str| opt(k).ok_or_else(|| anyhow!("{k} is not set"));
        match opt("BACKUP_PROVIDER")
            .map(|p| p.to_ascii_lowercase())
            .as_deref()
        {
            None | Some("s3") => Ok(Self::S3(S3Config {
                endpoint: req("BACKUP_S3_ENDPOINT")?,
                region: opt("BACKUP_S3_REGION").unwrap_or_else(|| "us-east-1".into()),
                bucket: req("BACKUP_S3_BUCKET")?,
                credentials: Credentials {
                    access_key: req("AWS_ACCESS_KEY_ID")?,
                    secret_key: req("AWS_SECRET_ACCESS_KEY")?,
                    session_token: opt("AWS_SESSION_TOKEN"),
                },
                send_checksums: !honour_checksum_flag
                    || opt("BACKUP_S3_CHECKSUMS").as_deref() != Some("false"),
            })),
            Some("azure") => {
                let account = req("BACKUP_AZURE_ACCOUNT")?;
                let endpoint = opt("BACKUP_S3_ENDPOINT")
                    .unwrap_or_else(|| format!("https://{account}.blob.core.windows.net"));
                Ok(Self::Azure(AzureConfig {
                    endpoint,
                    account,
                    container: req("BACKUP_S3_BUCKET")?,
                    account_key: req("AZURE_STORAGE_KEY")?,
                }))
            }
            Some(other) => bail!("BACKUP_PROVIDER '{other}' is not one of s3, azure"),
        }
    }
}

pub enum ObjectStore {
    S3(S3Client),
    Azure(AzureClient),
}

fn no_lock() -> anyhow::Error {
    anyhow!("object lock is not supported on Azure Blob through Zorvia; set an immutability policy on the container instead")
}

impl ObjectStore {
    pub fn new(cfg: &StoreConfig) -> Result<Self> {
        Ok(match cfg {
            StoreConfig::S3(c) => Self::S3(S3Client::new(c.clone())?),
            StoreConfig::Azure(c) => Self::Azure(AzureClient::new(c.clone())?),
        })
    }

    pub async fn put_object(
        &self,
        key: &str,
        body: Vec<u8>,
        content_type: &str,
        lock: Option<&ObjectLock>,
    ) -> Result<String> {
        match self {
            Self::S3(c) => c.put_object(key, body, content_type, lock).await,
            Self::Azure(_) if lock.is_some() => Err(no_lock()),
            Self::Azure(c) => c.put_object(key, body, content_type).await,
        }
    }

    pub async fn create_multipart(&self, key: &str, lock: Option<&ObjectLock>) -> Result<String> {
        match self {
            Self::S3(c) => c.create_multipart(key, lock).await,
            Self::Azure(_) if lock.is_some() => Err(no_lock()),
            Self::Azure(c) => c.create_multipart(key).await,
        }
    }

    pub async fn upload_part(
        &self,
        key: &str,
        upload_id: &str,
        number: u32,
        body: Vec<u8>,
    ) -> Result<String> {
        match self {
            Self::S3(c) => c.upload_part(key, upload_id, number, body).await,
            Self::Azure(c) => c.upload_part(key, number, body).await,
        }
    }

    pub async fn complete_multipart(
        &self,
        key: &str,
        upload_id: &str,
        parts: &[(u32, String)],
    ) -> Result<()> {
        match self {
            Self::S3(c) => c.complete_multipart(key, upload_id, parts).await,
            Self::Azure(c) => c.complete_multipart(key, parts).await,
        }
    }

    pub async fn abort_multipart(&self, key: &str, upload_id: &str) -> Result<()> {
        match self {
            Self::S3(c) => c.abort_multipart(key, upload_id).await,
            Self::Azure(c) => c.abort_multipart(key).await,
        }
    }

    pub async fn head_object(&self, key: &str) -> Result<Option<ObjectMeta>> {
        match self {
            Self::S3(c) => c.head_object(key).await,
            Self::Azure(c) => c.head_object(key).await,
        }
    }

    pub async fn get_object(&self, key: &str) -> Result<Vec<u8>> {
        match self {
            Self::S3(c) => c.get_object(key).await,
            Self::Azure(c) => c.get_object(key).await,
        }
    }

    pub async fn get_object_response(&self, key: &str) -> Result<reqwest::Response> {
        match self {
            Self::S3(c) => c.get_object_response(key).await,
            Self::Azure(c) => c.get_object_response(key).await,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let m: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k| m.get(k).cloned()
    }

    #[test]
    fn s3_is_the_default_provider() {
        let g = env(&[
            ("BACKUP_S3_ENDPOINT", "http://minio:9000"),
            ("BACKUP_S3_BUCKET", "b"),
            ("AWS_ACCESS_KEY_ID", "a"),
            ("AWS_SECRET_ACCESS_KEY", "s"),
        ]);
        assert!(matches!(
            StoreConfig::from_lookup(&g, true),
            Ok(StoreConfig::S3(_))
        ));
    }

    #[test]
    fn checksum_flag_applies_to_backup_but_not_restore() {
        let g = env(&[
            ("BACKUP_S3_ENDPOINT", "http://m"),
            ("BACKUP_S3_BUCKET", "b"),
            ("AWS_ACCESS_KEY_ID", "a"),
            ("AWS_SECRET_ACCESS_KEY", "s"),
            ("BACKUP_S3_CHECKSUMS", "false"),
        ]);
        let sums = |c: StoreConfig| match c {
            StoreConfig::S3(s) => s.send_checksums,
            _ => panic!("not s3"),
        };
        assert!(!sums(StoreConfig::from_lookup(&g, true).unwrap()));
        assert!(sums(StoreConfig::from_lookup(&g, false).unwrap()));
    }

    #[test]
    fn azure_needs_an_account_container_and_key_and_derives_the_endpoint() {
        let g = env(&[
            ("BACKUP_PROVIDER", "azure"),
            ("BACKUP_AZURE_ACCOUNT", "myacct"),
            ("BACKUP_S3_BUCKET", "vm-backups"),
            ("AZURE_STORAGE_KEY", "a2V5"),
        ]);
        match StoreConfig::from_lookup(&g, true).unwrap() {
            StoreConfig::Azure(a) => {
                assert_eq!(a.endpoint, "https://myacct.blob.core.windows.net");
                assert_eq!(a.container, "vm-backups");
            }
            _ => panic!("not azure"),
        }
        for missing in [
            "BACKUP_AZURE_ACCOUNT",
            "BACKUP_S3_BUCKET",
            "AZURE_STORAGE_KEY",
        ] {
            let pairs: Vec<(&str, &str)> = [
                ("BACKUP_PROVIDER", "azure"),
                ("BACKUP_AZURE_ACCOUNT", "myacct"),
                ("BACKUP_S3_BUCKET", "vm-backups"),
                ("AZURE_STORAGE_KEY", "a2V5"),
            ]
            .into_iter()
            .filter(|(k, _)| *k != missing)
            .collect();
            let e = StoreConfig::from_lookup(&env(&pairs), true).unwrap_err();
            assert!(e.to_string().contains(missing), "{e}");
        }
    }

    #[test]
    fn an_endpoint_override_wins_for_emulators() {
        let g = env(&[
            ("BACKUP_PROVIDER", "Azure"),
            ("BACKUP_AZURE_ACCOUNT", "devstoreaccount1"),
            (
                "BACKUP_S3_ENDPOINT",
                "http://azurite:10000/devstoreaccount1",
            ),
            ("BACKUP_S3_BUCKET", "c"),
            ("AZURE_STORAGE_KEY", "a2V5"),
        ]);
        match StoreConfig::from_lookup(&g, true).unwrap() {
            StoreConfig::Azure(a) => {
                assert_eq!(a.endpoint, "http://azurite:10000/devstoreaccount1")
            }
            _ => panic!("not azure"),
        }
    }

    #[test]
    fn unknown_providers_are_refused() {
        let g = env(&[("BACKUP_PROVIDER", "ftp")]);
        assert!(StoreConfig::from_lookup(&g, true).is_err());
    }
}
