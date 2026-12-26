// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! REST surface of the Zyvor add-ons (`crate::addons`).
//!
//! Every route under `/v1/addons` is `cluster.admin` (`required_permission`),
//! and every install and uninstall is audited, refused ones included.

use super::pod_handlers::caller;
use super::*;
use crate::addons;
use crate::apps::AppError;
use crate::audit_trail::AuditAction;
use axum::response::Response;

type Auth = Option<axum::Extension<crate::api::auth::AuthIdentity>>;

/// One change at a time, so an install and an uninstall never interleave.
static BUSY: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn fail(e: &AppError) -> Response {
    let (st, j) = err_json(e.status, e.code, &e.message);
    (st, j).into_response()
}

#[derive(Serialize)]
struct Entry {
    #[serde(flatten)]
    info: addons::Info,
    #[serde(flatten)]
    status: addons::Status,
}

pub async fn list_addons_handler(State(state): State<SharedState>) -> Response {
    let enabled = addons::enabled();
    let client = state.read().await.kube_client.client();
    let mut out = Vec::new();
    for addon in &addons::CATALOG {
        let info = match addons::info(addon) {
            Ok(info) => info,
            Err(e) => return fail(&e),
        };
        // Off means the cluster is not even read.
        let status = if enabled {
            addons::status(&client, addon)
                .await
                .unwrap_or_else(|e| addons::Status::unknown(Some(e.message)))
        } else {
            addons::Status::unknown(None)
        };
        out.push(Entry { info, status });
    }
    Json(serde_json::json!({ "enabled": enabled, "addons": out })).into_response()
}

enum Change {
    Install,
    Uninstall,
}

async fn change(state: SharedState, auth: Auth, id: String, change: Change) -> Response {
    let addon = match addons::find(&id) {
        Ok(a) => a,
        Err(e) => return fail(&e),
    };
    let client = state.read().await.kube_client.client();
    let result: Result<serde_json::Value, AppError> = if !addons::enabled() {
        Err(addons::disabled_error())
    } else if let Ok(_guard) = BUSY.try_lock() {
        match change {
            Change::Install => addons::install(&client, addon)
                .await
                .map(|r| serde_json::json!(r)),
            Change::Uninstall => addons::uninstall(&client, addon)
                .await
                .map(|r| serde_json::json!(r)),
        }
    } else {
        Err(AppError {
            status: 409,
            code: "BUSY",
            message: "Another add-on change is running. Try again in a moment.".into(),
        })
    };

    let (action, verb) = match change {
        Change::Install => (AuditAction::Create, "install"),
        Change::Uninstall => (AuditAction::Delete, "uninstall"),
    };
    let message = match &result {
        Ok(v) => format!("{verb} add-on {} {}: {v}", addon.id, addon.version),
        Err(e) => format!(
            "{verb} add-on {} {}: refused or failed ({})",
            addon.id, addon.version, e.code
        ),
    };
    record_audit_as(
        &state,
        caller(&auth),
        addon.namespace.to_string(),
        action,
        "addon",
        addon.id,
        result.is_ok(),
        Some(message),
    )
    .await;
    match result {
        Ok(v) => Json(v).into_response(),
        Err(e) => fail(&e),
    }
}

pub async fn install_addon_handler(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Auth,
) -> Response {
    change(state, auth, id, Change::Install).await
}

pub async fn uninstall_addon_handler(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    auth: Auth,
) -> Response {
    change(state, auth, id, Change::Uninstall).await
}
