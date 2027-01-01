// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Fabric-compat VM create / images / port-forwards / cloud-init / clone / metrics.

use super::*;
use crate::config::{
    validate_vm_config, DiskConfig, FeaturesConfig, FirmwareConfig, InterfaceConfig,
    VMConfigBuilder,
};
use crate::snapshots::{SnapshotConfig, SnapshotManager};
use axum::extract::Json as AxumJson;
use serde_json::json;

#[derive(Debug, Deserialize)]
pub struct FabricCreateVmRequest {
    pub name: String,
    pub image: String,
    pub cpus: u32,
    pub memory: u64,
    #[serde(default)]
    pub disk: Option<u64>,
    #[serde(default)]
    pub port_forwards: Option<Vec<FabricPortForward>>,
    #[serde(default)]
    pub network_tap: Option<bool>,
    /// Accepted for forward-compat with the create-VM wizard's payload; not
    /// yet wired into VM creation.
    #[serde(default)]
    #[allow(dead_code)]
    pub network_static_ip: Option<bool>,
    #[serde(default)]
    pub tenant: Option<String>,
    #[serde(default)]
    pub labels: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub guest_os: Option<String>,
    #[serde(default)]
    pub cloud_init: Option<FabricCloudInit>,
    /// Install an in-guest agent through cloud-init: `zyvor` (GuestKit's agent,
    /// checksum-verified), `qemu` (qemu-guest-agent) or `none`. Defaults to
    /// `ZORVIA_GUEST_AGENT`, else none. See `crate::guest_agent`.
    #[serde(default)]
    pub guest_agent: Option<String>,
    #[serde(default)]
    pub expose_ssh: Option<bool>,
    #[serde(default)]
    pub expose_vnc: Option<bool>,
    #[serde(default)]
    pub expose_rdp: Option<bool>,
    #[serde(default)]
    pub start: Option<bool>,
    /// Maximum socket count this VM can be CPU-hotplugged up to. Defaults to
    /// 4x the initial socket count when unset. Must be declared at create
    /// time since KubeVirt cannot raise it later.
    #[serde(default)]
    pub cpu_max_sockets: Option<u32>,
    /// Maximum guest memory (MiB) this VM can be memory-hotplugged up to.
    /// Defaults to 2x the initial memory when unset.
    #[serde(default)]
    pub memory_max_guest_mb: Option<u64>,

    // ── Advanced (Phase 2): full VMConfig surface, all optional ──
    /// CPU model (e.g. "host-passthrough", "Haswell").
    #[serde(default)]
    pub cpu_model: Option<String>,
    /// Pin vCPUs to physical CPUs for latency-sensitive workloads.
    #[serde(default)]
    pub cpu_dedicated_placement: Option<bool>,
    /// Isolate the QEMU emulator thread from vCPU threads.
    #[serde(default)]
    pub cpu_isolate_emulator_thread: Option<bool>,
    /// Give the guest the host's NUMA topology. Needs `cpu_dedicated_placement` and
    /// `memory_hugepages_page_size` (KubeVirt refuses it otherwise).
    #[serde(default)]
    pub cpu_numa_passthrough: Option<bool>,
    /// Hugepages page size (e.g. "2Mi", "1Gi").
    #[serde(default)]
    pub memory_hugepages_page_size: Option<String>,
    /// Firmware/bootloader: `{"bootloader": "bios"}` or
    /// `{"bootloader": {"efi": {"secure_boot": true, "persistent": true}}}`.
    #[serde(default)]
    pub firmware: Option<FirmwareConfig>,
    /// Domain features: ACPI/APIC/HyperV enlightenments/SMM.
    #[serde(default)]
    pub features: Option<FeaturesConfig>,
    /// Machine type (e.g. "q35").
    #[serde(default)]
    pub machine_type: Option<String>,
    /// Attach a TPM 2.0 device.
    #[serde(default)]
    pub enable_tpm: Option<bool>,
    /// Attach a virtio-rng device.
    #[serde(default)]
    pub enable_rng: Option<bool>,
    /// Full disk list, overriding the single-disk `image`/`disk` shorthand
    /// when present. Each entry matches `VMConfig`'s `DiskConfig` JSON shape
    /// (the same shape the CLI's `--from-file` accepts).
    #[serde(default)]
    pub disks: Option<Vec<DiskConfig>>,
    /// Full interface list, overriding the single-NIC `network_tap` shorthand
    /// when present. Each entry matches `VMConfig`'s `InterfaceConfig` shape.
    #[serde(default)]
    pub interfaces: Option<Vec<InterfaceConfig>>,
    /// GPUs / host devices to pass through (device-plugin resources). Checked against
    /// the cluster before the VM is created; see `crate::devices`.
    #[serde(default)]
    pub devices: Option<Vec<crate::config::HostDeviceConfig>>,
}

