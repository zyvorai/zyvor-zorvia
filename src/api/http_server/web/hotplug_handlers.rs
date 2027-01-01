// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Fabric-compat CPU/memory/disk/NIC hotplug for running VMs.
//!
//! The request field names (`count`, `size_mb`, `path`, `bus`, `bridge`,
//! `model`) match `web/src/api/hotplug.ts` exactly — the frontend contract is
//! unchanged. `path`/`bridge` are reinterpreted server-side as the target
//! PVC/DataVolume name and Multus NetworkAttachmentDefinition name
//! respectively, since that is what KubeVirt's addvolume/addinterface
//! subresources actually take (not a filesystem path or bridge device).

use super::*;
use crate::kube::HotplugOutcome;
use axum::extract::Json as AxumJson;
use serde_json::json;

/// Merge the live-convergence outcome of a CPU/memory hotplug into the VM's
/// JSON representation, so the caller can tell "accepted" from "actually
/// applied" -- see `HotplugOutcome`.
fn with_hotplug_outcome(
    mut vm_json: serde_json::Value,
    outcome: HotplugOutcome,
) -> axum::response::Response {
    let (status, converged, restart_required) = match outcome {
        HotplugOutcome::Converged => (StatusCode::OK, true, false),
        HotplugOutcome::RestartRequired => (StatusCode::ACCEPTED, false, true),
        HotplugOutcome::Pending => (StatusCode::ACCEPTED, false, false),
    };
    if let Some(obj) = vm_json.as_object_mut() {
        obj.insert("hotplug_converged".to_string(), json!(converged));
        obj.insert("restart_required".to_string(), json!(restart_required));
    }
    (status, Json(vm_json)).into_response()
}

#[derive(Debug, Deserialize)]
pub struct HotplugCpuBody {
    pub count: u32,
}

#[derive(Debug, Deserialize)]
pub struct HotplugMemoryBody {
    pub size_mb: u64,
}

#[derive(Debug, Deserialize)]
pub struct HotplugDiskBody {
    pub path: String,
    #[serde(default)]
    pub bus: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct HotplugNicBody {
    pub bridge: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub model: Option<String>,
}

/// Record a hotplug change, successful or not.
async fn audit_hotplug<T, E: std::fmt::Display>(
    state: &SharedState,
    headers: &HeaderMap,
    vm: &str,
    what: &str,
    result: &Result<T, E>,
) {
    let (success, detail) = match result {
        Ok(_) => (true, what.to_string()),
        Err(e) => {
            let (_, _, msg) = crate::kube::lifecycle::classify_hotplug_error(what, &e.to_string());
            (false, msg)
        }
    };
    record_audit(
        state,
        headers,
        crate::audit_trail::AuditAction::ConfigChange,
        "vm",
        vm,
        success,
        Some(detail),
    )
    .await;
}

fn hotplug_error_response(action: &str, e: impl std::fmt::Display) -> axum::response::Response {
    // classify_hotplug_error is itself the sanitizer here — it inspects the
    // raw error text and returns an already-safe message. Running the
    // generic sanitize_error() first would collapse our own structured
    // errors (which don't start with kube-rs's "ApiError" prefix) to
    // "Internal server error" before classify_hotplug_error ever sees them.
    let raw = e.to_string();
    let (code, kind, msg) = crate::kube::lifecycle::classify_hotplug_error(action, &raw);
    // classify_hotplug_error's pattern matching on raw k8s/subresource error
    // text is inherently heuristic (e.g. a bare 404 with no structured
    // "NotFound" reason could mean the object is missing, or that the
    // addinterface/removeinterface subresource route itself doesn't exist
    // on this KubeVirt version) — log the raw text on every non-2xx outcome
    // so a misclassification is diagnosable server-side instead of only
    // showing the client a possibly-misleading classified message.
    log::debug!("{action} classified as {kind} ({code}) from raw: {raw}");
    let (st, j) = err_json(code, kind, &msg);
    (st, j).into_response()
}

pub async fn fabric_hotplug_cpu(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(name): Path<String>,
    AxumJson(body): AxumJson<HotplugCpuBody>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);
    let result = client.hotplug_cpu(&namespace, &name, body.count).await;
    audit_hotplug(&state, &headers, &name, "hotplug CPU", &result).await;
    match result {
        Ok((vm, outcome)) => {
            let vm_json = fabric_vm_json(&VmInfo::from_vm_with_ip(&vm, None));
            with_hotplug_outcome(vm_json, outcome)
        }
        Err(e) => hotplug_error_response("hotplug CPU", e),
    }
}

