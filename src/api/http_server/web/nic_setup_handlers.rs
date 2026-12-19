// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! NIC hotplug readiness: is the KubeVirt `HotplugNICs` feature gate on, and is Multus installed?
//!
//! `GET  /api/v1/network/hotplug-readiness`              what is in place and what is missing
//! `POST /api/v1/network/hotplug-readiness/enable-gate`  add `HotplugNICs` to the KubeVirt CR (cluster.admin, audited)
//!
//! Enabling the gate is a one-field patch of the KubeVirt CR and needs the service account to be allowed to
//! patch it (Helm `devices.managePermitted`, the same switch as permitting devices). Multus is a CNI daemonset with
//! cluster-wide privileges, so Zorvia reports the exact command for an administrator instead of installing it.

use super::devices_handlers::{kubevirt_cr, patch_error, reply};
use super::*;
use kube::api::{Api, ListParams};
use kube::core::{ApiResource, DynamicObject, GroupVersionKind};
use serde_json::{json, Value};

const GATE: &str = "HotplugNICs";
/// Pinned so the command shown is reproducible; the thick plugin is what current KubeVirt docs use.
const MULTUS_VERSION: &str = "v4.1.4";

fn multus_command() -> String {
    format!(
        "kubectl apply -f https://raw.githubusercontent.com/k8snetworkplumbingwg/multus-cni/{MULTUS_VERSION}/deployments/multus-daemonset-thick.yml"
    )
}