#[derive(Debug, Deserialize)]
pub struct FabricCloudInit {
    #[serde(default)]
    pub user_data: Option<String>,
    #[serde(default)]
    pub hostname: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub ssh_authorized_keys: Option<Vec<String>>,
    #[serde(default)]
    pub password: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FabricPortForward {
    pub host_port: i32,
    pub guest_port: i32,
    #[serde(default = "default_tcp")]
    pub protocol: String,
}

fn default_tcp() -> String {
    "tcp".into()
}

#[derive(Debug, Deserialize)]
pub struct CloudInitPostBody {
    #[serde(default)]
    pub instance_id: Option<String>,
    #[serde(default)]
    pub hostname: Option<String>,
    #[serde(default)]
    pub user_data: Option<String>,
    /// Accepted from the cloud-init NoCloud seed request; only `user_data`
    /// is applied today, meta-data/network-config are not yet templated in.
    #[serde(default)]
    #[allow(dead_code)]
    pub meta_data: Option<serde_json::Value>,
    #[serde(default)]
    #[allow(dead_code)]
    pub network_config: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct CloneBody {
    pub target_name: String,
    /// `cdi` (default) creates a CDI DataVolume from the source PVC.
    /// `empty` allocates a blank same-size PVC.
    #[serde(default)]
    pub clone_mode: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CloudDownloadBody {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct FromVmBody {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateSnapshotBody {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub snapshot_type: Option<String>,
}

fn build_cloud_init_yaml(ci: &FabricCloudInit, hostname_fallback: &str) -> String {
    if let Some(ud) = ci.user_data.as_ref().filter(|s| !s.trim().is_empty()) {
        return ud.clone();
    }
    let hostname = ci
        .hostname
        .clone()
        .unwrap_or_else(|| hostname_fallback.to_string());
    let username = ci.username.clone().unwrap_or_else(|| "zorvia".to_string());
    let mut lines = vec![
        "#cloud-config".to_string(),
        format!("hostname: {hostname}"),
        "manage_etc_hosts: true".to_string(),
        "users:".to_string(),
        format!("  - name: {username}"),
        "    sudo: ALL=(ALL) NOPASSWD:ALL".to_string(),
        "    shell: /bin/bash".to_string(),
        "    groups: sudo".to_string(),
    ];
    if let Some(keys) = &ci.ssh_authorized_keys {
        if !keys.is_empty() {
            lines.push("    ssh_authorized_keys:".into());
            for k in keys {
                lines.push(format!("      - {k}"));
            }
        }
    }
    if let Some(pw) = &ci.password {
        if !pw.is_empty() {
            lines.push("chpasswd:".into());
            lines.push("  list: |".into());
            lines.push(format!("    {username}:{pw}"));
            lines.push("  expire: false".into());
            lines.push("ssh_pwauth: true".into());
        }
    }
    lines.push("package_update: false".into());
    lines.join("\n")
}

fn memory_to_kube(mib: u64) -> String {
    if mib >= 1024 && mib.is_multiple_of(1024) {
        format!("{}Gi", mib / 1024)
    } else {
        format!("{}Mi", mib)
    }
}

pub async fn fabric_list_images() -> impl IntoResponse {
    // See docs/GOLDEN_IMAGES.md for CDI golden import of the same sources.
    Json(json!(crate::kube::catalog::disk_image_catalog()))
}

pub async fn fabric_list_cloud_images() -> impl IntoResponse {
    let images = crate::kube::catalog::cloud_images_from_templates();
    Json(json!(images))
}

pub async fn fabric_list_downloads() -> impl IntoResponse {
    let jobs = crate::golden_images::jobs::DownloadRegistry::global().list();
    Json(json!(jobs))
}

pub async fn fabric_start_download(
    State(state): State<SharedState>,
    AxumJson(body): AxumJson<CloudDownloadBody>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.namespace.clone();
    let client = s.client();
    drop(s);
    match crate::golden_images::jobs::DownloadRegistry::global()
        .start(&body.name, &namespace, &client)
        .await
    {
        Ok(job) => (StatusCode::ACCEPTED, Json(json!(job))).into_response(),
        Err(e) => {
            let (st, j) = err_json(404, "NOT_FOUND", &e.to_string());
            (st, j).into_response()
        }
    }
}

pub async fn fabric_create_image_from_vm(
    State(state): State<SharedState>,
    Path(vm_name): Path<String>,
    AxumJson(body): AxumJson<FromVmBody>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.namespace.clone();
    let client = s.client();
    drop(s);

    match crate::golden_images::convert::ConvertRegistry::global()
        .start(&vm_name, &body.name, &namespace, &client)
        .await
    {
        Ok(job) => (StatusCode::ACCEPTED, Json(json!({"job_id": job.id}))).into_response(),
        Err(crate::golden_images::convert::ConvertStartError::VmNotFound(e)) => {
            let (st, j) = err_json(404, "NOT_FOUND", &sanitize_error(&e));
            (st, j).into_response()
        }
        Err(crate::golden_images::convert::ConvertStartError::NoPersistentDisk(e)) => {
            let (st, j) = err_json(400, "NO_PERSISTENT_DISK", &e);
            (st, j).into_response()
        }
        Err(crate::golden_images::convert::ConvertStartError::Queue(e)) => {
            let (st, j) = err_json(500, "QUEUE_FAILED", &sanitize_error(&e));
            (st, j).into_response()
        }
    }
}

pub async fn fabric_get_convert_job(Path(id): Path<String>) -> impl IntoResponse {
    match crate::golden_images::convert::ConvertRegistry::global().get(&id) {
        Some(job) => Json(json!(job)).into_response(),
        None => {
            let (st, j) = err_json(404, "NOT_FOUND", "conversion job not found");
            (st, j).into_response()
        }
    }
}

/// Extract the human-readable reason from a Kubernetes admission-webhook denial,
/// e.g. `... denied the request: snapshot feature gate not enabled: Invalid (Status {...`.
///
/// Webhook reasons are written for the API caller and are safe and actionable to
/// show, unlike arbitrary internal errors that `sanitize_error` masks.
fn admission_denial_reason(chain: &str) -> Option<String> {
    const MARKER: &str = "denied the request: ";
    let rest = &chain[chain.find(MARKER)? + MARKER.len()..];
    let end = rest
        .find(": Invalid (Status")
        .or_else(|| rest.find(" (Status"))
        .unwrap_or(rest.len())
        .min(300);
    let reason = rest[..end].trim().trim_end_matches(':').trim();
    if reason.is_empty() {
        None
    } else {
        Some(reason.to_string())
    }
}

/// Default memory-hotplug ceiling (`maxGuest`) for a new VM, in MiB.
///
/// KubeVirt's admission webhook rejects `maxGuest` on guests under 1 GiB
/// ("Memory hotplug is only available for VMs with at least 1Gi of guest
/// memory"), so small VMs are created without hotplug headroom instead of
/// failing to create at all.
fn default_max_guest_mib(memory_mib: u64) -> Option<u64> {
    (memory_mib >= 1024).then(|| memory_mib.saturating_mul(2))
}

pub async fn fabric_create_vm(
    State(state): State<SharedState>,
    headers: HeaderMap,
    AxumJson(req): AxumJson<FabricCreateVmRequest>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.namespace.clone();
    let client = s.client();
    drop(s);

    if req.name.is_empty() {
        let (st, j) = err_json(400, "INVALID", "VM name is required");
        return (st, j).into_response();
    }

    let guest_os = req
        .guest_os
        .as_deref()
        .unwrap_or("linux")
        .to_ascii_lowercase();
    let disk_gb = req.disk.unwrap_or(20).max(1);
    let disk_size = format!("{disk_gb}Gi");
    let mem = memory_to_kube(req.memory.max(256));
    let cpus = req.cpus.max(1);

    let max_sockets = req
        .cpu_max_sockets
        .unwrap_or_else(|| cpus.saturating_mul(4))
        .max(1);
    let max_guest_mib = req
        .memory_max_guest_mb
        .or_else(|| default_max_guest_mib(req.memory.max(256)));

    let mut builder = VMConfigBuilder::new(&req.name)
        .namespace(&namespace)
        .cpu(cpus, 1, 1)
        .cpu_max_sockets(max_sockets)
        .memory(&mem);
    if let Some(max_guest_mib) = max_guest_mib {
        builder = builder.max_guest_memory(memory_to_kube(max_guest_mib));
    }

    if let Some(model) = &req.cpu_model {
        builder = builder.cpu_model(model);
    }
    if let Some(dedicated) = req.cpu_dedicated_placement {
        builder = builder.dedicated_cpu_placement(dedicated);
    }
    if let Some(isolate) = req.cpu_isolate_emulator_thread {
        builder = builder.isolate_emulator_thread(isolate);
    }
    if let Some(page_size) = &req.memory_hugepages_page_size {
        builder = builder.hugepages(page_size);
    }
    if let Some(numa) = req.cpu_numa_passthrough {
        builder = builder.numa_guest_mapping_passthrough(numa);
    }
    if let Some(machine_type) = &req.machine_type {
        builder = builder.machine_type(machine_type);
    }
    if let Some(firmware) = req.firmware.clone() {
        builder = builder.firmware(firmware);
    }
    if let Some(features) = req.features.clone() {
        builder = builder.features(features);
    }
    if req.enable_tpm.unwrap_or(false) {
        builder = builder.enable_tpm();
    }
    if req.enable_rng.unwrap_or(false) {
        builder = builder.enable_rng();
    }

    if let Some(disks) = req.disks.clone().filter(|d| !d.is_empty()) {
        for disk in disks {
            builder = builder.add_disk(disk);
        }
    } else {
        let image = req.image.trim();
        if image.is_empty() || image.starts_with("blank:") {
            let size = image
                .strip_prefix("blank:")
                .unwrap_or(&disk_size)
                .to_string();
            builder = builder.add_blank_disk("rootdisk", size, 1);
        } else if let Some(pvc) = image.strip_prefix("pvc:") {
            builder = builder.add_pvc_disk("rootdisk", pvc, &disk_size, 1);
        } else if let Some(dv) = image.strip_prefix("datavolume:") {
            // A golden image imported via the cloud-image download flow
            // (DownloadJob.output_path) — an already-created CDI DataVolume.
            builder = builder.add_data_volume_disk("rootdisk", dv, &disk_size, 1);
        } else if image.contains('/') || image.contains(':') {
            // OCI containerdisk reference
            builder = builder.add_container_disk("rootdisk", image, 1);
        } else {
            builder = builder.add_blank_disk("rootdisk", &disk_size, 1);
        }
    }

    let devices = req.devices.clone().unwrap_or_default();
    for d in &devices {
        if let Err(e) = d.validate() {
            let (st, j) = err_json(400, "INVALID", &e);
            return (st, j).into_response();
        }
    }
    let sriov = super::devices_handlers::sriov_names(req.interfaces.as_deref().unwrap_or_default());
    let placement = crate::devices::PlacementRequest {
        dedicated_cpus: req.cpu_dedicated_placement == Some(true),
        numa_passthrough: req.cpu_numa_passthrough == Some(true),
        hugepages: req.memory_hugepages_page_size.clone(),
    };
    // A VM that asks for hardware the cluster cannot give would sit Pending: refuse it now.
    let issues = super::devices_handlers::preflight_for_create(
        &client.client(),
        &namespace,
        &devices,
        &sriov,
        &placement,
    )
    .await;
    if crate::devices::has_errors(&issues) {
        let msg = issues
            .iter()
            .filter(|i| i.severity == "error")
            .map(|i| format!("{}: {}", i.subject, i.message))
            .collect::<Vec<_>>()
            .join("; ");
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": { "code": "DEVICE_PREFLIGHT_FAILED", "message": msg }, "issues": issues })),
        )
            .into_response();
    }
    for d in devices {
        builder = match d.kind {
            crate::config::HostDeviceKind::Gpu => builder.add_gpu(d.name, d.device_name),
            crate::config::HostDeviceKind::HostDevice => {
                builder.add_host_device(d.name, d.device_name)
            }
        };
    }

    if let Some(interfaces) = req.interfaces.clone().filter(|i| !i.is_empty()) {
        for iface in interfaces {
            builder = builder.add_interface(iface);
        }
    } else if req.network_tap.unwrap_or(false) {
        builder = builder.add_bridge_network("default");
    } else {
        builder = builder.add_pod_network("default");
    }

    if guest_os != "windows" {
        let ud = match &req.cloud_init {
            Some(ci) => build_cloud_init_yaml(ci, &req.name),
            // Minimal Linux cloud-init so images that expect a datasource still boot.
            None => format!(
                "#cloud-config\nhostname: {}\nmanage_etc_hosts: true\nusers:\n  - name: zorvia\n    sudo: ALL=(ALL) NOPASSWD:ALL\n    shell: /bin/bash\n",
                req.name
            ),
        };
        let kind = match req.guest_agent.as_deref() {
            Some(k) => crate::guest_agent::AgentKind::parse(k),
            None => Ok(crate::guest_agent::AgentKind::from_env_default()),
        };
        let merged = kind.and_then(|kind| {
            let pkg = crate::guest_agent::AgentPackage::from_env()?;
            crate::guest_agent::merge_cloud_init(&ud, kind, &pkg)
        });
        match merged {
            Ok(ud) => builder = builder.cloud_init(ud),
            Err(e) => {
                let (st, j) = err_json(400, "INVALID", &e.to_string());
                return (st, j).into_response();
            }
        }
    }

    if let Some(labels) = &req.labels {
        for (k, v) in labels {
            builder = builder.label(k, v);
        }
    }
    if let Some(tenant) = &req.tenant {
        builder = builder.label("tenant", tenant);
    }
    builder = builder.label("zorvia.io/guest-os", &guest_os);

    let config = builder.build();
    if let Err(e) = validate_vm_config(&config) {
        let (st, j) = err_json(400, "INVALID_CONFIG", &e.to_string());
        return (st, j).into_response();
    }

    // Resource pool limits are advisory: warnings go in the response, never block creation.
    let pool_warnings = super::resource_pool_handlers::create_advisory(
        &client,
        req.labels.as_ref(),
        cpus,
        req.memory.max(256),
    )
    .await;

    let create_result = client.create_vm(&config).await;
    record_audit(
        &state,
        &headers,
        crate::audit_trail::AuditAction::Create,
        "vm",
        &req.name,
        create_result.is_ok(),
        create_result.as_ref().err().map(|e| e.to_string()),
    )
    .await;
    super::webhook_handlers::dispatch_webhook_event(
        WebhookEvent::VMCreated,
        &req.name,
        create_result.is_ok(),
    )
    .await;
    match create_result {
        Ok(_vm) => {
            // Port forwards + convenience expose flags.
            // These come before the start and guest wait: a caller that goes away during that
            // wait (closed tab, proxy timeout) drops this handler, and anything after it.
            let mut forwards = req.port_forwards.unwrap_or_default();
            if req.expose_ssh.unwrap_or(false) {
                forwards.push(FabricPortForward {
                    host_port: 0,
                    guest_port: 22,
                    protocol: "tcp".into(),
                });
            }
            if req.expose_vnc.unwrap_or(guest_os == "windows") {
                forwards.push(FabricPortForward {
                    host_port: 0,
                    guest_port: 5900,
                    protocol: "tcp".into(),
                });
            }
            if req.expose_rdp.unwrap_or(false) {
                forwards.push(FabricPortForward {
                    host_port: 0,
                    guest_port: 3389,
                    protocol: "tcp".into(),
                });
            }

            let mut pf_infos = Vec::new();
            // Exposure is best-effort once the VM exists (the VM is still created and started), but a
            // failure must reach the caller: it used to be only a server-side warning, so the console
            // reported success while the port was never opened.
            let mut pf_failures: Vec<serde_json::Value> = Vec::new();
            for f in &forwards {
                let preferred = if f.host_port >= 30000 {
                    Some(f.host_port)
                } else {
                    None
                };
                match client
                    .add_port_forward(&namespace, &req.name, f.guest_port, &f.protocol, preferred)
                    .await
                {
                    Ok(info) => pf_infos.push(info),
                    Err(e) => {
                        let fail = crate::kube::expose::classify_port_forward_error(
                            &e,
                            &namespace,
                            f.guest_port,
                        );
                        log::warn!(
                            "port-forward {}:{} failed ({}): {e:#}",
                            f.guest_port,
                            f.protocol,
                            fail.code
                        );
                        pf_failures.push(json!({
                            "guest_port": f.guest_port,
                            "protocol": f.protocol,
                            "code": fail.code,
                            "message": fail.message,
                        }));
                    }
                }
            }

            let start = req.start.unwrap_or(true);
            if start {
                let _ = client.start_vm(&namespace, &req.name).await;
                if std::env::var("ZORVIA_SKIP_GUEST_WAIT").ok().as_deref() != Some("1") {
                    let _ = client
                        .wait_until_guest_ready(&namespace, &req.name, guest_wait_secs())
                        .await;
                }
            }

            // The VM was just created; a GET by name right after can transiently
            // fail (K8s API read-after-write lag), which would otherwise report
            // "creation failed" for a VM that actually exists. Retry briefly
            // before surfacing an error to the client.
            let mut get_result = client.get_vm(&namespace, &req.name).await;
            for _ in 0..3 {
                if get_result.is_ok() {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                get_result = client.get_vm(&namespace, &req.name).await;
            }
            match get_result {
                Ok(vm) => {
                    let ip = client
                        .get_vm_ip(&namespace, &req.name)
                        .await
                        .unwrap_or(None);
                    let mut body = fabric_vm_json(&VmInfo::from_vm_with_ip(&vm, ip));
                    if let Some(obj) = body.as_object_mut() {
                        if let Ok(ready) = client.guest_ready_report(&namespace, &req.name).await {
                            obj.insert("guest_ready".into(), json!(ready));
                        }
                        obj.insert(
                            "port_forwards".into(),
                            json!(pf_infos
                                .iter()
                                .map(|p| json!({
                                    "host_port": p.host_port,
                                    "guest_port": p.guest_port,
                                    "protocol": p.protocol,
                                    "node_port": p.node_port,
                                    "expose_host": p.expose_host,
                                }))
                                .collect::<Vec<_>>()),
                        );
                    }
                    if !pool_warnings.is_empty() {
                        if let Some(obj) = body.as_object_mut() {
                            obj.insert("pool_warnings".into(), json!(pool_warnings));
                        }
                    }
                    if !pf_failures.is_empty() {
                        if let Some(obj) = body.as_object_mut() {
                            obj.insert("port_forward_errors".into(), json!(pf_failures));
                        }
                    }
                    (StatusCode::CREATED, Json(body)).into_response()
                }
                Err(e) => {
                    let (st, j) = err_json(500, "CREATE_FAILED", &sanitize_error(&e));
                    (st, j).into_response()
                }
            }
        }
        Err(e) => {
            log::error!("create_vm failed: {e}");
            // ZorviaError's own Display text (e.g. "VM 'x' already exists")
            // is safe to return as-is — it's our own message, not a raw k8s
            // error — but it doesn't start with any of sanitize_error's
            // allowed prefixes, so passing it through sanitize_error first
            // collapsed it to a generic "Internal server error" and (since
            // that check ran on the already-sanitized text) always reported
            // 500 instead of 409 for a name conflict.
            let (code, msg) = match e.downcast_ref::<crate::utils::ZorviaError>() {
                Some(crate::utils::ZorviaError::VmExists(_)) => (409, e.to_string()),
                Some(crate::utils::ZorviaError::VmNotFound(_)) => (404, e.to_string()),
                Some(crate::utils::ZorviaError::ValidationError(_))
                | Some(crate::utils::ZorviaError::ConfigError(_)) => (400, e.to_string()),
                Some(crate::utils::ZorviaError::Timeout(_)) => (504, e.to_string()),
                _ => (500, sanitize_error(&e)),
            };
            let (st, j) = err_json(code, "CREATE_FAILED", &msg);
            (st, j).into_response()
        }
    }
}

pub async fn fabric_add_port_forward(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(name): Path<String>,
    AxumJson(body): AxumJson<FabricPortForward>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);
    let preferred = if body.host_port >= 30000 {
        Some(body.host_port)
    } else {
        None
    };
    let added = client
        .add_port_forward(
            &namespace,
            &name,
            body.guest_port,
            &body.protocol,
            preferred,
        )
        .await;
    let added_failure = added
        .as_ref()
        .err()
        .map(|e| crate::kube::expose::classify_port_forward_error(e, &namespace, body.guest_port));
    record_audit(
        &state,
        &headers,
        crate::audit_trail::AuditAction::ConfigChange,
        "vm",
        &name,
        added.is_ok(),
        Some(match &added {
            Ok(_) => format!("expose guest port {}/{}", body.guest_port, body.protocol),
            Err(_) => added_failure
                .as_ref()
                .map(|f| f.message.clone())
                .unwrap_or_default(),
        }),
    )
    .await;
    match added {
        Ok(_) => match client.get_vm(&namespace, &name).await {
            Ok(vm) => {
                let ip = client.get_vm_ip(&namespace, &name).await.unwrap_or(None);
                let mut body = fabric_vm_json(&VmInfo::from_vm_with_ip(&vm, ip));
                if let Ok(pfs) = client.list_port_forwards(&namespace, &name).await {
                    if let Some(obj) = body.as_object_mut() {
                        obj.insert(
                            "port_forwards".into(),
                            json!(pfs
                                .iter()
                                .map(|p| json!({
                                    "host_port": p.host_port,
                                    "guest_port": p.guest_port,
                                    "protocol": p.protocol,
                                    "expose_host": p.expose_host,
                                }))
                                .collect::<Vec<_>>()),
                        );
                    }
                }
                Json(body).into_response()
            }
            Err(e) => {
                let (st, j) = lookup_error(&e);
                (st, j).into_response()
            }
        },
        Err(e) => {
            log::warn!("add port-forward on {name} failed: {e:#}");
            let fail = added_failure.unwrap_or_else(|| {
                crate::kube::expose::classify_port_forward_error(&e, &namespace, body.guest_port)
            });
            let (st, j) = err_json(fail.http_status, fail.code, &fail.message);
            (st, j).into_response()
        }
    }
}

pub async fn fabric_remove_port_forward(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path((name, host_port)): Path<(String, i32)>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);
    let removed = client
        .remove_port_forward(&namespace, &name, host_port)
        .await;
    record_audit(
        &state,
        &headers,
        crate::audit_trail::AuditAction::ConfigChange,
        "vm",
        &name,
        removed.is_ok(),
        Some(match &removed {
            Ok(()) => format!("remove forward on host port {host_port}"),
            Err(e) => sanitize_error(e),
        }),
    )
    .await;
    match removed {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => {
            let (st, j) = if e.to_string().starts_with("No port-forward found") {
                err_json(404, "NOT_FOUND", &e.to_string())
            } else {
                lookup_error(&e)
            };
            (st, j).into_response()
        }
    }
}

pub async fn fabric_cloud_init(
    State(state): State<SharedState>,
    Path(name): Path<String>,
    AxumJson(body): AxumJson<CloudInitPostBody>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);

    let user_data = body.user_data.unwrap_or_else(|| {
        let host = body.hostname.unwrap_or_else(|| name.clone());
        format!("#cloud-config\nhostname: {host}\nmanage_etc_hosts: true\n")
    });

    // Also annotate the VM for operators' visibility (kept even though the
    // real fix below now writes the actual cloudInitNoCloud.userData too --
    // an operator inspecting annotations can still see the last requested
    // value without decoding the volumes array).
    let annotate_patch = json!({
        "metadata": {
            "annotations": {
                "zorvia.io/cloud-init-user-data": &user_data,
                "zorvia.io/cloud-init-instance-id": body.instance_id.unwrap_or_else(|| name.clone()),
            }
        }
    });
    let vms: kube::Api<crate::kube::types::VirtualMachine> =
        kube::Api::namespaced(client.client(), &namespace);
    if let Err(e) = vms
        .patch(
            &name,
            &kube::api::PatchParams::default(),
            &kube::api::Patch::Merge(&annotate_patch),
        )
        .await
    {
        let (st, j) = err_json(500, "CLOUD_INIT_FAILED", &sanitize_error(&e));
        return (st, j).into_response();
    }

    // The actual fix: rewrite the cloudinitdisk volume's real userData, not
    // just an annotation. Takes effect on the VM's next (re)start, same as
    // the frontend's own "generate ISO, applied on next boot" framing.
    match client
        .update_cloud_init(&namespace, &name, &user_data)
        .await
    {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => {
            let (st, j) = err_json(500, "CLOUD_INIT_FAILED", &sanitize_error(&e));
            (st, j).into_response()
        }
    }
}

// ---- Tags: freeform tag names stored as `tag.zorvia.io/<name>: "true"`
// labels, reusing the vCenter-migration key/value metadata machinery in
// `crate::vcenter_ops::metadata` (already tested, already wired to the CLI's
// `zorvia inventory tag-set`/`tag-remove`). The web console's tag model is a flat
// list of names rather than key=value pairs, so each tag becomes its own
// boolean-ish label; the list is reconstructed by reading back the *keys*
// of every label with the `tag.zorvia.io/` prefix.

#[derive(Debug, Deserialize)]
pub struct SetTagsBody {
    pub tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddTagBody {
    pub tag: String,
}

fn current_tags(vm: &crate::kube::types::VirtualMachine) -> std::collections::BTreeSet<String> {
    let labels = vm.metadata.labels.clone().unwrap_or_default();
    crate::vcenter_ops::inventory::extract_prefixed(
        &labels,
        crate::vcenter_ops::inventory::TAG_PREFIX,
    )
    .into_keys()
    .collect()
}

/// Build one merge-patch covering every tag label to add/clear, so a
/// multi-tag change is a single API call instead of one round-trip per tag.
fn tags_patch(
    to_add: impl IntoIterator<Item = String>,
    to_remove: impl IntoIterator<Item = String>,
) -> Result<serde_json::Value, String> {
    let mut labels = serde_json::Map::new();
    for tag in to_add {
        let key = crate::vcenter_ops::metadata::qualified_key(
            crate::vcenter_ops::metadata::MetadataKind::Tag,
            &tag,
        )
        .map_err(|e| e.to_string())?;
        labels.insert(key, serde_json::Value::String("true".into()));
    }
    for tag in to_remove {
        let key = crate::vcenter_ops::metadata::qualified_key(
            crate::vcenter_ops::metadata::MetadataKind::Tag,
            &tag,
        )
        .map_err(|e| e.to_string())?;
        labels.insert(key, serde_json::Value::Null);
    }
    Ok(json!({ "metadata": { "labels": serde_json::Value::Object(labels) } }))
}

async fn apply_tags_patch(
    client: &crate::kube::KubeClient,
    namespace: &str,
    name: &str,
    patch: &serde_json::Value,
) -> Result<(), kube::Error> {
    let vms: kube::Api<crate::kube::types::VirtualMachine> =
        kube::Api::namespaced(client.client(), namespace);
    vms.patch(
        name,
        &kube::api::PatchParams::default(),
        &kube::api::Patch::Merge(patch),
    )
    .await?;
    Ok(())
}

pub async fn fabric_set_tags(
    State(state): State<SharedState>,
    Path(name): Path<String>,
    AxumJson(body): AxumJson<SetTagsBody>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);

