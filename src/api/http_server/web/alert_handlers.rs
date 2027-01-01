// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Real alert rules + evaluation loop, backed by
//! `crate::observability::alerts::AlertManager` -- a real, well-built
//! module (severity, state machine, silence rules) that was only ever
//! called from a CLI-only handler with hardcoded output before this, never
//! fed a live metric. `spawn_alert_evaluation_loop` actually evaluates
//! rules against real VM data every 60s.
//!
//! Only `MetricThreshold`/`ResourceUsage` (checked against each VM's real
//! `quick_vm_usage()` numbers) and `VMState` (checked against each VM's
//! real KubeVirt phase) are evaluated -- `ErrorRate` and `Custom` have no
//! real data source on this platform and are skipped with a log line, not
//! silently pretended to work. Rules are re-evaluated in full each tick
//! rather than tracking "condition true for N minutes" (`AlertRule.duration`
//! is stored but not enforced) -- a deliberate simplification, not hidden.

use super::*;
use crate::api::webhooks::WebhookEvent;
use crate::autoscaler::telemetry::{KubeSizing, VmSizing};
use crate::observability::alerts::{
    Alert, AlertCondition, AlertManager, AlertRule, AlertSeverity, ThresholdOperator,
};
use axum::extract::Json as AxumJson;
use serde_json::json;

fn severity_from_str(s: &str) -> AlertSeverity {
    match s.to_ascii_lowercase().as_str() {
        "critical" => AlertSeverity::Critical,
        "warning" => AlertSeverity::Warning,
        _ => AlertSeverity::Info,
    }
}

fn severity_str(s: &AlertSeverity) -> &'static str {
    match s {
        AlertSeverity::Critical => "critical",
        AlertSeverity::Warning => "warning",
        AlertSeverity::Info => "info",
    }
}

fn operator_from_str(s: &str) -> ThresholdOperator {
    match s {
        "lt" => ThresholdOperator::LessThan,
        "eq" => ThresholdOperator::Equal,
        "gte" => ThresholdOperator::GreaterThanOrEqual,
        "lte" => ThresholdOperator::LessThanOrEqual,
        _ => ThresholdOperator::GreaterThan,
    }
}

fn rule_json(r: &AlertRule) -> serde_json::Value {
    json!({
        "id": r.id,
        "name": r.name,
        "description": r.description,
        "severity": severity_str(&r.severity),
        "condition": r.condition,
        "enabled": r.enabled,
        "created_at": r.created_at.to_rfc3339(),
    })
}

fn alert_json(a: &Alert) -> serde_json::Value {
    json!({
        "id": a.id,
        "rule_id": a.rule_id,
        "rule_name": a.rule_name,
        "severity": severity_str(&a.severity),
        "state": format!("{:?}", a.state),
        "message": a.message,
        "labels": a.labels,
        "started_at": a.started_at.to_rfc3339(),
        "resolved_at": a.resolved_at.map(|t| t.to_rfc3339()),
    })
}

pub async fn list_alerts_handler() -> impl IntoResponse {
    let mgr = AlertManager::load();
    Json(
        mgr.get_active_alerts()
            .iter()
            .map(|a| alert_json(a))
            .collect::<Vec<_>>(),
    )
    .into_response()
}

pub async fn list_alert_rules_handler() -> impl IntoResponse {
    let mgr = AlertManager::load();
    Json(mgr.get_rules().iter().map(rule_json).collect::<Vec<_>>()).into_response()
}

#[derive(Debug, Deserialize)]
pub struct CreateAlertRuleBody {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub severity: Option<String>,
    /// "metric_threshold" | "resource_usage" | "vm_state"
    pub condition_type: String,
    /// metric_threshold: "cpu_usage" | "memory_usage_percent"; resource_usage: "cpu" | "memory"
    #[serde(default)]
    pub metric_or_resource: Option<String>,
    #[serde(default)]
    pub operator: Option<String>,
    #[serde(default)]
    pub threshold: Option<f64>,
    #[serde(default)]
    pub vm_name: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
}

