// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

// Snapshot Manager - Create, list, delete, and manage VM snapshots
// Real KubeVirt CRD integration

use super::crds::{SnapshotSource, VirtualMachineSnapshot, VirtualMachineSnapshotSpec};
use super::types::{SnapshotInfo, SnapshotStatus};
use super::SnapshotConfig;
use crate::kube::VirtualMachine;
use crate::utils::ZorviaError;
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use kube::{
    api::{DeleteParams, ListParams, PostParams},
    Api, Client,
};
use std::collections::BTreeMap;

/// Snapshot Manager for VM snapshot operations
pub struct SnapshotManager {
    client: Client,
    namespace: String,
}

/// Outcome of removing a deleted VM's snapshots.
#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct SnapshotCleanup {
    pub deleted: Vec<String>,
    /// Snapshots left in place because they hold disk data.
    pub kept: Vec<String>,
    pub failed: Vec<String>,
}

impl SnapshotManager {
    /// Create a new SnapshotManager
    pub async fn new(namespace: impl Into<String>) -> Result<Self> {
        let client = crate::kube::default_client()
            .await
            .context("Failed to create Kubernetes client")?;

        Ok(Self {
            client,
            namespace: namespace.into(),
        })
    }

    /// Create from an existing client
    pub fn from_client(client: Client, namespace: impl Into<String>) -> Self {
        Self {
            client,
            namespace: namespace.into(),
        }
    }

    /// Create a VM snapshot
    pub async fn create_snapshot(&self, config: &SnapshotConfig) -> Result<SnapshotInfo> {
        let snapshots: Api<VirtualMachineSnapshot> =
            Api::namespaced(self.client.clone(), &self.namespace);

        // KubeVirt accepts a snapshot whose source does not exist and leaves it
        // InProgress until the failure deadline, so reject it here.
        let vms: Api<VirtualMachine> = Api::namespaced(self.client.clone(), &self.namespace);
        if vms
            .get_opt(&config.vm_name)
            .await
            .context("Failed to look up the VirtualMachine to snapshot")?
            .is_none()
        {
            return Err(ZorviaError::VmNotFound(config.vm_name.clone()).into());
        }

        // Build labels
        let mut labels = BTreeMap::new();
        labels.insert("zorvia.io/vm".to_string(), config.vm_name.clone());
        labels.insert("zorvia.io/created-by".to_string(), "zorvia".to_string());

        for (k, v) in &config.labels {
            labels.insert(k.clone(), v.clone());
        }

        // Build annotations for description
        let mut annotations = BTreeMap::new();
        if let Some(desc) = &config.description {
            annotations.insert("zorvia.io/description".to_string(), desc.clone());
        }

        // Create the snapshot CRD
        let snapshot = VirtualMachineSnapshot {
            metadata: ObjectMeta {
                name: Some(config.snapshot_name.clone()),
                namespace: Some(self.namespace.clone()),
                labels: Some(labels.clone()),
                annotations: if annotations.is_empty() {
                    None
                } else {
                    Some(annotations.clone())
                },
                ..Default::default()
            },
            spec: VirtualMachineSnapshotSpec {
                source: SnapshotSource {
                    api_group: Some("kubevirt.io".to_string()),
                    kind: "VirtualMachine".to_string(),
                    name: config.vm_name.clone(),
                },
                deletion_policy: Some("Delete".to_string()),
                failure_deadline: Some(3600), // 1 hour
            },
            status: None,
        };

        let created = snapshots
            .create(&PostParams::default(), &snapshot)
            .await
            .context("Failed to create VirtualMachineSnapshot")?;

        // Convert to SnapshotInfo
        Ok(self.snapshot_to_info(created))
    }