fn feature_gates(cfg: &Value) -> Vec<String> {
    cfg.pointer("/developerConfiguration/featureGates")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|g| g.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn gate_enabled(cfg: &Value) -> bool {
    feature_gates(cfg).iter().any(|g| g == GATE)
}

/// Merge patch that adds the gate, keeping the ones already set (a merge patch replaces arrays).
/// `None` when it is already on. Carries the resourceVersion so a concurrent edit is a 409, not a silent overwrite.
pub(crate) fn enable_gate_patch(cfg: &Value, resource_version: Option<&str>) -> Option<Value> {
    if gate_enabled(cfg) {
        return None;
    }
    let mut gates = feature_gates(cfg);
    gates.push(GATE.to_string());
    let mut patch = json!({
        "spec": { "configuration": { "developerConfiguration": { "featureGates": gates } } }
    });
    if let Some(rv) = resource_version {
        patch["metadata"] = json!({ "resourceVersion": rv });
    }
    Some(patch)
}

/// `multus`: `Some(true/false)` when the cluster answered, `None` when Zorvia may not look.
pub(crate) fn readiness(
    kubevirt_found: bool,
    version: Option<&str>,
    cfg: &Value,
    multus: Option<bool>,
) -> Value {
    let gate = kubevirt_found && gate_enabled(cfg);
    let steps = vec![
        json!({
            "id": "feature-gate",
            "title": "KubeVirt HotplugNICs feature gate",
            "done": gate,
            "action": if kubevirt_found && !gate { json!("enable-gate") } else { Value::Null },
            "command": Value::Null,
        }),
        json!({
            "id": "multus",
            "title": "Multus CNI (provides network attachments)",
            "done": multus == Some(true),
            "unknown": multus.is_none(),
            "action": Value::Null,
            "command": if multus == Some(false) { json!(multus_command()) } else { Value::Null },
        }),
    ];
    json!({
        "ready": gate && multus == Some(true),
        "kubevirt": { "found": kubevirt_found, "version": version, "gate_enabled": gate },
        "multus": { "installed": multus },
        "steps": steps,
    })
}

async fn multus_installed(client: &kube::Client) -> Option<bool> {
    let ar = ApiResource::from_gvk(&GroupVersionKind::gvk(
        "k8s.cni.cncf.io",
        "v1",
        "NetworkAttachmentDefinition",
    ));
    let api: Api<DynamicObject> = Api::all_with(client.clone(), &ar);
    match api.list(&ListParams::default().limit(1)).await {
        Ok(_) => Some(true),
        Err(kube::Error::Api(a)) if a.code == 404 => Some(false),
        Err(_) => None,
    }
}

pub async fn hotplug_readiness_handler(State(state): State<SharedState>) -> impl IntoResponse {
    let client = state.read().await.client().client();
    let multus = multus_installed(&client).await;
    let body = match kubevirt_cr(&client).await {
        Ok((cr, _)) => {
            let cfg = cr
                .data
                .pointer("/spec/configuration")
                .cloned()
                .unwrap_or_default();
            let version = cr
                .data
                .pointer("/status/observedKubeVirtVersion")
                .and_then(Value::as_str)
                .map(str::to_string);
            readiness(true, version.as_deref(), &cfg, multus)
        }
        Err(_) => readiness(false, None, &Value::Null, multus),
    };
    Json(body).into_response()
}

pub async fn hotplug_enable_gate_handler(
    State(state): State<SharedState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let client = state.read().await.client().client();
    let outcome: Result<Value, (u16, &'static str, String)> = async {
        let (cr, api) = kubevirt_cr(&client).await?;
        let cfg = cr
            .data
            .pointer("/spec/configuration")
            .cloned()
            .unwrap_or_default();
        match enable_gate_patch(&cfg, cr.metadata.resource_version.as_deref()) {
            None => Ok(json!({ "gate": GATE, "changed": false })),
            Some(patch) => {
                api.patch(
                    cr.metadata.name.as_deref().unwrap_or("kubevirt"),
                    &kube::api::PatchParams::default(),
                    &kube::api::Patch::Merge(&patch),
                )
                .await
                .map_err(patch_error)?;
                Ok(json!({ "gate": GATE, "changed": true }))
            }
        }
    }
    .await;
    record_audit(
        &state,
        &headers,
        crate::audit_trail::AuditAction::ConfigChange,
        "kubevirt-feature-gate",
        GATE,
        outcome.is_ok(),
        Some(match &outcome {
            Ok(_) => format!("enable {GATE}"),
            Err((_, c, m)) => format!("enable {GATE} failed: {c}: {m}"),
        }),
    )
    .await;
    reply(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(gates: &[&str]) -> Value {
        json!({ "developerConfiguration": { "featureGates": gates } })
    }

    #[test]
    fn patch_adds_the_gate_and_keeps_the_others() {
        let p = enable_gate_patch(&cfg(&["GPU", "LiveMigration"]), Some("42")).unwrap();
        assert_eq!(
            p["spec"]["configuration"]["developerConfiguration"]["featureGates"],
            json!(["GPU", "LiveMigration", "HotplugNICs"])
        );
        assert_eq!(p["metadata"]["resourceVersion"], "42");
    }

    #[test]
    fn patch_works_when_no_gates_are_set_at_all() {
        let p = enable_gate_patch(&Value::Null, None).unwrap();
        assert_eq!(
            p["spec"]["configuration"]["developerConfiguration"]["featureGates"],
            json!(["HotplugNICs"])
        );
        assert!(p.get("metadata").is_none());
    }

    #[test]
    fn no_patch_when_already_on() {
        assert!(enable_gate_patch(&cfg(&["HotplugNICs"]), Some("1")).is_none());
        assert!(gate_enabled(&cfg(&["x", "HotplugNICs"])));
        assert!(!gate_enabled(&cfg(&["x"])));
    }

    #[test]
    fn readiness_lists_what_is_missing() {
        let r = readiness(true, Some("v1.3.1"), &cfg(&[]), Some(false));
        assert_eq!(r["ready"], false);
        assert_eq!(r["steps"][0]["action"], "enable-gate");
        assert!(r["steps"][1]["command"]
            .as_str()
            .unwrap()
            .contains("multus-daemonset-thick.yml"));
        assert_eq!(r["kubevirt"]["version"], "v1.3.1");
    }

    #[test]
    fn ready_only_when_both_are_in_place() {
        let r = readiness(true, None, &cfg(&["HotplugNICs"]), Some(true));
        assert_eq!(r["ready"], true);
        let unknown = readiness(true, None, &cfg(&["HotplugNICs"]), None);
        assert_eq!(unknown["ready"], false);
        assert_eq!(unknown["steps"][1]["unknown"], true);
        assert!(unknown["steps"][1]["command"].is_null());
    }

    #[test]
    fn no_kubevirt_means_no_enable_action() {
        let r = readiness(false, None, &Value::Null, Some(true));
        assert_eq!(r["ready"], false);
        assert!(r["steps"][0]["action"].is_null());
    }
}
