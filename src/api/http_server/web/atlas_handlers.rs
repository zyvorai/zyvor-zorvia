// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

use super::{SharedAuditTrail, SharedState};
use crate::atlas::models::{
    CloneRbdImageRequest, CreateBackupRequest, CreateBucketRequest, CreateDataBridgeSourceRequest,
    CreateMigrationPlanRequest, CreateObjectMigrationRequest, CreateRbdImageRequest,
    CreateRestoreRequest, CreateScheduleRequest, CreateVolumeRequest, DrFailoverRequest,
    RegisterDrPeerRequest, TenantPolicyRequest, TenantQuotaRequest,
};
use crate::atlas::{Client, Error as AtlasError};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;

fn error_response(error: AtlasError) -> Response {
    match error {
        AtlasError::Upstream {
            status,
            code,
            message,
        } => {
            let status = StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_GATEWAY);
            (
                status,
                Json(serde_json::json!({
                    "success": false,
                    "error": {
                        "code": code.unwrap_or_else(|| "ATLAS_UPSTREAM".into()),
                        "message": message,
                    }
                })),
            )
                .into_response()
        }
        AtlasError::MissingTenant => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "success": false,
                "error": {"code": "ATLAS_TENANT_REQUIRED", "message": error.to_string()}
            })),
        )
            .into_response(),
        AtlasError::Transport(_) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({
                "success": false,
                "error": {
                    "code": "ATLAS_UNREACHABLE",
                    "message": "Zorvia could not reach the configured Atlas control plane"
                }
            })),
        )
            .into_response(),
    }
}

async fn client(state: &SharedState) -> Result<Client, Box<Response>> {
    state.read().await.atlas.clone().ok_or_else(|| {
        Box::new(
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({
                    "success": false,
                    "error": {
                        "code": "ATLAS_DISABLED",
                        "message": "Atlas integration is disabled; configure ATLAS_URL on the Zorvia server"
                    }
                })),
            )
                .into_response(),
        )
    })
}

fn caller(auth: &Option<axum::Extension<crate::api::auth::AuthIdentity>>) -> String {
    auth.as_ref()
        .and_then(|a| a.0.username.clone())
        .unwrap_or_else(|| "api-token".into())
}

async fn audit_atlas(
    audit: &SharedAuditTrail,
    user: &str,
    action: crate::audit_trail::AuditAction,
    resource_type: &str,
    name: &str,
    success: bool,
    details: serde_json::Value,
) {
    let entry = crate::audit_trail::AuditEntry {
        id: crate::utils::generate_id("audit", name),
        timestamp: chrono::Utc::now(),
        user: user.to_string(),
        severity: crate::audit_trail::AuditSeverity::Info,
        action,
        resource_type: resource_type.into(),
        resource_name: name.to_string(),
        namespace: String::new(),
        details,
        ip_address: String::new(),
        success,
    };
    audit.write().await.record(entry);
}

#[derive(Debug, Deserialize)]
pub(super) struct ConfirmQuery {
    #[serde(default)]
    confirm: bool,
}

#[derive(Debug, Deserialize)]
pub(super) struct ExpandVolumeBody {
    new_size_bytes: i64,
}

pub(super) async fn atlas_status(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(c) => c,
        Err(_) => {
            // Not configured. Say whether an Atlas gateway is running in this cluster, so the
            // page can tell the operator what to add instead of only "not configured".
            let kube = state.read().await.kube_client.client();
            let discovered = crate::atlas::discover::discover(kube).await;
            return Json(serde_json::json!({
                "enabled": false,
                "connected": false,
                "tenant_id": null,
                "discovered": discovered,
            }))
            .into_response();
        }
    };
    match c.health().await {
        Ok(health) => Json(serde_json::json!({
            "enabled": true,
            "connected": true,
            "tenant_id": c.configured_tenant_id(),
            "health": health,
        }))
        .into_response(),
        Err(error) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({
                "enabled": true,
                "connected": false,
                "tenant_id": c.configured_tenant_id(),
                "error": error.to_string(),
            })),
        )
            .into_response(),
    }
}

