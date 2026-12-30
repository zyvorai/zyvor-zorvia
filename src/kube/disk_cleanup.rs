// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! What happens to a VM's disks when the VM is deleted.
//!
//! Disks created from the VM's own `dataVolumeTemplates` are owned by the VM, so
//! Kubernetes removes them with it. Every other disk outlives the VM: it is kept
//! unless the caller asks for it to be deleted, and even then it is kept when
//! something else still needs it.

use super::{lifecycle, KubeClient};
use anyhow::Result;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeSet;

const GOLDEN_LABEL: &str = "zorvia.io/golden-image";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiskNote {
    pub name: String,
    pub reason: String,
}

/// What became of the disks of a deleted VM.
#[derive(Debug, Clone, Default, Serialize)]
pub struct DiskCleanup {
    pub deleted: Vec<String>,
    pub kept: Vec<DiskNote>,
    pub failed: Vec<DiskNote>,
}

/// Claims and DataVolumes named by a VM or VMI volume list.
fn volume_claims(volumes: &Value) -> BTreeSet<String> {
    volumes
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| {
            v["persistentVolumeClaim"]["claimName"]
                .as_str()
                .or_else(|| v["dataVolume"]["name"].as_str())
        })
        .map(str::to_string)
        .collect()
}

/// Disks of a VM that would be left behind by deleting it.
fn standalone_disks(vm: &Value) -> Vec<String> {
    let owned: BTreeSet<&str> = vm["spec"]["dataVolumeTemplates"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t["metadata"]["name"].as_str())
        .collect();
    volume_claims(&vm["spec"]["template"]["spec"]["volumes"])
        .into_iter()
        .filter(|name| !owned.contains(name.as_str()))
        .collect()
}

impl KubeClient {
    async fn get_json(&self, path: &str) -> kube::Result<Value> {
        let req = http::Request::get(path)
            .body(Vec::new())
            .map_err(kube::Error::HttpError)?;
        self.client().request::<Value>(req).await
    }

    /// Items of a list call; a resource the cluster does not have is an empty list.
    async fn list_json(&self, path: &str) -> Result<Vec<Value>> {
        match self.get_json(path).await {
            Ok(list) => Ok(list["items"].as_array().cloned().unwrap_or_default()),
            Err(kube::Error::Api(ae)) if ae.code == 404 => Ok(Vec::new()),
            Err(e) => Err(e.into()),
        }
    }

    /// Disks to report or delete along with `name`. Read this before deleting the VM.
    pub async fn vm_standalone_disks(&self, namespace: &str, name: &str) -> Result<Vec<String>> {
        lifecycle::validate_k8s_name("namespace", namespace)?;
        lifecycle::validate_k8s_name("name", name)?;
        let path = format!("/apis/kubevirt.io/v1/namespaces/{namespace}/virtualmachines/{name}");
        Ok(standalone_disks(&self.get_json(&path).await?))
    }

    /// Why each of `disks` must be kept, apart from the caller's own choice.
    async fn disks_in_use(
        &self,
        namespace: &str,
        deleted_vm: &str,
        disks: &[String],
    ) -> Result<Vec<DiskNote>> {
        let base = format!("/apis/kubevirt.io/v1/namespaces/{namespace}");
        let mut others = Vec::new();
        for vm in self.list_json(&format!("{base}/virtualmachines")).await? {
            if vm["metadata"]["name"] != deleted_vm {
                others.push(volume_claims(&vm["spec"]["template"]["spec"]["volumes"]));
            }
        }
        for vmi in self
            .list_json(&format!("{base}/virtualmachineinstances"))
            .await?
        {
            if vmi["metadata"]["name"] != deleted_vm {
                others.push(volume_claims(&vmi["spec"]["volumes"]));
            }
        }
        let data_volumes = self
            .list_json(&format!(
                "/apis/cdi.kubevirt.io/v1beta1/namespaces/{namespace}/datavolumes"
            ))
            .await?;

        let mut notes = Vec::new();
        for disk in disks {
            let golden = data_volumes.iter().any(|dv| {
                dv["metadata"]["name"] == disk.as_str()
                    && dv["metadata"]["labels"][GOLDEN_LABEL] == "true"
            });
            let being_cloned = data_volumes.iter().any(|dv| {
                dv["spec"]["source"]["pvc"]["name"] == disk.as_str()
                    && dv["status"]["phase"] != "Succeeded"
            });
            let reason = if golden {
                "it is a golden image"
            } else if others.iter().any(|claims| claims.contains(disk)) {
                "another VM uses it"
            } else if being_cloned {
                "a clone is still copying from it"
            } else {
                continue;
            };
            notes.push(DiskNote {
                name: disk.clone(),
                reason: reason.to_string(),
            });
        }
        Ok(notes)
    }