    let vm = match client.get_vm(&namespace, &name).await {
        Ok(vm) => vm,
        Err(e) => {
            let (st, j) = lookup_error(&e);
            return (st, j).into_response();
        }
    };
    let existing = current_tags(&vm);
    let desired: std::collections::BTreeSet<String> = body.tags.into_iter().collect();
    let to_add = desired.difference(&existing).cloned();
    let to_remove = existing.difference(&desired).cloned();
    let patch = match tags_patch(to_add, to_remove) {
        Ok(p) => p,
        Err(e) => {
            let (st, j) = err_json(400, "INVALID_TAG", &e);
            return (st, j).into_response();
        }
    };
    match apply_tags_patch(&client, &namespace, &name, &patch).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => {
            let (st, j) = err_json(500, "TAGS_UPDATE_FAILED", &sanitize_error(&e));
            (st, j).into_response()
        }
    }
}

pub async fn fabric_add_tag(
    State(state): State<SharedState>,
    Path(name): Path<String>,
    AxumJson(body): AxumJson<AddTagBody>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);

    let patch = match tags_patch([body.tag], []) {
        Ok(p) => p,
        Err(e) => {
            let (st, j) = err_json(400, "INVALID_TAG", &e);
            return (st, j).into_response();
        }
    };
    match apply_tags_patch(&client, &namespace, &name, &patch).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => {
            let (st, j) = err_json(500, "TAGS_UPDATE_FAILED", &sanitize_error(&e));
            (st, j).into_response()
        }
    }
}

