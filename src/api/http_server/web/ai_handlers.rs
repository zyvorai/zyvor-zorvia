// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! AI-assisted diagnosis and explanations. VM diagnosis gathers real evidence
//! (VM/VMI status, guest insight, Kubernetes events, recent launcher logs);
//! alerts and background tasks gather their own record plus the VM's status and
//! events; sizing advice sends what the server calculated. Everything is
//! redacted first. Read-only: the model has no tools and the response carries
//! the exact redacted evidence that was sent.
//!
//! Gated like `/vms/{name}/logs` (`vm.power`) because launcher logs are part
//! of the evidence -- a Viewer must not read them through the model.

use super::*;
use serde_json::json;

const LOG_TAIL_LINES: i64 = 80;
const MAX_EVENTS: usize = 40;

pub async fn ai_diagnose_vm_handler(
    State(state): State<SharedState>,
    Path(name): Path<String>,
) -> axum::response::Response {
    use crate::ai::{self, AiError};

    let cfg = match ai::AiConfig::from_env() {
        Ok(c) => c,
        Err(e) => {
            let (st, j) = err_json(503, "AI_NOT_CONFIGURED", &e.to_string());
            return (st, j).into_response();
        }
    };

    let (namespace, client, kube_client) = {
        let s = state.read().await;
        (s.vm_namespace(), s.client(), s.kube_client.client())
    };

    let vm = match client.get_vm(&namespace, &name).await {
        Ok(vm) => vm,
        Err(e) => {
            let (st, j) = lookup_error(&e);
            return (st, j).into_response();
        }
    };
    let vmi_status = client
        .get_vmi(&namespace, &name)
        .await
        .ok()
        .and_then(|vmi| vmi.status);
    let insight = crate::guest_insight::GuestInsightReport::from_status(
        name.clone(),
        namespace.clone(),
        vmi_status.as_ref(),
    );

    let events = vm_events(kube_client.clone(), &namespace, &name).await;
    let logs = launcher_logs(kube_client, &namespace, &name).await;

    let evidence = ai::prepare_evidence(json!({
        "vm_status": vm.status,
        "vmi_status": vmi_status,
        "guest_insight": insight,
        "events": events,
        "launcher_logs": logs,
    }));

    let prompt = ai::troubleshoot_prompt(&name, &evidence);
    match ai::complete(&cfg, ai::TROUBLESHOOT_SYSTEM, &prompt).await {
        Ok(diagnosis) => Json(json!({
            "vm": name,
            "model": cfg.model,
            "diagnosis": diagnosis,
            "evidence_sent": evidence,
        }))
        .into_response(),
        Err(AiError::NotConfigured(m)) => {
            let (st, j) = err_json(503, "AI_NOT_CONFIGURED", &m);
            (st, j).into_response()
        }
        Err(AiError::Upstream(m)) => {
            log::warn!("ai diagnose {name}: {m}");
            let (st, j) = err_json(502, "AI_UPSTREAM_ERROR", "the AI provider request failed");
            (st, j).into_response()
        }
    }
}

async fn vm_events(client: kube::Client, namespace: &str, name: &str) -> Vec<serde_json::Value> {
    use k8s_openapi::api::core::v1::Event;
    use kube::api::{Api, ListParams};

    let api: Api<Event> = Api::namespaced(client, namespace);
    let lp = ListParams::default().fields(&format!("involvedObject.name={name}"));
    let mut items = match api.list(&lp).await {
        Ok(l) => l.items,
        Err(e) => {
            log::debug!("events for {name}: {e}");
            return vec![];
        }
    };
    items.sort_by_key(|e| e.last_timestamp.clone().map(|t| t.0));
    items
        .into_iter()
        .rev()
        .take(MAX_EVENTS)
        .map(|e| {
            json!({
                "type": e.type_,
                "reason": e.reason,
                "message": e.message,
                "count": e.count,
                "object": e.involved_object.kind,
            })
        })
        .collect()
}

async fn launcher_logs(
    client: kube::Client,
    namespace: &str,
    name: &str,
) -> Vec<serde_json::Value> {
    use k8s_openapi::api::core::v1::Pod;
    use kube::api::{Api, ListParams, LogParams};

    let pods: Api<Pod> = Api::namespaced(client, namespace);
    let lp = ListParams::default().labels(&format!("kubevirt.io/vm={name}"));
    let Ok(list) = pods.list(&lp).await else {
        return vec![];
    };
    let mut out = Vec::new();
    for pod in list.items.into_iter().take(2) {
        let Some(pod_name) = pod.metadata.name else {
            continue;
        };
        let params = LogParams {
            tail_lines: Some(LOG_TAIL_LINES),
            ..Default::default()
        };
        if let Ok(text) = pods.logs(&pod_name, &params).await {
            out.push(json!({ "pod": pod_name, "tail": text }));
        }
    }
    out
}