pub async fn fabric_hotplug_memory(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(name): Path<String>,
    AxumJson(body): AxumJson<HotplugMemoryBody>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);

    let current_mib = match client.get_vm(&namespace, &name).await {
        Ok(vm) => vm
            .spec
            .template
            .spec
            .domain
            .memory
            .as_ref()
            .and_then(|m| m.guest.as_deref())
            .and_then(crate::storage::parse_size_to_bytes)
            .map(|b| b / (1024 * 1024))
            .unwrap_or(0),
        Err(e) => return hotplug_error_response("hotplug memory", e),
    };
    let target_mib = current_mib.saturating_add(body.size_mb);
    let target = if target_mib >= 1024 && target_mib % 1024 == 0 {
        format!("{}Gi", target_mib / 1024)
    } else {
        format!("{target_mib}Mi")
    };

    let result = client.hotplug_memory(&namespace, &name, &target).await;
    audit_hotplug(&state, &headers, &name, "hotplug memory", &result).await;
    match result {
        Ok((vm, outcome)) => {
            let vm_json = fabric_vm_json(&VmInfo::from_vm_with_ip(&vm, None));
            with_hotplug_outcome(vm_json, outcome)
        }
        Err(e) => hotplug_error_response("hotplug memory", e),
    }
}

pub async fn fabric_hotplug_disk(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(name): Path<String>,
    AxumJson(body): AxumJson<HotplugDiskBody>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);

    let volume_name = format!(
        "hotplug-{}",
        body.path.trim().trim_start_matches('/').replace('/', "-")
    );
    let result = client
        .add_volume(
            &namespace,
            &name,
            &volume_name,
            body.path.trim(),
            body.bus.as_deref(),
            false,
        )
        .await;
    audit_hotplug(&state, &headers, &name, "hotplug disk", &result).await;
    match result {
        Ok(()) => Json(json!({ "device_id": volume_name, "claim": body.path })).into_response(),
        Err(e) => hotplug_error_response("hotplug disk", e),
    }
}

pub async fn fabric_hotunplug_disk(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path((name, device_id)): Path<(String, String)>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);
    let result = client.remove_volume(&namespace, &name, &device_id).await;
    audit_hotplug(&state, &headers, &name, "hot-remove disk", &result).await;
    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => hotplug_error_response("hot-remove disk", e),
    }
}

pub async fn fabric_hotplug_nic(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(name): Path<String>,
    AxumJson(body): AxumJson<HotplugNicBody>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);

    let iface_name = format!("hotplug-{}", body.bridge.trim());
    let result = client
        .add_interface(&namespace, &name, &iface_name, body.bridge.trim())
        .await;
    audit_hotplug(&state, &headers, &name, "hotplug NIC", &result).await;
    match result {
        Ok(()) => Json(json!({ "device_id": iface_name, "network": body.bridge })).into_response(),
        Err(e) => hotplug_error_response("hotplug NIC", e),
    }
}

pub async fn fabric_hotunplug_nic(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path((name, device_id)): Path<(String, String)>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);
    let result = client.remove_interface(&namespace, &name, &device_id).await;
    audit_hotplug(&state, &headers, &name, "hot-remove NIC", &result).await;
    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => hotplug_error_response("hot-remove NIC", e),
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResizeBody {
    pub cpus: Option<u32>,
    pub memory_mib: Option<u64>,
}