pub async fn fabric_remove_tag(
    State(state): State<SharedState>,
    Path((name, tag)): Path<(String, String)>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);

    let patch = match tags_patch([], [tag]) {
        Ok(p) => p,
        Err(e) => {
            let (st, j) = err_json(400, "INVALID_TAG", &e);
            return (st, j).into_response();
        }
    };
    match apply_tags_patch(&client, &namespace, &name, &patch).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => {
            let (st, j) = err_json(500, "TAGS_UPDATE_FAILED", &sanitize_error(&e));
            (st, j).into_response()
        }
    }
}

/// Start a clone once CDI has copied its disks. Runs beyond the request that asked for
/// it; if the API restarts meanwhile, the clone stays stopped until it is started by hand.
fn start_when_copied(
    client: crate::kube::KubeClient,
    namespace: String,
    vm: String,
    data_volumes: Vec<String>,
) {
    tokio::spawn(async move {
        for dv in &data_volumes {
            match client.wait_for_data_volume(&namespace, dv, 3600).await {
                Ok(crate::kube::cdi::DataVolumeWait::Ready) => {}
                other => {
                    log::warn!("clone {vm} left stopped: DataVolume {dv} not ready: {other:?}");
                    return;
                }
            }
        }
        if let Err(e) = client.start_vm(&namespace, &vm).await {
            log::warn!("clone {vm} copied but did not start: {e}");
        }
    });
}

/// The requested size of a source claim, for sizing its clone.
/// What a copy of a claim must keep from it.
struct SourceClaim {
    size: String,
    storage_class: Option<String>,
    volume_mode: Option<String>,
}

