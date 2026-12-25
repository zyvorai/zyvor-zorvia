// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! REST surface of the Apps page (`crate::apps`).
//!
//! Every route under `/v1/apps` is `cluster.admin` (`required_permission`), and
//! every change is audited. Audit details name objects and variables, never values.

use super::pod_handlers::{caller, summarize as summarize_pod, PodSummary};
use super::*;
use crate::apps::{self, AppError, CreateApp, EditApp, ExposeType, Volumes};
use crate::audit_trail::AuditAction;
use axum::response::Response;

type Auth = Option<axum::Extension<crate::api::auth::AuthIdentity>>;
type Target = Path<(String, String)>;

fn fail(e: &AppError) -> Response {
    let (st, j) = err_json(e.status, e.code, &e.message);
    (st, j).into_response()
}

fn reply<T: Serialize>(result: Result<T, AppError>) -> Response {
    match result {
        Ok(v) => Json(v).into_response(),
        Err(e) => fail(&e),
    }
}

/// Records the outcome of one change, then answers with it.
async fn audited<T: Serialize>(
    state: &SharedState,
    auth: &Auth,
    action: AuditAction,
    (namespace, name): (&str, &str),
    detail: String,
    result: Result<T, AppError>,
) -> Response {
    let message = match &result {
        Ok(_) => detail,
        Err(e) => format!("{detail}: refused or failed ({})", e.code),
    };
    record_audit_as(
        state,
        caller(auth),
        namespace.to_string(),
        action,
        "app",
        name,
        result.is_ok(),
        Some(message),
    )
    .await;
    reply(result)
}

async fn kube_client(state: &SharedState) -> kube::Client {
    state.read().await.kube_client.client()
}

#[derive(Debug, Deserialize)]
pub struct AppListQuery {
    pub namespace: Option<String>,
}

fn namespace_filter(q: AppListQuery) -> Option<String> {
    q.namespace.filter(|n| !n.is_empty() && n != "all")
}

pub async fn list_apps_handler(
    State(state): State<SharedState>,
    Query(q): Query<AppListQuery>,
) -> Response {
    let client = kube_client(&state).await;
    let ns = namespace_filter(q);
    reply(
        apps::list(&client, ns.as_deref())
            .await
            .map(|a| serde_json::json!({ "apps": a })),
    )
}

/// Whether the service account may create workloads where the page is looking.
pub async fn app_capabilities_handler(
    State(state): State<SharedState>,
    Query(q): Query<AppListQuery>,
) -> Response {
    let client = kube_client(&state).await;
    let ns = namespace_filter(q).filter(|n| apps::valid_namespace(n));
    let (deployments, statefulsets) = tokio::join!(
        super::pod_handlers::can_i_in(
            &client,
            ns.as_deref(),
            "apps",
            "create",
            "deployments",
            None
        ),
        super::pod_handlers::can_i_in(
            &client,
            ns.as_deref(),
            "apps",
            "create",
            "statefulsets",
            None
        ),
    );
    Json(serde_json::json!({ "manage": deployments && statefulsets })).into_response()
}

pub async fn create_app_handler(
    State(state): State<SharedState>,
    auth: Auth,
    Json(req): Json<CreateApp>,
) -> Response {
    let client = kube_client(&state).await;
    let (ns, name) = (req.namespace.clone(), req.name.clone());
    let detail = format!("create {}", req.template.as_str());
    let result = apps::create(&client, req).await;
    audited(
        &state,
        &auth,
        AuditAction::Create,
        (&ns, &name),
        detail,
        result,
    )
    .await
}

pub async fn app_pods_handler(
    State(state): State<SharedState>,
    Path((ns, name)): Target,
) -> Response {
    let client = kube_client(&state).await;
    reply(apps::pods(&client, &ns, &name).await.map(|p| {
        let pods: Vec<PodSummary> = p.into_iter().map(summarize_pod).collect();
        serde_json::json!({ "pods": pods })
    }))
}