pub(super) async fn atlas_list_backends(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_backends().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_backends_summary(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.backends_summary().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_list_clusters(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_clusters().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_cluster_health(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.cluster_health(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_list_pools(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_pools().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_ceph_status(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.ceph_status().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_ceph_df(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.ceph_df().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_list_storage_classes(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_storage_classes().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_list_volumes(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_volumes().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

fn disabled_response() -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(serde_json::json!({
            "success": false,
            "error": {
                "code": "ATLAS_DISABLED",
                "message": "Atlas integration is disabled; configure ATLAS_URL on the Zorvia server"
            }
        })),
    )
        .into_response()
}

pub(super) async fn atlas_create_volume(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<CreateVolumeRequest>,
) -> Response {
    let s = state.read().await;
    let Some(c) = s.atlas.clone() else {
        return disabled_response();
    };
    let audit = s.audit.clone();
    drop(s);

    let name = body.name.clone();
    let result = c.create_volume(body).await;
    audit_atlas(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Create,
        "atlas_volume",
        &name,
        result.is_ok(),
        match &result {
            Ok(v) => v.clone(),
            Err(e) => serde_json::json!({ "error": e.to_string() }),
        },
    )
    .await;
    match result {
        Ok(v) => (StatusCode::ACCEPTED, Json(v)).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_expand_volume(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<ExpandVolumeBody>,
) -> Response {
    let s = state.read().await;
    let Some(c) = s.atlas.clone() else {
        return disabled_response();
    };
    let audit = s.audit.clone();
    drop(s);

    let result = c.expand_volume(&id, body.new_size_bytes).await;
    audit_atlas(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::ScaleUp,
        "atlas_volume",
        &id,
        result.is_ok(),
        match &result {
            Ok(v) => v.clone(),
            Err(e) => {
                serde_json::json!({ "new_size_bytes": body.new_size_bytes, "error": e.to_string() })
            }
        },
    )
    .await;
    match result {
        Ok(v) => (StatusCode::ACCEPTED, Json(v)).into_response(),
        Err(e) => error_response(e),
    }
}

/// What the PVC of an Atlas volume should look like, from the volume record Atlas holds.
/// Returns the namespace and the claim. Fails with a message when the record has no
/// Kubernetes binding (no namespace or PVC name) or no usable size.
pub(crate) fn pvc_for_volume(
    vol: &serde_json::Value,
) -> Result<(String, k8s_openapi::api::core::v1::PersistentVolumeClaim), String> {
    use k8s_openapi::api::core::v1::{
        PersistentVolumeClaim, PersistentVolumeClaimSpec, VolumeResourceRequirements,
    };
    use k8s_openapi::apimachinery::pkg::api::resource::Quantity;
    use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;

    let text = |k: &str| {
        vol.get(k)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|v| !v.is_empty())
    };
    let namespace = text("kubernetes_namespace")
        .ok_or("this volume has no Kubernetes namespace recorded in Atlas")?;
    let name = text("pvc_name").ok_or("this volume has no PVC name recorded in Atlas")?;
    let size = vol
        .get("size_bytes")
        .and_then(|v| v.as_i64())
        .filter(|v| *v > 0)
        .ok_or("this volume has no usable size recorded in Atlas")?;
    let mut annotations = std::collections::BTreeMap::new();
    if let Some(id) = text("id") {
        annotations.insert(
            "zorvia.zyvor.dev/atlas-volume-id".to_string(),
            id.to_string(),
        );
    }
    let pvc = PersistentVolumeClaim {
        metadata: ObjectMeta {
            name: Some(name.to_string()),
            namespace: Some(namespace.to_string()),
            labels: Some(
                [(
                    "app.kubernetes.io/managed-by".to_string(),
                    "zorvia-repair".to_string(),
                )]
                .into(),
            ),
            annotations: Some(annotations),
            ..Default::default()
        },
        spec: Some(PersistentVolumeClaimSpec {
            access_modes: Some(vec!["ReadWriteOnce".to_string()]),
            storage_class_name: text("storage_class_name").map(str::to_string),
            resources: Some(VolumeResourceRequirements {
                requests: Some([("storage".to_string(), Quantity(size.to_string()))].into()),
                ..Default::default()
            }),
            ..Default::default()
        }),
        ..Default::default()
    };
    Ok((namespace.to_string(), pvc))
}

/// Finds one volume in Atlas's list answer (a bare array, or `{ "items": [...] }`).
fn find_volume<'a>(list: &'a serde_json::Value, id: &str) -> Option<&'a serde_json::Value> {
    let items = list
        .as_array()
        .or_else(|| list.get("items").and_then(|v| v.as_array()))?;
    items
        .iter()
        .find(|v| v.get("id").and_then(|i| i.as_str()) == Some(id))
}

/// What the cluster says about the PVC behind an Atlas volume: `Bound`, `Pending`, `Lost`,
/// `missing` (no such claim) or `Unknown` (no phase reported, or the lookup failed).
pub(crate) fn pvc_phase(
    pvc: Option<&k8s_openapi::api::core::v1::PersistentVolumeClaim>,
) -> &'static str {
    let Some(pvc) = pvc else { return "missing" };
    match pvc.status.as_ref().and_then(|s| s.phase.as_deref()) {
        Some("Bound") => "Bound",
        Some("Pending") => "Pending",
        Some("Lost") => "Lost",
        _ => "Unknown",
    }
}

/// The claims behind Atlas volumes that Atlas does not yet call available, with the phase the
/// cluster reports for each. Atlas sets `pending` when it creates a volume and does not re-check
/// the claim, so this lets the console show that the claim is in fact bound.
pub(super) async fn atlas_volume_pvc_status(State(state): State<SharedState>) -> Response {
    use k8s_openapi::api::core::v1::PersistentVolumeClaim;
    use kube::api::Api;

    let s = state.read().await;
    let Some(c) = s.atlas.clone() else {
        return disabled_response();
    };
    let kube_client = s.kube_client.clone();
    drop(s);

    let list = match c.list_volumes().await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };
    let items = list
        .as_array()
        .or_else(|| list.get("items").and_then(|v| v.as_array()))
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    for vol in items {
        let text = |k: &str| {
            vol.get(k)
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|v| !v.is_empty())
        };
        if text("state") == Some("available") {
            continue;
        }
        let (Some(id), Some(ns), Some(name)) =
            (text("id"), text("kubernetes_namespace"), text("pvc_name"))
        else {
            continue;
        };
        let api: Api<PersistentVolumeClaim> = Api::namespaced(kube_client.client(), ns);
        let phase = match api.get_opt(name).await {
            Ok(found) => pvc_phase(found.as_ref()),
            Err(_) => "Unknown",
        };
        out.push(serde_json::json!({
            "volume_id": id, "namespace": ns, "pvc_name": name, "phase": phase
        }));
    }
    Json(out).into_response()
}

/// Recreates the PVC behind an Atlas volume when it has gone missing. Safe to repeat: when the
/// claim exists nothing is changed.
pub(super) async fn atlas_repair_volume_pvc(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    use k8s_openapi::api::core::v1::PersistentVolumeClaim;
    use kube::api::{Api, PostParams};

    let s = state.read().await;
    let Some(c) = s.atlas.clone() else {
        return disabled_response();
    };
    let audit = s.audit.clone();
    let kube_client = s.kube_client.clone();
    drop(s);

    let fail = |status: StatusCode, code: &str, message: String| {
        (
            status,
            Json(serde_json::json!({
                "success": false,
                "error": { "code": code, "message": message }
            })),
        )
            .into_response()
    };

    let list = match c.list_volumes().await {
        Ok(v) => v,
        Err(e) => return error_response(e),
    };
    let Some(vol) = find_volume(&list, &id) else {
        return fail(
            StatusCode::NOT_FOUND,
            "ATLAS_VOLUME_NOT_FOUND",
            format!("Atlas has no volume {id}"),
        );
    };
    let (namespace, pvc) = match pvc_for_volume(vol) {
        Ok(v) => v,
        Err(m) => {
            return fail(
                StatusCode::UNPROCESSABLE_ENTITY,
                "ATLAS_VOLUME_NOT_BOUND",
                m,
            )
        }
    };
    let name = pvc.metadata.name.clone().unwrap_or_default();

    let api: Api<PersistentVolumeClaim> = Api::namespaced(kube_client.client(), &namespace);
    let outcome = match api.get_opt(&name).await {
        Ok(Some(_)) => Ok("exists"),
        Ok(None) => api
            .create(&PostParams::default(), &pvc)
            .await
            .map(|_| "created")
            .map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    };
    audit_atlas(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Create,
        "atlas_volume_pvc",
        &id,
        outcome.is_ok(),
        match &outcome {
            Ok(r) => serde_json::json!({ "namespace": namespace, "pvc": name, "result": r }),
            Err(e) => serde_json::json!({ "namespace": namespace, "pvc": name, "error": e }),
        },
    )
    .await;
    match outcome {
        Ok(result) => Json(serde_json::json!({
            "result": result,
            "namespace": namespace,
            "pvc": name,
        }))
        .into_response(),
        Err(e) => fail(
            StatusCode::BAD_GATEWAY,
            "PVC_REPAIR_FAILED",
            format!("could not create PVC {namespace}/{name}: {e}"),
        ),
    }
}

pub(super) async fn atlas_delete_volume(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Query(query): Query<ConfirmQuery>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let s = state.read().await;
    let Some(c) = s.atlas.clone() else {
        return disabled_response();
    };
    let audit = s.audit.clone();
    drop(s);

    let result = c.delete_volume(&id, query.confirm).await;
    audit_atlas(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "atlas_volume",
        &id,
        result.is_ok(),
        match &result {
            Ok(v) => v.clone(),
            Err(e) => serde_json::json!({ "error": e.to_string() }),
        },
    )
    .await;
    match result {
        Ok(v) => (StatusCode::ACCEPTED, Json(v)).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_list_jobs(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_jobs().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_get_job(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.get_job(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_cancel_job(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let s = state.read().await;
    let Some(c) = s.atlas.clone() else {
        return disabled_response();
    };
    let audit = s.audit.clone();
    drop(s);

    let result = c.cancel_job(&id).await;
    audit_atlas(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Reject,
        "atlas_job",
        &id,
        result.is_ok(),
        match &result {
            Ok(v) => v.clone(),
            Err(e) => serde_json::json!({ "error": e.to_string() }),
        },
    )
    .await;
    match result {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

// ── Backend lifecycle + OSD ops ──────────────────────────────────────────
// Note: unlike the volume writes, these backend-lifecycle routes are
// synchronous on Atlas's side (no job envelope) -- except the OSD ops,
// which are async jobs same as volumes.

async fn write_client(state: &SharedState) -> Result<(Client, SharedAuditTrail), Box<Response>> {
    let s = state.read().await;
    match s.atlas.clone() {
        Some(c) => {
            let audit = s.audit.clone();
            drop(s);
            Ok((c, audit))
        }
        None => Err(Box::new(disabled_response())),
    }
}

async fn finish_write<T: serde::Serialize>(
    audit: &SharedAuditTrail,
    user: &str,
    action: crate::audit_trail::AuditAction,
    resource_type: &str,
    name: &str,
    result: Result<T, AtlasError>,
) -> Response {
    let (success, details, response) = match result {
        Ok(v) => {
            let json = serde_json::to_value(&v).unwrap_or(serde_json::Value::Null);
            (true, json.clone(), Json(json).into_response())
        }
        Err(e) => {
            let details = serde_json::json!({ "error": e.to_string() });
            (false, details, error_response(e))
        }
    };
    audit_atlas(audit, user, action, resource_type, name, success, details).await;
    response
}

#[derive(Debug, serde::Deserialize)]
pub(super) struct DeleteBackendQuery {
    #[serde(default)]
    purge: bool,
}

pub(super) async fn atlas_list_osds(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_osds().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_get_maintenance(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.get_maintenance().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_list_orphans(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_orphans().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_upgrade_preflight(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.upgrade_preflight().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_create_backend(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<crate::atlas::models::CreateBackendRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let name = body.name.clone();
    let result = c.create_backend(body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Create,
        "atlas_backend",
        &name,
        result,
    )
    .await
}

pub(super) async fn atlas_delete_backend(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Query(query): Query<DeleteBackendQuery>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.delete_backend(&id, query.purge).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "atlas_backend",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_discover_backend(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.discover_backend(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_backend",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_cordon_backend(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.cordon_backend(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::ConfigChange,
        "atlas_backend",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_uncordon_backend(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.uncordon_backend(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::ConfigChange,
        "atlas_backend",
        &id,
        result,
    )
    .await
}

#[derive(Debug, serde::Deserialize)]
pub(super) struct SetMaintenanceBody {
    paused: bool,
}

pub(super) async fn atlas_set_maintenance(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<SetMaintenanceBody>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.set_maintenance(body.paused).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::ConfigChange,
        "atlas_maintenance",
        "job_engine",
        result,
    )
    .await
}

pub(super) async fn atlas_osd_out(
    State(state): State<SharedState>,
    Path(osd_id): Path<i64>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.osd_out(osd_id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_osd",
        &osd_id.to_string(),
        result,
    )
    .await
}

pub(super) async fn atlas_osd_in(
    State(state): State<SharedState>,
    Path(osd_id): Path<i64>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.osd_in(osd_id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_osd",
        &osd_id.to_string(),
        result,
    )
    .await
}

#[derive(Debug, serde::Deserialize)]
pub(super) struct OsdReweightQuery {
    weight: f64,
}

pub(super) async fn atlas_osd_reweight(
    State(state): State<SharedState>,
    Path(osd_id): Path<i64>,
    Query(query): Query<OsdReweightQuery>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.osd_reweight(osd_id, query.weight).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_osd",
        &osd_id.to_string(),
        result,
    )
    .await
}

// ── RBD images -- separate identity space (rbd:<pool>/<image>) from the
// StorageVolume abstraction the volume handlers above use. ──

fn rbd_resource_name(pool: &str, image: &str) -> String {
    format!("{pool}/{image}")
}

#[derive(Debug, Deserialize)]
pub(super) struct RbdListQuery {
    pool: Option<String>,
}

pub(super) async fn atlas_list_rbd_images(
    State(state): State<SharedState>,
    Query(query): Query<RbdListQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_rbd_images(query.pool.as_deref()).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_create_rbd_image(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<CreateRbdImageRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let name = rbd_resource_name(body.pool.as_deref().unwrap_or("-"), &body.name);
    let result = c.create_rbd_image(body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Create,
        "atlas_rbd_image",
        &name,
        result,
    )
    .await
}

pub(super) async fn atlas_delete_rbd_image(
    State(state): State<SharedState>,
    Path((pool, image)): Path<(String, String)>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.delete_rbd_image(&pool, &image).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "atlas_rbd_image",
        &rbd_resource_name(&pool, &image),
        result,
    )
    .await
}

pub(super) async fn atlas_clone_rbd_image(
    State(state): State<SharedState>,
    Path((pool, image)): Path<(String, String)>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<CloneRbdImageRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.clone_rbd_image(&pool, &image, body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Clone,
        "atlas_rbd_image",
        &rbd_resource_name(&pool, &image),
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct ResizeRbdImageBody {
    size_bytes: i64,
    #[serde(default)]
    allow_shrink: bool,
}

pub(super) async fn atlas_resize_rbd_image(
    State(state): State<SharedState>,
    Path((pool, image)): Path<(String, String)>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<ResizeRbdImageBody>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c
        .resize_rbd_image(&pool, &image, body.size_bytes, body.allow_shrink)
        .await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::ScaleUp,
        "atlas_rbd_image",
        &rbd_resource_name(&pool, &image),
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct MigrateRbdImageQuery {
    dest_pool: String,
}

pub(super) async fn atlas_migrate_rbd_image(
    State(state): State<SharedState>,
    Path((pool, image)): Path<(String, String)>,
    Query(query): Query<MigrateRbdImageQuery>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.migrate_rbd_image(&pool, &image, &query.dest_pool).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Migrate,
        "atlas_rbd_image",
        &rbd_resource_name(&pool, &image),
        result,
    )
    .await
}

pub(super) async fn atlas_flatten_rbd_image(
    State(state): State<SharedState>,
    Path((pool, image)): Path<(String, String)>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.flatten_rbd_image(&pool, &image).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_rbd_image",
        &rbd_resource_name(&pool, &image),
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct QosRbdImageQuery {
    iops: Option<i64>,
    bps: Option<i64>,
}

pub(super) async fn atlas_qos_rbd_image(
    State(state): State<SharedState>,
    Path((pool, image)): Path<(String, String)>,
    Query(query): Query<QosRbdImageQuery>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.qos_rbd_image(&pool, &image, query.iops, query.bps).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::ConfigChange,
        "atlas_rbd_image",
        &rbd_resource_name(&pool, &image),
        result,
    )
    .await
}

pub(super) async fn atlas_list_rbd_snapshots(
    State(state): State<SharedState>,
    Path((pool, image)): Path<(String, String)>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_rbd_snapshots(&pool, &image).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct RbdSnapshotBody {
    name: String,
}

pub(super) async fn atlas_create_rbd_snapshot(
    State(state): State<SharedState>,
    Path((pool, image)): Path<(String, String)>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<RbdSnapshotBody>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.create_rbd_snapshot(&pool, &image, &body.name).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Snapshot,
        "atlas_rbd_image",
        &rbd_resource_name(&pool, &image),
        result,
    )
    .await
}

pub(super) async fn atlas_rollback_rbd_image(
    State(state): State<SharedState>,
    Path((pool, image)): Path<(String, String)>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<RbdSnapshotBody>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.rollback_rbd_image(&pool, &image, &body.name).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Restore,
        "atlas_rbd_image",
        &rbd_resource_name(&pool, &image),
        result,
    )
    .await
}

pub(super) async fn atlas_delete_rbd_snapshot(
    State(state): State<SharedState>,
    Path((pool, image, snap)): Path<(String, String, String)>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.delete_rbd_snapshot(&pool, &image, &snap).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "atlas_rbd_snapshot",
        &format!("{}/{}", rbd_resource_name(&pool, &image), snap),
        result,
    )
    .await
}

pub(super) async fn atlas_refresh_rbd_usage(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.refresh_rbd_usage().await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_rbd_usage",
        "refresh",
        result,
    )
    .await
}

// ── Object-store buckets + backups/restores ──────────────────────────────

pub(super) async fn atlas_list_buckets(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_buckets().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_get_bucket(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.get_bucket(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_bucket_stats(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.bucket_stats(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct BucketObjectsQuery {
    prefix: Option<String>,
}

pub(super) async fn atlas_list_bucket_objects(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Query(query): Query<BucketObjectsQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_bucket_objects(&id, query.prefix.as_deref()).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct BucketObjectKeyQuery {
    key: String,
}

pub(super) async fn atlas_delete_bucket_object(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Query(query): Query<BucketObjectKeyQuery>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.delete_bucket_object(&id, &query.key).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "atlas_bucket_object",
        &format!("{id}/{}", query.key),
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct BucketUploadUrlBody {
    key: String,
    ttl_secs: Option<u64>,
    #[serde(default)]
    versioned: bool,
}

pub(super) async fn atlas_bucket_object_upload_url(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<BucketUploadUrlBody>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c
        .bucket_object_upload_url(&id, &body.key, body.ttl_secs, body.versioned)
        .await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Export,
        "atlas_bucket_object",
        &format!("{id}/{}", body.key),
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct BucketDownloadUrlQuery {
    key: String,
    ttl_secs: Option<u64>,
}

pub(super) async fn atlas_bucket_object_download_url(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Query(query): Query<BucketDownloadUrlQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c
        .bucket_object_download_url(&id, &query.key, query.ttl_secs)
        .await
    {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct BucketPruneBody {
    prefix: String,
    keep: i64,
}

pub(super) async fn atlas_prune_bucket_objects(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<BucketPruneBody>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.prune_bucket_objects(&id, &body.prefix, body.keep).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "atlas_bucket_object",
        &format!("{id}/{}", body.prefix),
        result,
    )
    .await
}

pub(super) async fn atlas_create_bucket(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<CreateBucketRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let name = body.name.clone();
    let result = c.create_bucket(body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Create,
        "atlas_bucket",
        &name,
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct DeleteBucketQueryParam {
    #[serde(default)]
    force: bool,
}

pub(super) async fn atlas_delete_bucket(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Query(query): Query<DeleteBucketQueryParam>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.delete_bucket(&id, query.force).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "atlas_bucket",
        &id,
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct ListBackupsQuery {
    volume_id: Option<String>,
}

pub(super) async fn atlas_list_backups(
    State(state): State<SharedState>,
    Query(query): Query<ListBackupsQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_backups(query.volume_id.as_deref()).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_get_backup(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.get_backup(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_delete_backup(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.delete_backup(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "atlas_backup",
        &id,
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct DownloadBackupQuery {
    what: Option<String>,
}

pub(super) async fn atlas_download_backup(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Query(query): Query<DownloadBackupQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.download_backup(&id, query.what.as_deref()).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_create_backup(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<CreateBackupRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let volume_id = body.volume_id.clone();
    let result = c.create_backup(body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Snapshot,
        "atlas_backup",
        &volume_id,
        result,
    )
    .await
}

pub(super) async fn atlas_create_restore(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<CreateRestoreRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let backup_id = body.backup_id.clone();
    let result = c.create_restore(body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Restore,
        "atlas_backup",
        &backup_id,
        result,
    )
    .await
}

// ── Disaster recovery (RBD mirroring) ────────────────────────────────────
// Atlas's own source labels this "scaffolding, real ops UNVERIFIED without a
// 2nd cluster" -- see docs/ATLAS_INTEGRATION.md's Disaster recovery section.
// promote/demote/failover additionally require ApiPermission::ClusterAdmin
// (checked before the general /v1/atlas/ -> StorageAdmin rule), stricter
// than every other Atlas route -- see src/api/auth/permissions.rs.

pub(super) async fn atlas_list_dr_peers(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_dr_peers().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_register_dr_peer(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<RegisterDrPeerRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let name = body.name.clone();
    let result = c.register_dr_peer(body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Create,
        "atlas_dr_peer",
        &name,
        result,
    )
    .await
}

pub(super) async fn atlas_delete_dr_peer(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.delete_dr_peer(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "atlas_dr_peer",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_list_dr_mirrors(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_dr_mirrors().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_dr_status(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.dr_status().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_dr_preflight(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.dr_preflight().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct EnableMirrorQuery {
    mode: Option<String>,
    peer: Option<String>,
}

pub(super) async fn atlas_enable_mirror(
    State(state): State<SharedState>,
    Path(volume_id): Path<String>,
    Query(query): Query<EnableMirrorQuery>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c
        .enable_mirror(&volume_id, query.mode.as_deref(), query.peer.as_deref())
        .await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::ConfigChange,
        "atlas_volume_mirror",
        &volume_id,
        result,
    )
    .await
}

pub(super) async fn atlas_disable_mirror(
    State(state): State<SharedState>,
    Path(volume_id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.disable_mirror(&volume_id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::ConfigChange,
        "atlas_volume_mirror",
        &volume_id,
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct PromoteMirrorQuery {
    #[serde(default)]
    force: bool,
}

pub(super) async fn atlas_promote_mirror(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Query(query): Query<PromoteMirrorQuery>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.promote_mirror(&id, query.force).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Migrate,
        "atlas_dr_mirror",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_demote_mirror(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.demote_mirror(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Migrate,
        "atlas_dr_mirror",
        &id,
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct SetMirrorRpoBody {
    rpo_seconds: Option<i64>,
}

pub(super) async fn atlas_set_mirror_rpo(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<SetMirrorRpoBody>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.set_mirror_rpo(&id, body.rpo_seconds).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_dr_mirror",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_dr_failover(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<DrFailoverRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let mirror_id = body.mirror_id.clone();
    let result = c.dr_failover(body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Migrate,
        "atlas_dr_mirror",
        &mirror_id,
        result,
    )
    .await
}

// ── AI-assisted insights ─────────────────────────────────────────────────
// Compute-only (recommendation queries, not state mutation) despite the POST
// verbs on advisor/what-if -- no audit entry, same as the other Atlas reads.

pub(super) async fn atlas_ai_advisor(
    State(state): State<SharedState>,
    Json(body): Json<crate::atlas::models::AiAdvisorRequest>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.ai_advisor(body).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct AiAnomaliesQuery {
    minutes: Option<i64>,
    sensitivity: Option<f64>,
}

pub(super) async fn atlas_ai_anomalies(
    State(state): State<SharedState>,
    Query(query): Query<AiAnomaliesQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.ai_anomalies(query.minutes, query.sensitivity).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct AiIncidentsQuery {
    mode: Option<String>,
}

pub(super) async fn atlas_ai_incidents(
    State(state): State<SharedState>,
    Query(query): Query<AiIncidentsQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.ai_incidents(query.mode.as_deref()).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_ai_what_if(
    State(state): State<SharedState>,
    Json(body): Json<crate::atlas::models::AiWhatIfRequest>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.ai_what_if(body).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

// ── Observability: metrics, alerts, audit, chargeback, policy drift,
// events. All read-only except the alert lifecycle actions below.

pub(super) async fn atlas_metrics_summary(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.metrics_summary().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct MetricsCephQuery {
    prefix: Option<String>,
}

pub(super) async fn atlas_metrics_ceph(
    State(state): State<SharedState>,
    Query(query): Query<MetricsCephQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.metrics_ceph(query.prefix.as_deref()).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct MetricsMinutesQuery {
    minutes: Option<i64>,
}

pub(super) async fn atlas_metrics_history(
    State(state): State<SharedState>,
    Query(query): Query<MetricsMinutesQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.metrics_history(query.minutes).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_metrics_forecast(
    State(state): State<SharedState>,
    Query(query): Query<MetricsMinutesQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.metrics_forecast(query.minutes).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct AtlasAlertQuery {
    state: Option<String>,
}

pub(super) async fn atlas_list_alerts(
    State(state): State<SharedState>,
    Query(query): Query<AtlasAlertQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_alerts(query.state.as_deref()).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_evaluate_alerts(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.evaluate_alerts().await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_alerts",
        "evaluate",
        result,
    )
    .await
}

pub(super) async fn atlas_ack_alert(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.ack_alert(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_alert",
        &id,
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct SilenceAlertQuery {
    secs: Option<i64>,
}

pub(super) async fn atlas_silence_alert(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Query(query): Query<SilenceAlertQuery>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.silence_alert(&id, query.secs).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_alert",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_resolve_alert(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.resolve_alert(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_alert",
        &id,
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct AtlasAuditQuery {
    actor: Option<String>,
    action: Option<String>,
    resource_type: Option<String>,
    resource_id: Option<String>,
    limit: Option<i64>,
}

pub(super) async fn atlas_list_audit(
    State(state): State<SharedState>,
    Query(query): Query<AtlasAuditQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c
        .list_audit(
            query.actor.as_deref(),
            query.action.as_deref(),
            query.resource_type.as_deref(),
            query.resource_id.as_deref(),
            query.limit,
        )
        .await
    {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_export_audit_csv(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.export_audit_csv().await {
        Ok(csv) => ([(axum::http::header::CONTENT_TYPE, "text/csv")], csv).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_chargeback(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.chargeback().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_policy_drift(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.policy_drift().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct AtlasEventsQuery {
    limit: Option<i64>,
}

pub(super) async fn atlas_list_events(
    State(state): State<SharedState>,
    Query(query): Query<AtlasEventsQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_events(query.limit).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

// ── Governance: tenants, quotas, policy overrides, protection schedules,
// volume labels/bindings. Deliberately excludes Atlas's own console auth
// (login, users, tokens) -- see docs/ATLAS_INTEGRATION.md.

pub(super) async fn atlas_list_tenants(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_tenants().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_list_policies(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_policies().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_list_tenant_policies(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_tenant_policies(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_put_tenant_policy(
    State(state): State<SharedState>,
    Path((id, intent)): Path<(String, String)>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<TenantPolicyRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.put_tenant_policy(&id, &intent, body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_tenant_policy",
        &format!("{id}/{intent}"),
        result,
    )
    .await
}

pub(super) async fn atlas_delete_tenant_policy(
    State(state): State<SharedState>,
    Path((id, intent)): Path<(String, String)>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.delete_tenant_policy(&id, &intent).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "atlas_tenant_policy",
        &format!("{id}/{intent}"),
        result,
    )
    .await
}

pub(super) async fn atlas_get_tenant_quota(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.get_tenant_quota(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_put_tenant_quota(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<TenantQuotaRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.put_tenant_quota(&id, body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_tenant_quota",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_create_schedule(
    State(state): State<SharedState>,
    Path(volume_id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<CreateScheduleRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.create_schedule(&volume_id, body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Create,
        "atlas_schedule",
        &volume_id,
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct ListSchedulesQuery {
    volume_id: Option<String>,
}

pub(super) async fn atlas_list_schedules(
    State(state): State<SharedState>,
    Query(query): Query<ListSchedulesQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_schedules(query.volume_id.as_deref()).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_delete_schedule(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.delete_schedule(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "atlas_schedule",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_get_volume_labels(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.get_volume_labels(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_put_volume_labels(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<serde_json::Value>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.put_volume_labels(&id, body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "atlas_volume_labels",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_list_volume_bindings(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.list_volume_bindings(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

// ── DataBridge: cloud-to-edge DB migration. Surfaced on its own top-level
// page (not the Storage page) -- a genuinely different product domain from
// VM/storage provisioning.

pub(super) async fn atlas_db_list_sources(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.db_list_sources().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_db_get_source(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.db_get_source(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_db_create_source(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<CreateDataBridgeSourceRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let name = body.name.clone();
    let result = c.db_create_source(body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Create,
        "databridge_source",
        &name,
        result,
    )
    .await
}

pub(super) async fn atlas_db_delete_source(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_delete_source(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "databridge_source",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_db_discover_source(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_discover_source(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "databridge_source",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_db_list_plans(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.db_list_plans().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_db_get_plan(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.db_get_plan(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_db_create_plan(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<CreateMigrationPlanRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let name = body.name.clone();
    let result = c.db_create_plan(body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Create,
        "databridge_plan",
        &name,
        result,
    )
    .await
}

pub(super) async fn atlas_db_delete_plan(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_delete_plan(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "databridge_plan",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_db_assess_plan(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_assess_plan(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "databridge_plan",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_db_provision_edge(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_provision_edge(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "databridge_plan",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_db_full_load(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_full_load(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "databridge_plan",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_db_cdc_start(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_cdc_start(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "databridge_plan",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_db_cdc_stop(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_cdc_stop(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "databridge_plan",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_db_cdc_restart(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_cdc_restart(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "databridge_plan",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_db_validate(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_validate(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "databridge_plan",
        &id,
        result,
    )
    .await
}

/// Guarded on Atlas's side (`ROLE_ADMIN` + validated + last validation
/// passed + CDC lag under threshold) -- Zorvia relays whatever specific
/// `409`/`403` Atlas returns rather than trying to duplicate those checks.
pub(super) async fn atlas_db_cutover(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_cutover(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Migrate,
        "databridge_plan",
        &id,
        result,
    )
    .await
}

/// Guarded on Atlas's side (`ROLE_ADMIN` + within the cutover's rollback
/// window) -- same relay-don't-duplicate approach as cutover.
pub(super) async fn atlas_db_rollback(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_rollback(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Restore,
        "databridge_plan",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_db_list_edge_clusters(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.db_list_edge_clusters().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_db_get_edge_cluster(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.db_get_edge_cluster(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_db_delete_edge_cluster(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_delete_edge_cluster(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "databridge_edge_cluster",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_db_list_cdc_streams(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.db_list_cdc_streams().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_db_get_cdc_stream(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.db_get_cdc_stream(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_db_list_object_migrations(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.db_list_object_migrations().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_db_get_object_migration(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.db_get_object_migration(&id).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_db_create_object_migration(
    State(state): State<SharedState>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
    Json(body): Json<CreateObjectMigrationRequest>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let name = body.name.clone();
    let result = c.db_create_object_migration(body).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Create,
        "databridge_object_migration",
        &name,
        result,
    )
    .await
}

/// Atlas returns `204 No Content` here -- relayed as `Ok(())`, so the audit
/// entry records `null` details rather than an echoed resource body.
pub(super) async fn atlas_db_delete_object_migration(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_delete_object_migration(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Delete,
        "databridge_object_migration",
        &id,
        result,
    )
    .await
}

pub(super) async fn atlas_db_start_object_migration(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Option<axum::Extension<crate::api::auth::AuthIdentity>>,
) -> Response {
    let (c, audit) = match write_client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let result = c.db_start_object_migration(&id).await;
    finish_write(
        &audit,
        &caller(&auth),
        crate::audit_trail::AuditAction::Update,
        "databridge_object_migration",
        &id,
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub(super) struct DbValidationsQuery {
    plan_id: Option<String>,
}

pub(super) async fn atlas_db_list_validations(
    State(state): State<SharedState>,
    Query(query): Query<DbValidationsQuery>,
) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.db_list_validations(query.plan_id.as_deref()).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

pub(super) async fn atlas_db_list_cutovers(State(state): State<SharedState>) -> Response {
    let c = match client(&state).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match c.db_list_cutovers().await {
        Ok(v) => Json(v).into_response(),
        Err(e) => error_response(e),
    }
}

#[cfg(test)]
mod repair_pvc_tests {
    use super::*;
    use serde_json::json;

    fn vol() -> serde_json::Value {
        json!({
            "id": "vol_1", "name": "data", "size_bytes": 21474836480_i64, "state": "pending",
            "kubernetes_namespace": "default", "pvc_name": "data",
            "storage_class_name": "zyvor-rbd-prod"
        })
    }

    #[test]
    fn pvc_phase_reports_the_cluster_state() {
        use k8s_openapi::api::core::v1::{PersistentVolumeClaim, PersistentVolumeClaimStatus};
        let with = |p: Option<&str>| PersistentVolumeClaim {
            status: Some(PersistentVolumeClaimStatus {
                phase: p.map(str::to_string),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert_eq!(pvc_phase(None), "missing");
        assert_eq!(pvc_phase(Some(&with(Some("Bound")))), "Bound");
        assert_eq!(pvc_phase(Some(&with(Some("Pending")))), "Pending");
        assert_eq!(pvc_phase(Some(&with(Some("Lost")))), "Lost");
        assert_eq!(pvc_phase(Some(&with(None))), "Unknown");
        assert_eq!(
            pvc_phase(Some(&PersistentVolumeClaim::default())),
            "Unknown"
        );
    }

    #[test]
    fn rebuilds_the_claim_from_the_atlas_record() {
        let (ns, pvc) = pvc_for_volume(&vol()).unwrap();
        assert_eq!(ns, "default");
        assert_eq!(pvc.metadata.name.as_deref(), Some("data"));
        let spec = pvc.spec.unwrap();
        assert_eq!(spec.storage_class_name.as_deref(), Some("zyvor-rbd-prod"));
        assert_eq!(spec.access_modes.unwrap(), vec!["ReadWriteOnce"]);
        assert_eq!(
            spec.resources.unwrap().requests.unwrap()["storage"].0,
            "21474836480"
        );
        assert_eq!(
            pvc.metadata.annotations.unwrap()["zorvia.zyvor.dev/atlas-volume-id"],
            "vol_1"
        );
    }

    #[test]
    fn a_volume_without_a_kubernetes_binding_is_refused() {
        let mut v = vol();
        v["pvc_name"] = json!(null);
        assert!(pvc_for_volume(&v).unwrap_err().contains("PVC name"));
        let mut v = vol();
        v["kubernetes_namespace"] = json!("  ");
        assert!(pvc_for_volume(&v).unwrap_err().contains("namespace"));
    }

    #[test]
    fn a_missing_or_zero_size_is_refused() {
        let mut v = vol();
        v["size_bytes"] = json!(0);
        assert!(pvc_for_volume(&v).is_err());
        v.as_object_mut().unwrap().remove("size_bytes");
        assert!(pvc_for_volume(&v).is_err());
    }

    #[test]
    fn a_missing_storage_class_leaves_the_cluster_default() {
        let mut v = vol();
        v.as_object_mut().unwrap().remove("storage_class_name");
        let (_, pvc) = pvc_for_volume(&v).unwrap();
        assert!(pvc.spec.unwrap().storage_class_name.is_none());
    }

    #[test]
    fn finds_a_volume_in_a_bare_array_or_an_items_object() {
        let list = json!([vol()]);
        assert!(find_volume(&list, "vol_1").is_some());
        assert!(find_volume(&list, "vol_2").is_none());
        let wrapped = json!({ "items": [vol()] });
        assert!(find_volume(&wrapped, "vol_1").is_some());
    }
}