fn source_claim(pvc: Option<k8s_openapi::api::core::v1::PersistentVolumeClaim>) -> SourceClaim {
    let spec = pvc.and_then(|p| p.spec).unwrap_or_default();
    SourceClaim {
        size: spec
            .resources
            .and_then(|r| r.requests)
            .and_then(|mut req| req.remove("storage"))
            .map_or_else(|| "20Gi".into(), |q| q.0),
        storage_class: spec.storage_class_name,
        volume_mode: spec.volume_mode,
    }
}

/// The source's manifest as a new, stopped VM: everything it is made of (firmware, TPM,
/// machine type, every NIC) with its own name, MAC addresses and disks. `claims` maps
/// volume names to the copied claims.
fn clone_manifest(
    source: &serde_json::Value,
    target: &str,
    claims: &std::collections::HashMap<String, String>,
) -> Result<serde_json::Value, String> {
    use serde_json::{json, Value};
    let source_name = source["metadata"]["name"].as_str().unwrap_or_default();
    let mut spec = source["spec"].clone();
    let object = spec.as_object_mut().ok_or("source VM has no spec")?;
    object.remove("running");
    object.remove("dataVolumeTemplates");
    object.insert("runStrategy".into(), json!("Halted"));

    // Labels that named the source now name the clone.
    let renamed = |labels: &Value| -> Value {
        let mut labels = labels.as_object().cloned().unwrap_or_default();
        for value in labels.values_mut() {
            if value.as_str() == Some(source_name) {
                *value = json!(target);
            }
        }
        Value::Object(labels)
    };
    if let Some(template) = spec.pointer_mut("/template/metadata") {
        if template.get("labels").is_some() {
            template["labels"] = renamed(&template["labels"]);
        }
    }
    // A clone is another machine: it must not share the source's identity.
    if let Some(firmware) = spec
        .pointer_mut("/template/spec/domain/firmware")
        .and_then(Value::as_object_mut)
    {
        firmware.remove("uuid");
        firmware.remove("serial");
    }
    if let Some(interfaces) = spec
        .pointer_mut("/template/spec/domain/devices/interfaces")
        .and_then(Value::as_array_mut)
    {
        for iface in interfaces {
            if iface.get("macAddress").is_some() {
                iface["macAddress"] = json!(crate::kube::random_mac_address());
            }
        }
    }
    if let Some(volumes) = spec
        .pointer_mut("/template/spec/volumes")
        .and_then(Value::as_array_mut)
    {
        for volume in volumes {
            let name = volume["name"].as_str().unwrap_or_default().to_string();
            if volume.get("persistentVolumeClaim").is_some() || volume.get("dataVolume").is_some() {
                let claim = claims
                    .get(&name)
                    .ok_or_else(|| format!("disk '{name}' was not copied"))?;
                *volume = json!({ "name": name, "persistentVolumeClaim": { "claimName": claim } });
            } else if volume.get("hostDisk").is_some() || volume.get("ephemeral").is_some() {
                return Err(format!(
                    "disk '{name}' cannot be copied: the clone would share it with the source"
                ));
            } else if let Some(user_data) = volume
                .pointer("/cloudInitNoCloud/userData")
                .and_then(Value::as_str)
            {
                let old = format!("hostname: {source_name}");
                let user_data = user_data
                    .lines()
                    .map(|line| match line == old {
                        true => format!("hostname: {target}"),
                        false => line.to_string(),
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                volume["cloudInitNoCloud"]["userData"] = json!(user_data);
            }
        }
    }

    let mut metadata = json!({
        "name": target,
        "namespace": source["metadata"]["namespace"],
        "labels": renamed(&source["metadata"]["labels"]),
    });
    let annotations: serde_json::Map<String, Value> = source["metadata"]["annotations"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(key, _)| {
            !key.starts_with("kubectl.kubernetes.io/") && !key.starts_with("kubevirt.io/")
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    metadata["annotations"] = Value::Object(annotations);

    Ok(json!({
        "apiVersion": source["apiVersion"],
        "kind": source["kind"],
        "metadata": metadata,
        "spec": spec,
    }))
}

/// A disk of the source that needs its own copy.
struct DiskCopy {
    volume: String,
    source_claim: String,
    clone_claim: String,
}

fn disks_to_copy(source: &serde_json::Value, target: &str) -> Vec<DiskCopy> {
    source["spec"]["template"]["spec"]["volumes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| {
            let volume = v["name"].as_str()?.to_string();
            let source_claim = v["persistentVolumeClaim"]["claimName"]
                .as_str()
                .or_else(|| v["dataVolume"]["name"].as_str())?
                .to_string();
            let clone_claim = crate::kube::cdi::clone_dv_name(target, &volume);
            Some(DiskCopy {
                volume,
                source_claim,
                clone_claim,
            })
        })
        .collect()
}

/// Removes the copies made for a clone that could not be completed.
async fn remove_clone_disks(client: &crate::kube::KubeClient, namespace: &str, names: &[String]) {
    for name in names {
        if let Err(e) = client.delete_clone_disk(namespace, name).await {
            log::warn!("clone failed and its disk {namespace}/{name} could not be removed: {e}");
        }
    }
}

pub async fn fabric_clone_vm(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(source): Path<String>,
    AxumJson(body): AxumJson<CloneBody>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);

    let failed =
        |status: u16, code: &str, message: &str| err_json(status, code, message).into_response();
    let mode = body
        .clone_mode
        .as_deref()
        .unwrap_or("cdi")
        .to_ascii_lowercase();
    if mode != "cdi" && mode != "empty" {
        return failed(
            400,
            "INVALID_PARAMETER",
            "clone_mode must be 'cdi' or 'empty'",
        );
    }
    let src = match client.get_vm_object(&namespace, &source).await {
        Ok(vm) => vm,
        Err(e) => {
            let (st, j) = lookup_error(&e);
            return (st, j).into_response();
        }
    };
    // Checked first, so a taken name never gets disks copied for it.
    if client.get_vm(&namespace, &body.target_name).await.is_ok() {
        return failed(409, "ALREADY_EXISTS", "A VM with that name already exists");
    }

    let disks = disks_to_copy(&src, &body.target_name);
    let claims = disks
        .iter()
        .map(|d| (d.volume.clone(), d.clone_claim.clone()))
        .collect();
    // Also checked first: a VM that cannot be cloned is refused before any copying.
    let manifest = match clone_manifest(&src, &body.target_name, &claims) {
        Ok(manifest) => manifest,
        Err(e) => return failed(409, "CLONE_UNSUPPORTED", &e),
    };
    // An existing claim with a clone's name is someone's data: never write over it.
    for disk in &disks {
        if client.get_pvc(&namespace, &disk.clone_claim).await.is_ok() {
            return failed(
                409,
                "ALREADY_EXISTS",
                &format!("A disk named '{}' already exists", disk.clone_claim),
            );
        }
    }

    let mut created: Vec<String> = Vec::new();
    let mut pending_dvs: Vec<String> = Vec::new();
    let mut pvc_notes = Vec::new();
    for disk in &disks {
        // CDI refuses a target smaller than its source, so size it from the claim.
        let claim = match client.get_pvc(&namespace, &disk.source_claim).await {
            Ok(pvc) => source_claim(Some(pvc)),
            Err(e) => {
                remove_clone_disks(&client, &namespace, &created).await;
                let (st, j) = lookup_error(&e);
                return (st, j).into_response();
            }
        };
        let result = if mode == "cdi" {
            let spec = crate::kube::cdi::CdiPvcCloneSpec {
                source_namespace: namespace.clone(),
                source_pvc: disk.source_claim.clone(),
                target_namespace: namespace.clone(),
                target_name: disk.clone_claim.clone(),
                size: claim.size.clone(),
                storage_class: claim.storage_class.clone(),
                volume_mode: claim.volume_mode.clone(),
            };
            match crate::kube::cdi::data_volume_clone_manifest(&spec) {
                Ok(dv) => client.apply_data_volume(&namespace, &dv).await.map(|_| {
                    pending_dvs.push(disk.clone_claim.clone());
                    format!(
                        "CDI DataVolume {} cloning PVC {}",
                        disk.clone_claim, disk.source_claim
                    )
                }),
                Err(e) => Err(e),
            }
        } else {
            client
                .create_pvc(
                    &namespace,
                    &disk.clone_claim,
                    &claim.size,
                    claim.storage_class.as_deref(),
                )
                .await
                .map(|_| format!("allocated empty PVC {} ({})", disk.clone_claim, claim.size))
        };
        match result {
            Ok(note) => {
                created.push(disk.clone_claim.clone());
                pvc_notes.push(note);
            }
            Err(e) => {
                remove_clone_disks(&client, &namespace, &created).await;
                return failed(
                    500,
                    "CLONE_FAILED",
                    &format!(
                        "Could not copy disk '{}': {}",
                        disk.source_claim,
                        sanitize_error(&e)
                    ),
                );
            }
        }
    }

    let create_result = client.create_vm_object(&namespace, manifest).await;
    record_audit(
        &state,
        &headers,
        crate::audit_trail::AuditAction::Clone,
        "vm",
        &body.target_name,
        create_result.is_ok(),
        create_result.as_ref().err().map(|e| sanitize_error(e)),
    )
    .await;
    super::webhook_handlers::dispatch_webhook_event(
        WebhookEvent::VMCreated,
        &body.target_name,
        create_result.is_ok(),
    )
    .await;
    match create_result {
        Ok(_) => {
            // The router cancels a request after 30 s, and a copy can take much longer:
            // wait briefly, then finish in the background.
            let deadline = std::time::Instant::now()
                + std::time::Duration::from_secs(bounded_wait(dv_wait_secs()).min(20));
            let mut ready = Vec::new();
            for dv in &pending_dvs {
                let left = deadline
                    .saturating_duration_since(std::time::Instant::now())
                    .as_secs();
                match client.wait_for_data_volume(&namespace, dv, left).await {
                    Ok(crate::kube::cdi::DataVolumeWait::Ready) => ready.push(dv.clone()),
                    Ok(other) => pvc_notes.push(format!("DataVolume {dv} wait={other:?}")),
                    Err(e) => pvc_notes.push(format!(
                        "DataVolume {dv} wait error: {}",
                        sanitize_error(&e)
                    )),
                }
            }
            let copied = ready.len() == pending_dvs.len();
            let skip_wait = std::env::var("ZORVIA_SKIP_DV_WAIT").ok().as_deref() == Some("1");
            if skip_wait || copied {
                let _ = client.start_vm(&namespace, &body.target_name).await;
            } else {
                pvc_notes.push("start deferred until the DataVolume copy succeeds".into());
                start_when_copied(
                    client.clone(),
                    namespace.clone(),
                    body.target_name.clone(),
                    pending_dvs.clone(),
                );
            }
            Json(json!({
                "name": body.target_name,
                "source": source,
                "pvc_notes": pvc_notes,
                "data_volumes_ready": ready,
                "data_copied": mode == "cdi" && copied,
                "clone_mode": mode,
                "message": "VM cloned. It starts once its disk copies succeed unless ZORVIA_SKIP_DV_WAIT=1 starts it at once."
            }))
            .into_response()
        }
        Err(e) => {
            remove_clone_disks(&client, &namespace, &created).await;
            let (st, j) = err_json(500, "CLONE_FAILED", &sanitize_error(&e));
            (st, j).into_response()
        }
    }
}

/// Whether the apiserver refused a create because the name is taken, however much
/// context has been added to the error since.
fn is_already_exists(e: &anyhow::Error) -> bool {
    matches!(
        e.downcast_ref::<::kube::Error>(),
        Some(::kube::Error::Api(ae)) if ae.reason == "AlreadyExists"
    )
}

pub async fn fabric_create_snapshot(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(vm): Path<String>,
    AxumJson(body): AxumJson<CreateSnapshotBody>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let kube = s.kube_client.client();
    let kube_client = s.kube_client.clone();
    drop(s);

    // Run the guest's own pre-snapshot hooks (database flush scripts) when the Zyvor agent
    // is connected, and record how consistent the snapshot can honestly be called.
    let guest_quiesce = crate::guest_rpc::pre_snapshot_hooks(&kube_client, &namespace, &vm).await;

    let snap_name = if body.name.starts_with(&vm) {
        body.name.clone()
    } else {
        format!("{}-{}", vm, body.name)
    };
    let mut cfg = SnapshotConfig::new(&vm, &snap_name);
    if let Some(d) = body.description {
        cfg = cfg.with_description(d);
    }
    let manager = SnapshotManager::from_client(kube, namespace);
    let result = manager.create_snapshot(&cfg).await;
    record_audit(
        &state,
        &headers,
        crate::audit_trail::AuditAction::Snapshot,
        "vm",
        &vm,
        result.is_ok(),
        result.as_ref().err().map(client_error_message),
    )
    .await;
    super::webhook_handlers::dispatch_webhook_event(
        WebhookEvent::SnapshotCreated,
        &vm,
        result.is_ok(),
    )
    .await;
    match result {
        Ok(info) => (
            StatusCode::CREATED,
            Json(json!({
                "id": info.name,
                "vm_name": info.vm_name,
                "name": info.name,
                "description": info.description,
                "snapshot_type": body.snapshot_type.unwrap_or_else(|| "Disk".into()),
                "parent_id": null,
                "size_bytes": 0,
                "created": info.created_at.map(|t| t.to_rfc3339()).unwrap_or_default(),
                "guest_quiesce": guest_quiesce,
            })),
        )
            .into_response(),
        Err(e) => {
            let chain = format!("{e:#}");
            log::warn!("snapshot create for vm '{vm}' failed: {chain}");
            let (st, j) = match admission_denial_reason(&chain) {
                Some(reason) => err_json(
                    422,
                    "SNAPSHOT_REJECTED",
                    &format!("Cluster rejected the snapshot: {reason}"),
                ),
                None if is_already_exists(&e) => err_json(
                    409,
                    "SNAPSHOT_EXISTS",
                    &format!("A snapshot named '{snap_name}' already exists"),
                ),
                None => vm_action_error("SNAPSHOT_FAILED", &e),
            };
            (st, j).into_response()
        }
    }
}

pub async fn fabric_delete_snapshot(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path((vm, id)): Path<(String, String)>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let kube = s.kube_client.client();
    drop(s);
    let manager = SnapshotManager::from_client(kube, namespace);
    let result = manager.delete_snapshot(&id).await;
    record_audit(
        &state,
        &headers,
        crate::audit_trail::AuditAction::Delete,
        "snapshot",
        &format!("{vm}/{id}"),
        result.is_ok(),
        result.as_ref().err().map(|e| sanitize_error(e)),
    )
    .await;
    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => {
            let raw = format!("{e:#}");
            log::warn!("delete of snapshot '{id}' for vm '{vm}' failed: {raw}");
            let (code, kind, msg) =
                crate::kube::lifecycle::classify_restore_error("delete this snapshot", &raw);
            let (st, j) = err_json(code, kind, &msg);
            (st, j).into_response()
        }
    }
}

pub async fn fabric_revert_snapshot(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path((vm, id)): Path<(String, String)>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.kube_client.client();
    drop(s);
    // classify_restore_error needs raw error text (before any sanitizing) --
    // it's the thing doing the sanitizing here, same convention as
    // classify_lifecycle_error/classify_migration_error/classify_hotplug_error.
    let result = crate::snapshots::RestoreManager::from_client(client, &namespace)
        .restore_in_place(&vm, &id)
        .await
        .map_err(|e| format!("{e:#}"));
    record_audit(
        &state,
        &headers,
        crate::audit_trail::AuditAction::Restore,
        "vm",
        &vm,
        result.is_ok(),
        result.clone().err(),
    )
    .await;
    super::webhook_handlers::dispatch_webhook_event(
        WebhookEvent::SnapshotRestored,
        &vm,
        result.is_ok(),
    )
    .await;
    match result {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(raw) => {
            log::warn!("revert of vm '{vm}' to snapshot '{id}' failed: {raw}");
            let (code, kind, msg) =
                crate::kube::lifecycle::classify_restore_error("revert to this snapshot", &raw);
            let (st, j) = err_json(code, kind, &msg);
            (st, j).into_response()
        }
    }
}

/// One VM's usage. A figure is `None` when nothing measured it.
pub(crate) struct VmUsage {
    pub cpu_percent: Option<f64>,
    pub memory_bytes: Option<u64>,
    pub disk_bytes: Option<u64>,
    pub source: &'static str,
    pub guest: crate::kube::guest_metrics::GuestMetrics,
}

impl VmUsage {
    /// Memory used as a percentage of what the guest reports, else of `vm_bytes`.
    pub fn memory_percent(&self, vm_bytes: Option<f64>) -> Option<f64> {
        let total = match self.guest.memory_available {
            0 => vm_bytes?,
            n => n as f64,
        };
        (total > 0.0)
            .then(|| {
                (self.memory_bytes? as f64 / total * 100.0)
                    .clamp(0.0, 100.0)
                    .into()
            })
            .flatten()
    }
}

/// CPU comes from the Kubernetes metrics API, then Prometheus if configured (the
/// autoscaler's sources). Memory comes from Prometheus only: the metrics API reports the
/// launcher pod, whose memory includes QEMU and the guest's page cache. `None` when
/// there is no fresh sample.
async fn cluster_load(
    client: &crate::kube::KubeClient,
    namespace: &str,
    name: &str,
    load_metric: crate::autoscaler::reconcile::LoadMetric,
) -> Option<(f64, &'static str)> {
    use crate::autoscaler::reconcile::{LoadMetric, LoadSource, LoopTarget, TargetKind};
    let target: LoopTarget = LoopTarget {
        id: "usage".into(),
        kind: TargetKind::VmCpu,
        namespace: namespace.into(),
        name: name.into(),
        metric_vms: Vec::new(),
        load_metric,
        min: 1,
        max: 1,
        step: 1,
        scale_up_threshold: 80.0,
        scale_down_threshold: 30.0,
        required_samples: 1,
        cooldown_secs: 0,
    };
    let telemetry = crate::autoscaler::telemetry::TelemetryLoadSource::from_env(client);
    let sample = match load_metric {
        LoadMetric::Cpu => telemetry.load(&target).await.ok()?,
        LoadMetric::Memory => telemetry.load_from_guest(&target).await?,
    };
    Some((sample.percent, sample.source))
}

/// Per-VM usage: guest-agent figures first, then cluster telemetry for what the
/// agent did not report. Shared by `fabric_vm_metrics`, the alert loop and the
/// Analytics/ResourceOptimizer handlers so all read usage the same way.
pub(crate) async fn quick_vm_usage(
    client: &crate::kube::KubeClient,
    namespace: &str,
    name: &str,
) -> VmUsage {
    use crate::autoscaler::reconcile::LoadMetric;
    use crate::autoscaler::telemetry::{KubeSizing, VmSizing};
    let osinfo = client
        .get_vmi_subresource_json(namespace, name, "guestosinfo")
        .await
        .ok();
    let fslist = client
        .get_vmi_subresource_json(namespace, name, "filesystemlist")
        .await
        .ok();
    let gm =
        crate::kube::guest_metrics::metrics_from_guest_payloads(osinfo.as_ref(), fslist.as_ref());
    let mut source = if gm.agent {
        "guest-agent"
    } else {
        "kubevirt-status"
    };
    let mut cpu_percent = gm.cpu_usage;
    let mut memory_bytes = (gm.memory_usage > 0).then_some(gm.memory_usage);
    let mut disk_bytes = (gm.disk_total > 0).then_some(gm.disk_usage);

    if cpu_percent.is_none() {
        if let Some((pct, from)) = cluster_load(client, namespace, name, LoadMetric::Cpu).await {
            cpu_percent = Some(pct);
            source = from;
        }
    }
    if memory_bytes.is_none() {
        if let Some((pct, from)) = cluster_load(client, namespace, name, LoadMetric::Memory).await {
            if let Ok(size) = KubeSizing(client.clone()).size(namespace, name).await {
                memory_bytes = Some((pct / 100.0 * size.memory_bytes) as u64);
                source = from;
            }
        }
    }
    // Lab override. Its CPU field is a seconds counter, not a percentage, so unused.
    if let Some((_, pmem, pdisk)) = crate::kube::prom::samples_from_env_file(name) {
        if pmem > 0 {
            memory_bytes = Some(pmem);
            source = "prometheus";
        }
        if pdisk > 0 {
            disk_bytes = Some(pdisk);
            source = "prometheus";
        }
    }
    VmUsage {
        cpu_percent,
        memory_bytes,
        disk_bytes,
        source,
        guest: gm,
    }
}

pub async fn fabric_vm_metrics(
    State(state): State<SharedState>,
    Path(name): Path<String>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);

    let vm = client.get_vm(&namespace, &name).await.ok();
    let vmi = client.get_vmi(&namespace, &name).await.ok();
    let paused = if let Some(vmi) = &vmi {
        let phase = vmi.status.as_ref().and_then(|st| st.phase.as_deref());
        let conds: Vec<(&str, &str)> = vmi
            .status
            .as_ref()
            .and_then(|st| st.conditions.as_ref())
            .map(|cs| {
                cs.iter()
                    .map(|c| (c.type_.as_str(), c.status.as_str()))
                    .collect()
            })
            .unwrap_or_default();
        crate::kube::lifecycle::status_is_paused(
            vm.as_ref()
                .and_then(|v| v.status.as_ref())
                .and_then(|st| st.printable_status.as_deref()),
            phase,
            &conds,
        )
    } else {
        false
    };
    let phase = vmi
        .as_ref()
        .and_then(|v| v.status.as_ref())
        .and_then(|st| st.phase.clone())
        .or_else(|| {
            vm.as_ref()
                .and_then(|v| v.status.as_ref())
                .and_then(|st| st.printable_status.clone())
        })
        .unwrap_or_else(|| "Unknown".into());
    let node = vmi
        .as_ref()
        .and_then(|v| v.status.as_ref())
        .and_then(|st| st.node_name.clone());

    let VmUsage {
        cpu_percent: cpu_usage,
        memory_bytes: memory_usage,
        disk_bytes: disk_usage,
        source,
        guest: gm,
    } = quick_vm_usage(&client, &namespace, &name).await;
    let point = crate::kube::prom::MetricsPoint {
        ts: chrono::Utc::now().to_rfc3339(),
        cpu_usage,
        memory_usage,
        disk_usage,
    };
    let ring_key = format!("{namespace}/{name}");
    crate::kube::prom::MetricsRing::global().push(&ring_key, point);
    let history = crate::kube::prom::MetricsRing::global().history(&ring_key);
    Json(json!({
        "cpu_usage": cpu_usage,
        "memory_usage": memory_usage,
        "memory_available": gm.memory_available,
        "disk_usage": disk_usage,
        "disk_total": gm.disk_total,
        "network_rx": gm.network_rx,
        "network_tx": gm.network_tx,
        "hostname": gm.hostname,
        "agent": gm.agent,
        "phase": phase,
        "paused": paused,
        "node": node,
        "source": source,
        "history": history,
    }))
}