/// Set a VM's vCPUs and/or memory to absolute values. A running VM is hot-plugged (growing only,
/// and only with headroom); a stopped one has its spec changed. Everything is checked before
/// anything is changed.
pub async fn fabric_resize_vm(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(name): Path<String>,
    AxumJson(body): AxumJson<ResizeBody>,
) -> axum::response::Response {
    let (namespace, client) = {
        let s = state.read().await;
        (s.vm_namespace(), s.client())
    };
    let vm = match client.get_vm(&namespace, &name).await {
        Ok(vm) => vm,
        Err(e) => return hotplug_error_response("resize VM", e),
    };
    // Only a definite "no instance" counts as stopped.
    let running = match client.get_vmi(&namespace, &name).await {
        Ok(vmi) => !matches!(
            vmi.status.as_ref().and_then(|s| s.phase.as_deref()),
            Some("Succeeded" | "Failed")
        ),
        Err(e) => match e.downcast_ref::<kube::Error>() {
            Some(kube::Error::Api(r)) if r.code == 404 => false,
            _ => return hotplug_error_response("resize VM", e),
        },
    };
    let plan = match plan_resize(&vm, running, body.cpus, body.memory_mib) {
        Ok(p) => p,
        Err(m) => {
            let (st, j) = err_json(409, "RESIZE_REFUSED", &m);
            return (st, j).into_response();
        }
    };
    let result = client.patch_vm(&namespace, &name, &plan).await;
    audit_hotplug(&state, &headers, &name, "resize VM", &result).await;
    match result {
        Ok(_) => (
            if running { StatusCode::ACCEPTED } else { StatusCode::OK },
            Json(json!({
                "name": name,
                "cpus": body.cpus,
                "memory_mib": body.memory_mib,
                "running": running,
                "note": if running {
                    "Accepted. The guest picks it up when KubeVirt applies the live update; check the VM for a restart-required condition."
                } else {
                    "Applied. It takes effect when the VM starts."
                },
            })),
        )
            .into_response(),
        Err(e) => hotplug_error_response("resize VM", e),
    }
}

/// The merge patch for a resize, or why it cannot be done as asked.
fn plan_resize(
    vm: &crate::kube::types::VirtualMachine,
    running: bool,
    cpus: Option<u32>,
    memory_mib: Option<u64>,
) -> Result<serde_json::Value, String> {
    if cpus.is_none() && memory_mib.is_none() {
        return Err("Give cpus, memory_mib or both".into());
    }
    let domain = &vm.spec.template.spec.domain;
    let mut patch = serde_json::Map::new();
    if let Some(n) = cpus {
        if !(1..=512).contains(&n) {
            return Err("cpus must be between 1 and 512".into());
        }
        let cpu = domain.cpu.as_ref();
        let cores = cpu.and_then(|c| c.cores).unwrap_or(1).max(1);
        let threads = cpu.and_then(|c| c.threads).unwrap_or(1).max(1);
        let sockets = cpu.and_then(|c| c.sockets).unwrap_or(1).max(1);
        let per_socket = cores * threads;
        match cpu.and_then(|c| c.max_sockets) {
            // Keep the hotplug shape: only the socket count changes.
            Some(max) => {
                if !n.is_multiple_of(per_socket) {
                    return Err(format!(
                        "This VM has {per_socket} vCPUs per socket; ask for a multiple of that"
                    ));
                }
                let new = n / per_socket;
                if running && new < sockets {
                    return Err("Stop the VM to remove vCPUs".into());
                }
                if running && new > max {
                    return Err(format!(
                        "A running VM can grow to {} vCPUs; stop it to go further",
                        max * per_socket
                    ));
                }
                patch.insert(
                    "cpu".into(),
                    json!({ "sockets": new, "maxSockets": max.max(new) }),
                );
            }
            None if running => {
                return Err("This VM has no CPU hotplug headroom; stop it to resize".into())
            }
            None => {
                patch.insert(
                    "cpu".into(),
                    json!({ "cores": n, "sockets": 1, "threads": 1 }),
                );
            }
        }
    }
    if let Some(mib) = memory_mib {
        if !(256..=4 * 1024 * 1024).contains(&mib) {
            return Err("memory_mib must be between 256 and 4194304".into());
        }
        let bytes = |q: &str| crate::storage::parse_size_to_bytes(q);
        let want = mib * 1024 * 1024;
        let memory = domain.memory.as_ref();
        let guest = memory.and_then(|m| m.guest.as_deref());
        let max = memory.and_then(|m| m.max_guest.as_deref());
        let has_request = domain
            .resources
            .requests
            .as_ref()
            .is_some_and(|r| r.contains_key("memory"));
        let quantity = format!("{mib}Mi");
        let mut new_memory = serde_json::Map::new();
        if running {
            let max = max.ok_or("This VM has no memory hotplug headroom; stop it to resize")?;
            if guest.and_then(bytes).is_none_or(|now| want < now) {
                return Err("Stop the VM to remove memory".into());
            }
            if bytes(max).is_none_or(|m| want > m) {
                return Err(format!(
                    "A running VM can grow to {max}; stop it to go further"
                ));
            }
            new_memory.insert("guest".into(), json!(quantity));
        } else {
            if guest.is_some() || !has_request {
                new_memory.insert("guest".into(), json!(quantity));
            }
            if max.and_then(bytes).is_some_and(|m| want > m) {
                new_memory.insert("maxGuest".into(), json!(quantity));
            }
            if has_request {
                patch.insert(
                    "resources".into(),
                    json!({ "requests": { "memory": quantity } }),
                );
            }
        }
        if !new_memory.is_empty() {
            patch.insert("memory".into(), new_memory.into());
        }
    }
    Ok(json!({ "spec": { "template": { "spec": { "domain": patch } } } }))
}