pub async fn app_events_handler(
    State(state): State<SharedState>,
    Path((ns, name)): Target,
) -> Response {
    let client = kube_client(&state).await;
    reply(apps::events(&client, &ns, &name).await.map(|events| {
        let events: Vec<serde_json::Value> = events
            .into_iter()
            .map(|e| {
                let seen = apps::event_seen(&e);
                let kind = e.involved_object.kind.unwrap_or_default();
                let object = e.involved_object.name.unwrap_or_default();
                serde_json::json!({
                    "type": e.type_.unwrap_or_else(|| "Normal".into()),
                    "reason": e.reason.unwrap_or_default(),
                    "message": e.message.unwrap_or_default(),
                    "count": e.count.unwrap_or(1),
                    "object": format!("{kind}/{object}"),
                    "last_seen": seen,
                })
            })
            .collect();
        serde_json::json!({ "events": events })
    }))
}

#[derive(Debug, Deserialize)]
pub struct ScaleBody {
    pub replicas: i32,
}

pub async fn scale_app_handler(
    State(state): State<SharedState>,
    Path((ns, name)): Target,
    auth: Auth,
    Json(body): Json<ScaleBody>,
) -> Response {
    let client = kube_client(&state).await;
    let result = apps::scale(&client, &ns, &name, body.replicas)
        .await
        .map(|n| serde_json::json!({ "replicas": n }));
    let detail = format!("scale to {}", body.replicas);
    audited(
        &state,
        &auth,
        AuditAction::Update,
        (&ns, &name),
        detail,
        result,
    )
    .await
}

pub async fn stop_app_handler(
    State(state): State<SharedState>,
    Path((ns, name)): Target,
    auth: Auth,
) -> Response {
    let client = kube_client(&state).await;
    let result = apps::stop(&client, &ns, &name)
        .await
        .map(|n| serde_json::json!({ "replicas": n }));
    audited(
        &state,
        &auth,
        AuditAction::Stop,
        (&ns, &name),
        "stop".into(),
        result,
    )
    .await
}

pub async fn start_app_handler(
    State(state): State<SharedState>,
    Path((ns, name)): Target,
    auth: Auth,
) -> Response {
    let client = kube_client(&state).await;
    let result = apps::start(&client, &ns, &name)
        .await
        .map(|n| serde_json::json!({ "replicas": n }));
    audited(
        &state,
        &auth,
        AuditAction::Start,
        (&ns, &name),
        "start".into(),
        result,
    )
    .await
}

pub async fn restart_app_handler(
    State(state): State<SharedState>,
    Path((ns, name)): Target,
    auth: Auth,
) -> Response {
    let client = kube_client(&state).await;
    let result = apps::restart(&client, &ns, &name)
        .await
        .map(|()| serde_json::json!({ "restarted": true }));
    let detail = "rollout restart".into();
    audited(
        &state,
        &auth,
        AuditAction::Restart,
        (&ns, &name),
        detail,
        result,
    )
    .await
}