pub async fn create_alert_rule_handler(
    AxumJson(body): AxumJson<CreateAlertRuleBody>,
) -> impl IntoResponse {
    if body.name.trim().is_empty() {
        let (st, j) = err_json(400, "INVALID_NAME", "Rule name is required");
        return (st, j).into_response();
    }
    let condition = match body.condition_type.as_str() {
        "metric_threshold" => {
            let (Some(metric), Some(threshold)) = (body.metric_or_resource, body.threshold) else {
                let (st, j) = err_json(
                    400,
                    "INVALID_CONDITION",
                    "metric_threshold requires metric_or_resource and threshold",
                );
                return (st, j).into_response();
            };
            AlertCondition::MetricThreshold {
                metric_name: metric,
                operator: operator_from_str(body.operator.as_deref().unwrap_or("gt")),
                threshold,
            }
        }
        "resource_usage" => {
            let (Some(resource), Some(percentage)) = (body.metric_or_resource, body.threshold)
            else {
                let (st, j) = err_json(
                    400,
                    "INVALID_CONDITION",
                    "resource_usage requires metric_or_resource and threshold",
                );
                return (st, j).into_response();
            };
            AlertCondition::ResourceUsage {
                resource,
                percentage,
            }
        }
        "vm_state" => {
            let (Some(vm_name), Some(state)) = (body.vm_name, body.state) else {
                let (st, j) = err_json(
                    400,
                    "INVALID_CONDITION",
                    "vm_state requires vm_name and state",
                );
                return (st, j).into_response();
            };
            AlertCondition::VMState { vm_name, state }
        }
        other => {
            let (st, j) = err_json(
                400,
                "INVALID_CONDITION_TYPE",
                &format!("Unknown condition_type '{other}' (use metric_threshold, resource_usage, or vm_state)"),
            );
            return (st, j).into_response();
        }
    };

    let mut rule = AlertRule::new(
        &body.name,
        severity_from_str(body.severity.as_deref().unwrap_or("warning")),
        condition,
    );
    if let Some(desc) = body.description {
        rule = rule.with_description(desc);
    }

    if let Err(e) = AlertManager::update(|m| m.add_rule(rule.clone())) {
        let (st, j) = err_json(500, "PERSIST_FAILED", &e.to_string());
        return (st, j).into_response();
    }
    (StatusCode::CREATED, Json(rule_json(&rule))).into_response()
}

/// Applies one change to the stored rules and alerts: 204 when it applied, 404
/// when there is nothing with that id.
fn change_alerts(
    what: &str,
    change: impl FnOnce(&mut AlertManager) -> bool,
) -> axum::response::Response {
    match AlertManager::update(change) {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => {
            let (st, j) = err_json(404, "NOT_FOUND", what);
            (st, j).into_response()
        }
        Err(e) => {
            let (st, j) = err_json(500, "PERSIST_FAILED", &e.to_string());
            (st, j).into_response()
        }
    }
}

pub async fn delete_alert_rule_handler(Path(id): Path<String>) -> impl IntoResponse {
    change_alerts("No such alert rule", |m| m.remove_rule(&id))
}

pub async fn resolve_alert_handler(Path(id): Path<String>) -> impl IntoResponse {
    let alert = AlertManager::load()
        .get_active_alerts()
        .iter()
        .find(|a| a.id == id)
        .map(|a| (*a).clone());
    let response = change_alerts("No such alert", |m| m.resolve_alert(&id));
    if response.status().is_success() {
        if let Some(alert) = alert {
            super::webhook_handlers::dispatch_alert_event(WebhookEvent::AlertResolved, &alert);
        }
    }
    response
}

pub async fn silence_alert_handler(Path(id): Path<String>) -> impl IntoResponse {
    change_alerts("No such alert", |m| m.silence_alert(&id))
}

/// Spawns the loop that actually evaluates alert rules against real VM
/// data every 60s.
pub fn spawn_alert_evaluation_loop(state: SharedState) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            if crate::api::leader::skip_if_follower("alert-evaluator") {
                continue;
            }
            let (namespace, client) = {
                let s = state.read().await;
                (s.namespace.clone(), s.client())
            };
            evaluate_rules(&namespace, &client).await;
        }
    });
}