#[cfg(test)]
mod resize_tests {
    use super::*;

    fn vm(domain: serde_json::Value) -> crate::kube::types::VirtualMachine {
        serde_json::from_value(json!({
            "apiVersion": "kubevirt.io/v1", "kind": "VirtualMachine",
            "metadata": { "name": "a" },
            "spec": { "template": { "spec": { "domain": domain, "volumes": [] } } },
        }))
        .unwrap()
    }

    #[test]
    fn stopped_vm_spec_is_changed() {
        let v = vm(json!({
            "devices": {}, "cpu": { "cores": 2 },
            "resources": { "requests": { "memory": "4Gi" } },
        }));
        let p = plan_resize(&v, false, Some(1), Some(2048)).unwrap();
        let d = &p["spec"]["template"]["spec"]["domain"];
        assert_eq!(d["cpu"], json!({ "cores": 1, "sockets": 1, "threads": 1 }));
        assert_eq!(d["resources"]["requests"]["memory"], "2048Mi");
        assert!(d.get("memory").is_none());
    }

    #[test]
    fn running_vm_only_grows_within_headroom() {
        let v = vm(json!({
            "devices": {}, "resources": {},
            "cpu": { "cores": 2, "sockets": 1, "maxSockets": 4 },
            "memory": { "guest": "4Gi", "maxGuest": "8Gi" },
        }));
        let p = plan_resize(&v, true, Some(4), Some(8192)).unwrap();
        assert_eq!(p["spec"]["template"]["spec"]["domain"]["cpu"]["sockets"], 2);
        for (cpus, mem) in [
            (Some(3), None),
            (Some(10), None),
            (None, Some(2048)),
            (None, Some(16_384)),
            // One half refused means nothing is changed.
            (Some(4), Some(16_384)),
            (None, None),
        ] {
            assert!(
                plan_resize(&v, true, cpus, mem).is_err(),
                "{cpus:?} {mem:?}"
            );
        }
        let bare = vm(json!({ "devices": {}, "resources": {} }));
        assert!(plan_resize(&bare, true, Some(2), None).is_err());
    }
}