pub async fn edit_app_handler(
    State(state): State<SharedState>,
    Path((ns, name)): Target,
    auth: Auth,
    Json(change): Json<EditApp>,
) -> Response {
    let client = kube_client(&state).await;
    let names: Vec<&str> = change
        .env
        .iter()
        .flatten()
        .map(|e| e.name.as_str())
        .collect();
    let detail = format!(
        "edit image={:?} env={}",
        change.image,
        if change.env.is_some() {
            format!("[{}]", names.join(","))
        } else {
            "unchanged".into()
        }
    );
    let result = apps::edit(&client, &ns, &name, change)
        .await
        .map(|()| serde_json::json!({ "updated": true }));
    audited(
        &state,
        &auth,
        AuditAction::ConfigChange,
        (&ns, &name),
        detail,
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub struct UndoBody {
    /// The change shown to the user, so a newer one is never undone by mistake.
    pub id: String,
}

pub async fn undo_app_handler(
    State(state): State<SharedState>,
    Path((ns, name)): Target,
    auth: Auth,
    Json(body): Json<UndoBody>,
) -> Response {
    let client = kube_client(&state).await;
    let result = apps::undo::undo(&client, &ns, &name, &body.id).await;
    let detail = match &result {
        Ok(action) => format!("undo {action:?}").to_lowercase(),
        Err(_) => "undo".into(),
    };
    let result = result.map(|action| serde_json::json!({ "undone": action }));
    audited(
        &state,
        &auth,
        AuditAction::ConfigChange,
        (&ns, &name),
        detail,
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpiryBody {
    /// `null` keeps the app forever. The field must be present.
    #[serde(deserialize_with = "Option::deserialize")]
    pub hours: Option<u32>,
}

pub async fn app_expiry_handler(
    State(state): State<SharedState>,
    Path((ns, name)): Target,
    auth: Auth,
    Json(body): Json<ExpiryBody>,
) -> Response {
    let client = kube_client(&state).await;
    let result = apps::expiry::set_expiry(&client, &ns, &name, body.hours)
        .await
        .map(|at| serde_json::json!({ "expires_at": at }));
    let detail = match body.hours {
        Some(h) => format!("extend expiry by {h}h"),
        None => "keep forever".into(),
    };
    audited(
        &state,
        &auth,
        AuditAction::ConfigChange,
        (&ns, &name),
        detail,
        result,
    )
    .await
}

const REAP_EVERY: std::time::Duration = std::time::Duration::from_secs(60);

/// Removes apps whose time is up (`crate::apps::expiry`), on the leader only.
pub fn spawn_app_expiry_loop(state: SharedState) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(REAP_EVERY).await;
            if crate::api::leader::skip_if_follower("app-expiry") {
                continue;
            }
            let client = kube_client(&state).await;
            match apps::expiry::reap(&client, chrono::Utc::now()).await {
                Ok(reaped) => {
                    for r in reaped {
                        let message = match &r.outcome {
                            Ok(d) => format!(
                                "expired: deleted [{}], kept [{}]",
                                d.deleted.join(", "),
                                d.kept.join(", ")
                            ),
                            Err(e) => format!("expired: removal failed ({})", e.code),
                        };
                        record_audit_as(
                            &state,
                            "system".into(),
                            r.namespace,
                            AuditAction::Delete,
                            "app",
                            &r.name,
                            r.outcome.is_ok(),
                            Some(message),
                        )
                        .await;
                    }
                }
                // The Apps permissions are opt-in; without them there is nothing to do.
                Err(e) if e.status == 403 => log::debug!("apps: expiry check not permitted"),
                Err(e) => log::warn!("apps: expiry check failed, nothing removed: {e}"),
            }
        }
    });
}

#[derive(Debug, Deserialize)]
pub struct ExposeBody {
    #[serde(rename = "type")]
    pub kind: ExposeType,
}

pub async fn expose_app_handler(
    State(state): State<SharedState>,
    Path((ns, name)): Target,
    auth: Auth,
    Json(body): Json<ExposeBody>,
) -> Response {
    let client = kube_client(&state).await;
    let result = apps::expose(&client, &ns, &name, body.kind)
        .await
        .map(|p| serde_json::json!({ "node_port": p }));
    let detail = format!("expose as {:?}", body.kind);
    audited(
        &state,
        &auth,
        AuditAction::ConfigChange,
        (&ns, &name),
        detail,
        result,
    )
    .await
}

#[derive(Debug, Deserialize)]
pub struct DeleteAppQuery {
    /// Required: there is no safe default for someone's data.
    pub volumes: Volumes,
}

pub async fn delete_app_handler(
    State(state): State<SharedState>,
    Path((ns, name)): Target,
    Query(q): Query<DeleteAppQuery>,
    auth: Auth,
) -> Response {
    let client = kube_client(&state).await;
    let result = apps::delete(&client, &ns, &name, q.volumes).await;
    let detail = format!("delete, volumes={:?}", q.volumes);
    audited(
        &state,
        &auth,
        AuditAction::Delete,
        (&ns, &name),
        detail,
        result,
    )
    .await
}