pub async fn fabric_guest_insight(
    State(state): State<SharedState>,
    Path(name): Path<String>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);
    let status = client
        .get_vmi(&namespace, &name)
        .await
        .ok()
        .and_then(|vmi| vmi.status);
    let report =
        crate::guest_insight::GuestInsightReport::from_status(name, namespace, status.as_ref());
    Json(json!(report))
}

fn dv_wait_secs() -> u64 {
    std::env::var("ZORVIA_DV_WAIT_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(90)
}

/// The router drops any `/api` request after 30 s (`TimeoutLayer`) and cancels
/// the handler mid-flight, so a longer in-request wait would answer 408 and skip
/// the steps after it (port forwards, labels). Keep the wait inside that budget;
/// callers poll `POST /vms/{name}/wait-ready` (408 = not ready yet, retry).
const MAX_IN_REQUEST_WAIT_SECS: u64 = 25;

fn guest_wait_secs() -> u64 {
    bounded_wait(
        std::env::var("ZORVIA_GUEST_WAIT_SECS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(MAX_IN_REQUEST_WAIT_SECS),
    )
}

fn bounded_wait(requested: u64) -> u64 {
    requested.min(MAX_IN_REQUEST_WAIT_SECS)
}

pub async fn fabric_wait_guest_ready(
    State(state): State<SharedState>,
    Path(name): Path<String>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);
    match client
        .wait_until_guest_ready(&namespace, &name, guest_wait_secs())
        .await
    {
        Ok(report) if report.cloud_init_ready => Json(json!(report)).into_response(),
        Ok(report) => {
            let (st, j) = err_json(408, "TIMEOUT", &report.reason);
            (st, j).into_response()
        }
        Err(e) => {
            let (st, j) = err_json(500, "WAIT_FAILED", &sanitize_error(&e));
            (st, j).into_response()
        }
    }
}

pub async fn fabric_wait_data_volume(
    State(state): State<SharedState>,
    Path(name): Path<String>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);
    match client
        .wait_for_data_volume(&namespace, &name, dv_wait_secs())
        .await
    {
        Ok(crate::kube::cdi::DataVolumeWait::Ready) => Json(json!({
            "name": name,
            "state": "succeeded"
        }))
        .into_response(),
        Ok(crate::kube::cdi::DataVolumeWait::Failed) => {
            let (st, j) = err_json(409, "IMPORT_FAILED", "DataVolume entered Failed phase");
            (st, j).into_response()
        }
        Ok(crate::kube::cdi::DataVolumeWait::Pending) => {
            let (st, j) = err_json(408, "TIMEOUT", "DataVolume did not reach Succeeded in time");
            (st, j).into_response()
        }
        Err(e) => {
            let (st, j) = err_json(500, "WAIT_FAILED", &sanitize_error(&e));
            (st, j).into_response()
        }
    }
}