/// One rule's reading for one VM.
struct Observation {
    rule_id: String,
    vm_name: String,
    breached: bool,
    value: f64,
}

/// Whether the VM has no running instance, as opposed to one that could not be read.
async fn not_running(client: &crate::kube::KubeClient, namespace: &str, vm_name: &str) -> bool {
    matches!(
        client.get_vmi(namespace, vm_name).await.err().and_then(|e| e.downcast::<kube::Error>().ok()),
        Some(kube::Error::Api(response)) if response.code == 404
    )
}

async fn evaluate_rules(namespace: &str, client: &crate::kube::KubeClient) {
    let mgr = AlertManager::load();
    let rules: Vec<AlertRule> = mgr
        .get_rules()
        .iter()
        .filter(|r| r.enabled)
        .cloned()
        .collect();
    if rules.is_empty() {
        return;
    }

    let vms = match client.list_vms(namespace).await {
        Ok(v) => v,
        Err(e) => {
            log::error!("Alert evaluation: failed to list VMs: {e}");
            return;
        }
    };

    async fn metric_value(
        client: &crate::kube::KubeClient,
        namespace: &str,
        vm_name: &str,
        metric_name: &str,
    ) -> Option<f64> {
        let usage = super::fabric_vm_handlers::quick_vm_usage(client, namespace, vm_name).await;
        // No measurement: neither fire nor resolve.
        match metric_name {
            "cpu" | "cpu_usage" => usage.cpu_percent,
            "memory" | "memory_usage_percent" => {
                let size = KubeSizing(client.clone()).size(namespace, vm_name).await;
                usage.memory_percent(size.ok().map(|s| s.memory_bytes))
            }
            _ => None,
        }
    }

    let mut seen = Vec::new();
    for rule in &rules {
        let observe = |vm_name: &str, breached: bool, value: f64| Observation {
            rule_id: rule.id.clone(),
            vm_name: vm_name.to_string(),
            breached,
            value,
        };
        let metric = match &rule.condition {
            AlertCondition::MetricThreshold { metric_name, .. } => metric_name,
            AlertCondition::ResourceUsage { resource, .. } => resource,
            AlertCondition::VMState { vm_name, state } => {
                let phase = client
                    .get_vmi(namespace, vm_name)
                    .await
                    .ok()
                    .and_then(|vmi| vmi.status)
                    .and_then(|st| st.phase);
                let matches = phase.as_deref() == Some(state.as_str());
                seen.push(observe(vm_name, matches, 0.0));
                continue;
            }
            AlertCondition::ErrorRate { .. } | AlertCondition::Custom { .. } => {
                log::debug!(
                    "Alert rule '{}' uses a condition type with no real data source on this platform -- skipping",
                    rule.name
                );
                continue;
            }
        };
        let open = mgr.open_vm_names(&rule.id);
        let mut names = Vec::new();
        for vm in &vms {
            let vm_name = vm.metadata.name.clone().unwrap_or_default();
            match metric_value(client, namespace, &vm_name, metric).await {
                Some(value) => {
                    let breached = match &rule.condition {
                        AlertCondition::MetricThreshold {
                            operator,
                            threshold,
                            ..
                        } => operator.evaluate(value, *threshold),
                        AlertCondition::ResourceUsage { percentage, .. } => value > *percentage,
                        _ => false,
                    };
                    seen.push(observe(&vm_name, breached, value));
                }
                // A stopped VM uses nothing; a running one with no reading is left as it is.
                None => {
                    if open.contains(&vm_name) && not_running(client, namespace, &vm_name).await {
                        seen.push(observe(&vm_name, false, 0.0));
                    }
                }
            }
            names.push(vm_name);
        }
        // Deleted VMs cannot breach any more either.
        for gone in open.iter().filter(|n| !names.contains(n)) {
            seen.push(observe(gone, false, 0.0));
        }
    }

    // Reading took a while: apply to the stored state as it is now, so rules and alerts
    // changed in the meantime stay changed. Notify only what was recorded.
    let changes = AlertManager::update(|stored| apply_observations(stored, &seen));
    match changes {
        Ok(changes) => {
            for (event, alert) in changes {
                super::webhook_handlers::dispatch_alert_event(event, &alert);
            }
        }
        Err(e) => log::warn!("Failed to persist alert state: {e}"),
    }
}