    /// Deal with the disks of a VM that has just been deleted.
    pub async fn cleanup_vm_disks(
        &self,
        namespace: &str,
        deleted_vm: &str,
        disks: Vec<String>,
        delete: bool,
    ) -> DiskCleanup {
        let mut report = DiskCleanup::default();
        let note = |name: &str, reason: String| DiskNote {
            name: name.to_string(),
            reason,
        };
        if disks.is_empty() {
            return report;
        }
        if !delete {
            report.kept = disks
                .iter()
                .map(|d| note(d, "deleting disks was not requested".into()))
                .collect();
            return report;
        }
        // If what else uses the disks cannot be established, delete nothing.
        let in_use = match self.disks_in_use(namespace, deleted_vm, &disks).await {
            Ok(in_use) => in_use,
            Err(e) => {
                log::warn!("keeping disks of deleted VM '{deleted_vm}': {e}");
                report.failed = disks
                    .iter()
                    .map(|d| note(d, "could not check what else uses it".into()))
                    .collect();
                return report;
            }
        };
        for disk in disks {
            if let Some(kept) = in_use.iter().find(|n| n.name == disk) {
                report.kept.push(kept.clone());
                continue;
            }
            let result = match self.delete_data_volume(namespace, &disk).await {
                Ok(()) => self.delete_claim_if_present(namespace, &disk).await,
                Err(e) => Err(e),
            };
            match result {
                Ok(()) => report.deleted.push(disk),
                Err(e) => {
                    log::warn!("could not delete disk {namespace}/{disk}: {e}");
                    report.failed.push(note(&disk, "deleting it failed".into()));
                }
            }
        }
        report
    }

    async fn delete_claim_if_present(&self, namespace: &str, name: &str) -> Result<()> {
        lifecycle::validate_k8s_name("namespace", namespace)?;
        lifecycle::validate_k8s_name("name", name)?;
        let path = format!("/api/v1/namespaces/{namespace}/persistentvolumeclaims/{name}");
        let req = http::Request::delete(path).body(Vec::new())?;
        match self.client().request::<Value>(req).await {
            Ok(_) => Ok(()),
            Err(kube::Error::Api(ae)) if ae.code == 404 => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    fn vm(name: &str, claims: &[&str]) -> Value {
        let volumes: Vec<Value> = claims
            .iter()
            .map(|c| json!({"name": c, "persistentVolumeClaim": {"claimName": c}}))
            .collect();
        json!({"metadata": {"name": name}, "spec": {"template": {"spec": {"volumes": volumes}}}})
    }

    #[test]
    fn disks_owned_by_the_vm_are_not_listed() {
        let vm = json!({"spec": {
            "dataVolumeTemplates": [{"metadata": {"name": "owned"}}],
            "template": {"spec": {"volumes": [
                {"name": "a", "dataVolume": {"name": "owned"}},
                {"name": "b", "persistentVolumeClaim": {"claimName": "data"}},
                {"name": "c", "cloudInitNoCloud": {}}
            ]}}
        }});
        assert_eq!(standalone_disks(&vm), ["data"]);
    }

    /// A client over a fake apiserver that records what it was asked to delete.
    fn fake(fail_lists: bool) -> (KubeClient, Arc<Mutex<Vec<String>>>) {
        let deleted = Arc::new(Mutex::new(Vec::new()));
        let log = deleted.clone();
        let service = tower::service_fn(move |req: http::Request<kube::client::Body>| {
            let log = log.clone();
            async move {
                let path = req.uri().path().to_string();
                let (status, body) = if req.method() == http::Method::DELETE {
                    log.lock().unwrap().push(path);
                    (200, json!({}))
                } else if fail_lists {
                    (403, json!({"kind": "Status", "code": 403, "message": "no"}))
                } else if path.ends_with("/virtualmachines") {
                    (
                        200,
                        json!({"items": [vm("gone", &["own", "shared"]), vm("other", &["shared"])]}),
                    )
                } else if path.ends_with("/datavolumes") {
                    (
                        200,
                        json!({"items": [
                            {"metadata": {"name": "image", "labels": {GOLDEN_LABEL: "true"}}},
                            {"metadata": {"name": "copy"}, "spec": {"source": {"pvc": {"name": "source"}}},
                             "status": {"phase": "CloneInProgress"}}
                        ]}),
                    )
                } else {
                    (200, json!({"items": []}))
                };
                Ok::<_, std::convert::Infallible>(
                    http::Response::builder()
                        .status(status)
                        .body(kube::client::Body::from(serde_json::to_vec(&body).unwrap()))
                        .unwrap(),
                )
            }
        });
        let client = kube::Client::new(service, "default");
        (KubeClient::from_client(client), deleted)
    }

    fn disks() -> Vec<String> {
        ["own", "shared", "image", "source"]
            .map(String::from)
            .to_vec()
    }

    #[tokio::test]
    async fn disks_are_kept_unless_deletion_is_requested() {
        let (kube, deleted) = fake(false);
        let report = kube
            .cleanup_vm_disks("default", "gone", disks(), false)
            .await;
        assert_eq!(report.kept.len(), 4);
        assert!(deleted.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn only_disks_nothing_else_needs_are_deleted() {
        let (kube, deleted) = fake(false);
        let report = kube
            .cleanup_vm_disks("default", "gone", disks(), true)
            .await;
        assert_eq!(report.deleted, ["own"]);
        let kept: Vec<_> = report.kept.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(kept, ["shared", "image", "source"]);
        let deleted = deleted.lock().unwrap();
        assert_eq!(deleted.len(), 2, "{deleted:?}");
        assert!(deleted.iter().all(|p| p.ends_with("/own")), "{deleted:?}");
    }

    #[tokio::test]
    async fn nothing_is_deleted_when_use_cannot_be_checked() {
        let (kube, deleted) = fake(true);
        let report = kube
            .cleanup_vm_disks("default", "gone", disks(), true)
            .await;
        assert_eq!(report.failed.len(), 4);
        assert!(deleted.lock().unwrap().is_empty());
    }
}