pub async fn fabric_vm_logs(
    State(state): State<SharedState>,
    Path(name): Path<String>,
) -> impl IntoResponse {
    use k8s_openapi::api::core::v1::Pod;
    use kube::api::{Api, ListParams, LogParams};

    let s = state.read().await;
    let namespace = s.vm_namespace();
    let kube_client = s.kube_client.client();
    drop(s);

    let pods: Api<Pod> = Api::namespaced(kube_client, &namespace);
    let lp = ListParams::default().labels(&format!("kubevirt.io/vm={name}"));
    match pods.list(&lp).await {
        Ok(list) => {
            let mut entries = Vec::new();
            for pod in list.items.into_iter().take(3) {
                let Some(pod_name) = pod.metadata.name else {
                    continue;
                };
                let params = LogParams {
                    tail_lines: Some(80),
                    ..Default::default()
                };
                match pods.logs(&pod_name, &params).await {
                    Ok(text) => {
                        for line in text
                            .lines()
                            .rev()
                            .take(80)
                            .collect::<Vec<_>>()
                            .into_iter()
                            .rev()
                        {
                            if !line.is_empty() {
                                entries.push(json!({
                                    "pod": pod_name,
                                    "line": line,
                                }));
                            }
                        }
                    }
                    Err(e) => log::debug!("logs for {pod_name}: {e}"),
                }
            }
            let count = entries.len();
            Json(json!({ "entries": entries, "count": count })).into_response()
        }
        Err(e) => {
            log::warn!("list virt-launcher pods for {name}: {e}");
            Json(json!({ "entries": [], "count": 0 })).into_response()
        }
    }
}