fn apply_observations(mgr: &mut AlertManager, seen: &[Observation]) -> Vec<(WebhookEvent, Alert)> {
    seen.iter()
        .filter_map(|o| {
            let rule = mgr
                .get_rules()
                .iter()
                .find(|r| r.id == o.rule_id && r.enabled)?
                .clone();
            apply_evaluation(mgr, &rule, &o.vm_name, o.breached, o.value)
        })
        .collect()
}

/// Fires a new alert if the condition is breached and none is already
/// firing for this rule+VM, or resolves the existing one if it's no
/// longer breached. Returns what to tell webhooks, if anything changed.
fn apply_evaluation(
    mgr: &mut AlertManager,
    rule: &AlertRule,
    vm_name: &str,
    breached: bool,
    value: f64,
) -> Option<(WebhookEvent, Alert)> {
    let existing = mgr.find_open(&rule.id, "vm_name", vm_name).cloned();
    match (breached, existing) {
        (true, None) => {
            let label = if rule.description.is_empty() {
                rule.name.clone()
            } else {
                rule.description.clone()
            };
            let mut alert = Alert::new(&rule.id, &rule.name, rule.severity.clone())
                .with_message(format!("{label} on VM '{vm_name}' (value: {value:.1})"));
            alert.add_label("vm_name", vm_name);
            alert.fire();
            mgr.fire_alert(alert.clone());
            Some((WebhookEvent::AlertTriggered, alert))
        }
        // A silenced alert stays quiet while the condition lasts, and ends with it.
        (false, Some(alert)) => {
            mgr.resolve_alert(&alert.id);
            alert
                .is_firing()
                .then_some((WebhookEvent::AlertResolved, alert))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluation_reports_each_transition_once() {
        let rule = AlertRule::new(
            "hot",
            AlertSeverity::Warning,
            AlertCondition::ResourceUsage {
                resource: "cpu".into(),
                percentage: 80.0,
            },
        );
        let mut mgr = AlertManager::new();
        let fired = apply_evaluation(&mut mgr, &rule, "web", true, 91.0);
        assert!(matches!(fired, Some((WebhookEvent::AlertTriggered, _))));
        assert!(apply_evaluation(&mut mgr, &rule, "web", true, 92.0).is_none());
        let resolved = apply_evaluation(&mut mgr, &rule, "web", false, 10.0);
        assert!(matches!(resolved, Some((WebhookEvent::AlertResolved, _))));
        assert!(apply_evaluation(&mut mgr, &rule, "web", false, 10.0).is_none());
    }

    #[test]
    fn a_silenced_alert_stays_quiet_until_the_condition_ends() {
        let rule = AlertRule::new(
            "hot",
            AlertSeverity::Warning,
            AlertCondition::ResourceUsage {
                resource: "cpu".into(),
                percentage: 80.0,
            },
        );
        let mut mgr = AlertManager::new();
        let (_, alert) = apply_evaluation(&mut mgr, &rule, "web", true, 91.0).unwrap();
        mgr.silence_alert(&alert.id);
        assert!(apply_evaluation(&mut mgr, &rule, "web", true, 95.0).is_none());
        assert!(apply_evaluation(&mut mgr, &rule, "web", false, 0.0).is_none());
        let again = apply_evaluation(&mut mgr, &rule, "web", true, 91.0);
        assert!(matches!(again, Some((WebhookEvent::AlertTriggered, _))));
    }

    #[test]
    fn readings_of_a_rule_deleted_meanwhile_are_dropped() {
        let seen = [Observation {
            rule_id: "gone".into(),
            vm_name: "web".into(),
            breached: true,
            value: 99.0,
        }];
        assert!(apply_observations(&mut AlertManager::new(), &seen).is_empty());
    }
}