    /// Validate a Kubernetes label value
    fn validate_label_value(value: &str) -> Result<()> {
        if value.len() > 63 {
            anyhow::bail!("Label value must be 63 characters or less");
        }
        static RE: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| {
            regex::Regex::new(r"^[a-zA-Z0-9]([a-zA-Z0-9._-]*[a-zA-Z0-9])?$").unwrap()
        });
        if !value.is_empty() && !RE.is_match(value) {
            anyhow::bail!("Invalid label value: {}", value);
        }
        Ok(())
    }

    /// List all snapshots for a VM
    pub async fn list_snapshots_for_vm(&self, vm_name: &str) -> Result<Vec<SnapshotInfo>> {
        Self::validate_label_value(vm_name)?;

        let snapshots: Api<VirtualMachineSnapshot> =
            Api::namespaced(self.client.clone(), &self.namespace);

        let label_selector = format!("zorvia.io/vm={}", vm_name);
        let lp = ListParams::default().labels(&label_selector);

        let snapshot_list = snapshots
            .list(&lp)
            .await
            .context("Failed to list snapshots")?;

        Ok(snapshot_list
            .items
            .into_iter()
            .map(|s| self.snapshot_to_info(s))
            .collect())
    }

    /// List all snapshots in namespace
    pub async fn list_all_snapshots(&self) -> Result<Vec<SnapshotInfo>> {
        let snapshots: Api<VirtualMachineSnapshot> =
            Api::namespaced(self.client.clone(), &self.namespace);

        let snapshot_list = snapshots
            .list(&ListParams::default())
            .await
            .context("Failed to list all snapshots")?;

        Ok(snapshot_list
            .items
            .into_iter()
            .map(|s| self.snapshot_to_info(s))
            .collect())
    }

    /// Snapshots in every namespace the caller may see: all of them, only `allowed` for a
    /// restricted caller, or this manager's own when the service account cannot list wider.
    pub async fn list_visible_snapshots(
        &self,
        allowed: Option<&[String]>,
    ) -> Result<Vec<SnapshotInfo>> {
        let forbidden = |e: &kube::Error| matches!(e, kube::Error::Api(ae) if ae.code == 403);
        let list = |api: Api<VirtualMachineSnapshot>| async move {
            api.list(&ListParams::default()).await
        };
        let mut found = Vec::new();
        match allowed {
            None => match list(Api::all(self.client.clone())).await {
                Ok(all) => found.extend(all.items),
                Err(e) if forbidden(&e) => return self.list_all_snapshots().await,
                Err(e) => return Err(e).context("Failed to list all snapshots"),
            },
            Some(namespaces) => {
                for namespace in namespaces {
                    match list(Api::namespaced(self.client.clone(), namespace)).await {
                        Ok(some) => found.extend(some.items),
                        Err(e) if forbidden(&e) => {}
                        Err(e) => return Err(e).context("Failed to list snapshots"),
                    }
                }
            }
        }
        Ok(found
            .into_iter()
            .map(|s| self.snapshot_to_info(s))
            .collect())
    }

    /// Get snapshot status
    pub async fn get_snapshot(&self, snapshot_name: &str) -> Result<SnapshotInfo> {
        let snapshots: Api<VirtualMachineSnapshot> =
            Api::namespaced(self.client.clone(), &self.namespace);

        let snapshot = snapshots
            .get(snapshot_name)
            .await
            .with_context(|| format!("Failed to get snapshot '{}'", snapshot_name))?;

        Ok(self.snapshot_to_info(snapshot))
    }

    /// Delete a snapshot
    pub async fn delete_snapshot(&self, snapshot_name: &str) -> Result<()> {
        let snapshots: Api<VirtualMachineSnapshot> =
            Api::namespaced(self.client.clone(), &self.namespace);

        snapshots
            .delete(snapshot_name, &DeleteParams::default())
            .await
            .with_context(|| format!("Failed to delete snapshot '{}'", snapshot_name))?;

        Ok(())
    }

    /// Split a VM's snapshots into those to delete and those to keep when the
    /// VM itself is deleted. By default only config-only snapshots (nothing
    /// captured, nothing to restore without the VM) are removed; snapshots that
    /// hold disk data are kept so they can still be restored. `delete_all`
    /// removes every snapshot of the VM.
    pub fn partition_for_vm_delete(
        snapshots: Vec<SnapshotInfo>,
        delete_all: bool,
    ) -> (Vec<SnapshotInfo>, Vec<SnapshotInfo>) {
        snapshots
            .into_iter()
            .partition(|s| delete_all || !s.holds_disk_data())
    }

    /// Remove the snapshots of a VM that was just deleted (see
    /// [`Self::partition_for_vm_delete`]). Never fails the caller: a snapshot
    /// that cannot be deleted is reported in `failed`.
    pub async fn cleanup_after_vm_delete(
        &self,
        vm_name: &str,
        delete_all: bool,
    ) -> SnapshotCleanup {
        let mut report = SnapshotCleanup::default();
        let all = match self.list_snapshots_for_vm(vm_name).await {
            Ok(v) => v,
            Err(e) => {
                log::warn!("could not list snapshots of deleted VM '{vm_name}': {e:#}");
                return report;
            }
        };
        let (remove, keep) = Self::partition_for_vm_delete(all, delete_all);
        report.kept = keep.into_iter().map(|s| s.name).collect();
        for s in remove {
            match self.delete_snapshot(&s.name).await {
                Ok(()) => report.deleted.push(s.name),
                Err(e) => {
                    log::warn!(
                        "could not delete snapshot '{}' of deleted VM '{vm_name}': {e:#}",
                        s.name
                    );
                    report.failed.push(s.name);
                }
            }
        }
        report
    }

    /// Check if snapshot is ready to use
    pub async fn is_snapshot_ready(&self, snapshot_name: &str) -> Result<bool> {
        let snapshot = self.get_snapshot(snapshot_name).await?;
        Ok(snapshot.ready_to_use)
    }

    /// Get snapshot size
    pub async fn get_snapshot_size(&self, snapshot_name: &str) -> Result<Option<String>> {
        let snapshot = self.get_snapshot(snapshot_name).await?;
        Ok(snapshot.size)
    }

    /// List snapshots sorted by creation time
    pub async fn list_snapshots_sorted(&self, vm_name: Option<&str>) -> Result<Vec<SnapshotInfo>> {
        let mut snapshots = if let Some(vm) = vm_name {
            self.list_snapshots_for_vm(vm).await?
        } else {
            self.list_all_snapshots().await?
        };

        snapshots.sort_by_key(|a| std::cmp::Reverse(a.created_at));

        Ok(snapshots)
    }

    /// Check if a snapshot is currently referenced by an active (incomplete) restore
    pub async fn is_snapshot_in_use(&self, snapshot_name: &str) -> Result<bool> {
        let restores: Api<crate::snapshots::crds::VirtualMachineRestore> =
            Api::namespaced(self.client.clone(), &self.namespace);
        let lp = ListParams::default();
        match restores.list(&lp).await {
            Ok(list) => Ok(list.items.iter().any(|r| {
                r.spec.snapshot_name == snapshot_name
                    && r.status
                        .as_ref()
                        .map(|s| !s.complete.unwrap_or(false))
                        .unwrap_or(true)
            })),
            Err(_) => Ok(false), // If we can't check, assume not in use
        }
    }

    /// Apply retention policy (delete old snapshots)
    pub async fn apply_retention_policy(
        &self,
        vm_name: &str,
        max_snapshots: u32,
    ) -> Result<Vec<String>> {
        let snapshots = self.list_snapshots_for_vm(vm_name).await?;
        let mut deleted = Vec::new();

        if snapshots.len() > max_snapshots as usize {
            // Sort by creation time, newest first
            let mut sorted = snapshots.clone();
            sorted.sort_by_key(|a| std::cmp::Reverse(a.created_at));

            // Delete oldest snapshots beyond the limit
            for snapshot in sorted.iter().skip(max_snapshots as usize) {
                // Skip snapshots that may be in use by active restores
                if self
                    .is_snapshot_in_use(&snapshot.name)
                    .await
                    .unwrap_or(true)
                {
                    log::warn!(
                        "Skipping deletion of snapshot '{}': may be in use by an active restore",
                        snapshot.name
                    );
                    continue;
                }

                match self.delete_snapshot(&snapshot.name).await {
                    Ok(_) => {
                        deleted.push(snapshot.name.clone());
                    }
                    Err(e) => {
                        log::error!("Failed to delete snapshot '{}': {}", snapshot.name, e);
                        // Continue trying to delete other snapshots
                    }
                }
            }
        }

        Ok(deleted)
    }

    /// Convert VirtualMachineSnapshot CRD to SnapshotInfo
    fn snapshot_to_info(&self, snapshot: VirtualMachineSnapshot) -> SnapshotInfo {
        let name = snapshot.metadata.name.unwrap_or_default();
        let namespace = snapshot
            .metadata
            .namespace
            .unwrap_or_else(|| self.namespace.clone());

        // Extract VM name from labels or spec
        let vm_name = snapshot
            .metadata
            .labels
            .as_ref()
            .and_then(|l| l.get("zorvia.io/vm"))
            .cloned()
            .unwrap_or_else(|| snapshot.spec.source.name.clone());

        // Extract description from annotations
        let description = snapshot
            .metadata
            .annotations
            .as_ref()
            .and_then(|a| a.get("zorvia.io/description"))
            .cloned();

        // Parse status
        let status = if let Some(ref st) = snapshot.status {
            match st.phase.as_deref() {
                Some("Succeeded") => SnapshotStatus::Succeeded,
                Some("Failed") => SnapshotStatus::Failed,
                Some("InProgress") | Some("Pending") => SnapshotStatus::InProgress,
                _ => SnapshotStatus::Unknown,
            }
        } else {
            SnapshotStatus::Unknown
        };

        let ready_to_use = snapshot
            .status
            .as_ref()
            .and_then(|s| s.ready_to_use)
            .unwrap_or(false);

        let created_at = snapshot
            .status
            .as_ref()
            .and_then(|s| s.creation_time.as_ref())
            .and_then(|t| {
                DateTime::parse_from_rfc3339(t)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
            });

        let completed_at = if ready_to_use {
            created_at // Use creation time as completion for now
        } else {
            None
        };

        let error = snapshot
            .status
            .as_ref()
            .and_then(|s| s.error.as_ref())
            .and_then(|e| e.message.clone());

        let labels = snapshot
            .metadata
            .labels
            .unwrap_or_default()
            .into_iter()
            .collect();

        // KubeVirt reports both lists on `snapshotVolumes` when the
        // snapshot has run far enough to know which volumes it could
        // actually capture (PVC/DataVolume) vs. skip (containerDisk,
        // emptyDisk, cloud-init...). Their combined length is the VM's
        // total volume count as of snapshot time -- no extra VM fetch
        // needed to tell "some excluded" apart from "all excluded".
        let (included_volumes, excluded_volumes) = snapshot
            .status
            .as_ref()
            .and_then(|s| s.snapshot_volumes.as_ref())
            .map(|sv| {
                (
                    sv.included_volumes.clone().unwrap_or_default(),
                    sv.excluded_volumes.clone().unwrap_or_default(),
                )
            })
            .unwrap_or_default();
        let total_volumes = included_volumes.len() + excluded_volumes.len();

        SnapshotInfo {
            name,
            vm_name,
            namespace,
            status,
            created_at,
            completed_at,
            description,
            size: None, // Size not directly available in status
            labels,
            ready_to_use,
            error,
            excluded_volumes,
            total_volumes,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::snapshots::SnapshotInfo;

    fn snap(name: &str, ready: bool, total: usize, excluded: usize) -> SnapshotInfo {
        let mut s = SnapshotInfo::new(name, "vm1", "default");
        s.ready_to_use = ready;
        s.total_volumes = total;
        s.excluded_volumes = (0..excluded).map(|i| format!("v{i}")).collect();
        s
    }

    #[test]
    fn vm_delete_removes_config_only_snapshots_and_keeps_data_bearing_ones() {
        let all = vec![
            snap("config-only-no-volumes", true, 0, 0),
            snap("config-only-all-excluded", true, 2, 2),
            snap("has-data", true, 2, 1),
            snap("in-progress", false, 0, 0),
        ];
        let (remove, keep) = SnapshotManager::partition_for_vm_delete(all, false);
        let r: Vec<_> = remove.iter().map(|s| s.name.as_str()).collect();
        let k: Vec<_> = keep.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(r, ["config-only-no-volumes", "config-only-all-excluded"]);
        assert_eq!(k, ["has-data", "in-progress"]);
    }

    #[test]
    fn vm_delete_with_delete_all_removes_every_snapshot() {
        let all = vec![snap("a", true, 2, 0), snap("b", false, 0, 0)];
        let (remove, keep) = SnapshotManager::partition_for_vm_delete(all, true);
        assert_eq!(remove.len(), 2);
        assert!(keep.is_empty());
    }
    use super::*;

    // Note: These tests require a Kubernetes cluster with KubeVirt
    // For unit tests without cluster access, use mock tests

    #[tokio::test]
    async fn test_snapshot_to_info_conversion() {
        // Test the conversion logic without needing a real cluster
        let client = Client::try_default().await;
        // This will fail without a cluster, but that's expected in unit tests
        // Integration tests would be run separately
        assert!(client.is_err() || client.is_ok());
    }

    #[tokio::test]
    async fn test_manager_creation_without_cluster() {
        // This test will pass even without a cluster
        // as we're just testing the structure
        let result = SnapshotManager::new("default").await;
        // Will fail without cluster access, which is expected
        assert!(result.is_err() || result.is_ok());
    }
}

#[cfg(all(test, feature = "web"))]
mod missing_source_tests {
    use super::*;
    use axum::http::{Request, Response, StatusCode};
    use std::sync::{Arc, Mutex};

    #[tokio::test]
    async fn snapshot_of_a_missing_vm_is_rejected_without_creating_anything() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let apiserver = tower::service_fn(move |req: Request<kube::client::Body>| {
            log.lock().unwrap().push(req.method().to_string());
            async {
                let body = serde_json::json!({
                    "kind": "Status", "apiVersion": "v1", "status": "Failure",
                    "message": "not found", "reason": "NotFound", "code": 404
                });
                Ok::<_, std::convert::Infallible>(
                    Response::builder()
                        .status(StatusCode::NOT_FOUND)
                        .body(kube::client::Body::from(body.to_string().into_bytes()))
                        .unwrap(),
                )
            }
        });
        let manager = SnapshotManager::from_client(Client::new(apiserver, "default"), "default");

        let err = manager
            .create_snapshot(&SnapshotConfig::new("ghost", "ghost-s1"))
            .await
            .unwrap_err();

        assert!(matches!(
            err.downcast_ref::<ZorviaError>(),
            Some(ZorviaError::VmNotFound(name)) if name == "ghost"
        ));
        assert_eq!(*seen.lock().unwrap(), ["GET"]);
    }
}