/// Send redacted evidence to the configured model and answer with its text.
async fn explain(
    cfg: &crate::ai::AiConfig,
    subject: &str,
    system: &str,
    question: &str,
    evidence: serde_json::Value,
) -> axum::response::Response {
    let evidence = crate::ai::prepare_evidence(evidence);
    let prompt = format!("{question}\n\nEvidence:\n{evidence}");
    match crate::ai::complete(cfg, system, &prompt).await {
        Ok(explanation) => Json(json!({
            "subject": subject,
            "model": cfg.model,
            "explanation": explanation,
            "evidence_sent": evidence,
        }))
        .into_response(),
        Err(e) => {
            log::warn!("ai explain {subject}: {e}");
            let (st, j) = err_json(502, "AI_UPSTREAM_ERROR", "the AI provider request failed");
            (st, j).into_response()
        }
    }
}

// The error is the response to send back, built once per request.
#[allow(clippy::result_large_err)]
fn configured() -> Result<crate::ai::AiConfig, axum::response::Response> {
    crate::ai::AiConfig::from_env().map_err(|e| {
        let (st, j) = err_json(503, "AI_NOT_CONFIGURED", &e.to_string());
        (st, j).into_response()
    })
}

/// Status and events of a VM an alert or task is about; empty if it cannot be read.
async fn related_vm(state: &SharedState, namespace: &str, name: &str) -> serde_json::Value {
    if !crate::mcp::valid_segment(name) {
        return serde_json::Value::Null;
    }
    let (client, kube_client) = {
        let s = state.read().await;
        (s.client(), s.kube_client.client())
    };
    let Ok(vm) = client.get_vm(namespace, name).await else {
        return serde_json::Value::Null;
    };
    let vmi_status = client
        .get_vmi(namespace, name)
        .await
        .ok()
        .and_then(|vmi| vmi.status);
    json!({
        "vm_status": vm.status,
        "vmi_status": vmi_status,
        "events": vm_events(kube_client, namespace, name).await,
    })
}

pub async fn ai_explain_alert_handler(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> axum::response::Response {
    let cfg = match configured() {
        Ok(c) => c,
        Err(r) => return r,
    };
    let manager = crate::observability::alerts::AlertManager::load();
    let Some(alert) = manager.get_active_alerts().into_iter().find(|a| a.id == id) else {
        let (st, j) = err_json(404, "NOT_FOUND", "No such alert");
        return (st, j).into_response();
    };
    let namespace = state.read().await.namespace.clone();
    let vm = match alert.labels.get("vm_name") {
        Some(name) => related_vm(&state, &namespace, name).await,
        None => serde_json::Value::Null,
    };
    let rule = manager
        .get_rules()
        .iter()
        .find(|r| r.id == alert.rule_id)
        .map(|r| json!(r));
    explain(
        &cfg,
        &id,
        crate::ai::EXPLAIN_SYSTEM,
        "Explain this alert and suggest a fix.",
        json!({ "alert": alert, "rule": rule, "vm": vm }),
    )
    .await
}

pub async fn ai_explain_operation_handler(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> axum::response::Response {
    let cfg = match configured() {
        Ok(c) => c,
        Err(r) => return r,
    };
    let op = match crate::operations::OperationsDb::global().get(&id) {
        Ok(Some(op)) => op,
        Ok(None) => {
            let (st, j) = err_json(404, "NOT_FOUND", "operation not found");
            return (st, j).into_response();
        }
        Err(e) => {
            let (st, j) = err_json(
                500,
                "OPERATIONS_UNAVAILABLE",
                &sanitize_error(&e.to_string()),
            );
            return (st, j).into_response();
        }
    };
    let vm = related_vm(&state, &op.namespace, &op.resource).await;
    explain(
        &cfg,
        &id,
        crate::ai::EXPLAIN_SYSTEM,
        "Explain what this background task did, why it failed if it did, and suggest a fix.",
        json!({ "task": op, "vm": vm }),
    )
    .await
}

pub async fn ai_explain_advice_handler(
    State(state): State<SharedState>,
) -> axum::response::Response {
    let cfg = match configured() {
        Ok(c) => c,
        Err(r) => return r,
    };
    let report = match super::resource_optimizer_handlers::advice_report(&state).await {
        Ok(r) => r,
        Err(e) => {
            let (st, j) = err_json(500, "OPTIMIZER_FAILED", &sanitize_error(&e));
            return (st, j).into_response();
        }
    };
    if report["recommendations"]
        .as_array()
        .is_none_or(Vec::is_empty)
    {
        let (st, j) = err_json(
            409,
            "NOTHING_TO_EXPLAIN",
            "There are no recommendations to explain",
        );
        return (st, j).into_response();
    }
    explain(
        &cfg,
        "advice",
        crate::ai::ADVICE_SYSTEM,
        "Explain these right-sizing recommendations.",
        report,
    )
    .await
}