pub async fn fabric_pause_vm(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);
    let result = client.pause_vm(&namespace, &name).await;
    record_audit(
        &state,
        &headers,
        crate::audit_trail::AuditAction::Pause,
        "vm",
        &name,
        result.is_ok(),
        result.as_ref().err().map(client_error_message),
    )
    .await;
    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => {
            // classify_lifecycle_error is the sanitizer here; it needs raw
            // error text (sanitize_error() first would collapse our own
            // ZorviaError::VmNotFound — "VM '...' not found", not prefixed
            // with any of sanitize_error's allowed prefixes — to a generic
            // "Internal server error" before classification ever runs).
            let raw = e.to_string();
            let (code, kind, msg) = crate::kube::lifecycle::classify_lifecycle_error("pause", &raw);
            let (st, j) = err_json(code, kind, &msg);
            (st, j).into_response()
        }
    }
}

pub async fn fabric_resume_vm(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> impl IntoResponse {
    let s = state.read().await;
    let namespace = s.vm_namespace();
    let client = s.client();
    drop(s);
    let result = client.resume_vm(&namespace, &name).await;
    record_audit(
        &state,
        &headers,
        crate::audit_trail::AuditAction::Resume,
        "vm",
        &name,
        result.is_ok(),
        result.as_ref().err().map(client_error_message),
    )
    .await;
    match result {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => {
            let raw = e.to_string();
            let (code, kind, msg) =
                crate::kube::lifecycle::classify_lifecycle_error("resume", &raw);
            let (st, j) = err_json(code, kind, &msg);
            (st, j).into_response()
        }
    }
}

#[cfg(test)]
mod wait_budget_tests {
    use super::*;

    #[test]
    fn in_request_wait_never_exceeds_the_router_timeout() {
        assert_eq!(bounded_wait(120), 25);
        assert_eq!(bounded_wait(10), 10);
        const { assert!(MAX_IN_REQUEST_WAIT_SECS < 30) };
    }
}

#[cfg(test)]
mod default_max_guest_tests {
    use super::default_max_guest_mib;

    #[test]
    fn small_guests_get_no_hotplug_headroom() {
        assert_eq!(default_max_guest_mib(256), None);
        assert_eq!(default_max_guest_mib(512), None);
        assert_eq!(default_max_guest_mib(1023), None);
    }

    #[test]
    fn one_gib_and_up_doubles() {
        assert_eq!(default_max_guest_mib(1024), Some(2048));
        assert_eq!(default_max_guest_mib(4096), Some(8192));
    }
}

#[cfg(test)]
mod admission_denial_tests {
    use super::admission_denial_reason;

    #[test]
    fn extracts_webhook_reason() {
        let chain = "Failed to create VirtualMachineSnapshot: ApiError: admission webhook \"x\" denied the request: snapshot feature gate not enabled: Invalid (Status { code: 422 })";
        assert_eq!(
            admission_denial_reason(chain).as_deref(),
            Some("snapshot feature gate not enabled")
        );
    }

    #[test]
    fn strips_trailing_colon() {
        let chain = "denied the request: snapshot feature gate not enabled: ";
        assert_eq!(
            admission_denial_reason(chain).as_deref(),
            Some("snapshot feature gate not enabled")
        );
    }

    #[test]
    fn ignores_non_webhook_errors() {
        assert_eq!(admission_denial_reason("connection refused"), None);
    }
}

#[cfg(test)]
mod clone_tests {
    use super::{clone_manifest, disks_to_copy};
    use serde_json::json;

    fn source() -> serde_json::Value {
        json!({
            "apiVersion": "kubevirt.io/v1",
            "kind": "VirtualMachine",
            "metadata": {"name": "web", "namespace": "default", "uid": "u1",
                         "labels": {"app": "web", "tier": "front"}},
            "spec": {
                "running": true,
                "dataVolumeTemplates": [{"metadata": {"name": "web-root"}}],
                "template": {
                    "metadata": {"labels": {"kubevirt.io/domain": "web"}},
                    "spec": {
                        "domain": {
                            "machine": {"type": "q35"},
                            "firmware": {"uuid": "abc", "bootloader": {"efi": {}}},
                            "devices": {"tpm": {}, "interfaces": [
                                {"name": "default", "macAddress": "02:00:00:00:00:01"},
                                {"name": "storage"}
                            ]}
                        },
                        "volumes": [
                            {"name": "root", "dataVolume": {"name": "web-root"}},
                            {"name": "data", "persistentVolumeClaim": {"claimName": "web-data"}},
                            {"name": "ci", "cloudInitNoCloud": {"userData":
                                "#cloud-config\nhostname: web\nusers:\n  - name: webadmin"}}
                        ]
                    }
                }
            }
        })
    }

    fn claims() -> std::collections::HashMap<String, String> {
        disks_to_copy(&source(), "copy")
            .into_iter()
            .map(|d| (d.volume, d.clone_claim))
            .collect()
    }

    #[test]
    fn a_clone_keeps_the_machine_but_not_its_identity_or_disks() {
        let vm = clone_manifest(&source(), "copy", &claims()).unwrap();
        assert_eq!(vm["metadata"]["name"], "copy");
        assert!(vm["metadata"].get("uid").is_none());
        assert_eq!(
            vm["metadata"]["labels"],
            json!({"app": "copy", "tier": "front"})
        );
        assert_eq!(vm["spec"]["runStrategy"], "Halted");
        assert!(vm["spec"].get("running").is_none());
        assert!(vm["spec"].get("dataVolumeTemplates").is_none());
        let domain = &vm["spec"]["template"]["spec"]["domain"];
        assert_eq!(domain["machine"]["type"], "q35");
        assert_eq!(domain["firmware"], json!({"bootloader": {"efi": {}}}));
        assert!(domain["devices"].get("tpm").is_some());
        let nics = domain["devices"]["interfaces"].as_array().unwrap();
        assert_eq!(nics.len(), 2);
        assert_ne!(nics[0]["macAddress"], "02:00:00:00:00:01");
        let volumes = &vm["spec"]["template"]["spec"]["volumes"];
        for i in 0..2 {
            let claim = volumes[i]["persistentVolumeClaim"]["claimName"]
                .as_str()
                .unwrap();
            assert!(claim.starts_with("copy"), "{claim}");
        }
        assert_eq!(
            volumes[2]["cloudInitNoCloud"]["userData"],
            "#cloud-config\nhostname: copy\nusers:\n  - name: webadmin"
        );
    }

    #[test]
    fn a_disk_without_a_copy_stops_the_clone() {
        assert!(clone_manifest(&source(), "copy", &Default::default()).is_err());
        let mut shared = source();
        shared["spec"]["template"]["spec"]["volumes"][2] =
            json!({"name": "host", "hostDisk": {"path": "/d.img"}});
        assert!(clone_manifest(&shared, "copy", &claims()).is_err());
    }
}

#[cfg(test)]
mod clone_and_snapshot_tests {
    use super::*;

    #[test]
    fn a_copy_keeps_the_sources_class_and_volume_mode() {
        let pvc = serde_json::from_value(serde_json::json!({
            "spec": {
                "storageClassName": "replicated",
                "volumeMode": "Filesystem",
                "resources": { "requests": { "storage": "7Gi" } }
            }
        }))
        .unwrap();
        let claim = source_claim(Some(pvc));
        assert_eq!(claim.size, "7Gi");
        assert_eq!(claim.storage_class.as_deref(), Some("replicated"));
        assert_eq!(claim.volume_mode.as_deref(), Some("Filesystem"));
    }

    #[test]
    fn a_taken_name_is_recognised_through_added_context() {
        let api = |reason: &str| {
            let status = serde_json::from_value(serde_json::json!({
                "status": "Failure", "message": "m", "reason": reason, "code": 409
            }))
            .unwrap();
            anyhow::Error::new(::kube::Error::Api(status)).context("Failed to create")
        };
        assert!(is_already_exists(&api("AlreadyExists")));
        assert!(!is_already_exists(&api("Conflict")));
    }
}
