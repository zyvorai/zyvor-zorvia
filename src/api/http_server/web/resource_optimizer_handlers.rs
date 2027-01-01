// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Right-sizing and idle-VM recommendations. A sampling loop records real usage
//! (`quick_vm_usage`, shared with `fabric_vm_handlers.rs`) and `crate::ai::advice`
//! does the arithmetic over that history. A VM without enough history gets no
//! recommendation.
//!
//! There is no real cloud billing API on this platform (private/on-prem
//! KubeVirt), so `monthly_cost` is an estimate from allocated CPU/memory at
//! a configurable $/core-hour and $/GB-hour rate -- labeled as an estimate
//! everywhere it surfaces, never presented as billing data.

use super::*;
use crate::ai::advice::{self, History, Measured, Sample};
use crate::cost::optimization::{Impact, OptimizationRecommendation, Priority, RecommendationType};
use serde_json::json;

fn cpu_rate() -> f64 {
    std::env::var("ZORVIA_COST_CPU_PER_HOUR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.02)
}
fn memory_rate() -> f64 {
    std::env::var("ZORVIA_COST_MEMORY_GB_PER_HOUR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.005)
}

fn estimated_monthly_cost(cpu_cores: f64, memory_gib: f64) -> f64 {
    let hours_per_month = 24.0 * 30.0;
    (cpu_cores * cpu_rate() + memory_gib * memory_rate()) * hours_per_month
}

fn vm_cpu_cores(vm: &crate::kube::types::VirtualMachine) -> u32 {
    vm.spec
        .template
        .spec
        .domain
        .cpu
        .as_ref()
        .map(|c| c.cores.unwrap_or(1) * c.sockets.unwrap_or(1) * c.threads.unwrap_or(1))
        .unwrap_or(1)
}

fn vm_memory_gib(vm: &crate::kube::types::VirtualMachine) -> f64 {
    vm.spec
        .template
        .spec
        .domain
        .resources
        .requests
        .as_ref()
        .and_then(|r| r.get("memory"))
        .map(|q| parse_memory(q) as f64 / (1024.0 * 1024.0 * 1024.0))
        .unwrap_or(0.0)
}

fn vm_size(vm: &crate::kube::types::VirtualMachine) -> (u32, u64) {
    let guest = vm
        .spec
        .template
        .spec
        .domain
        .memory
        .as_ref()
        .and_then(|m| m.guest.as_deref())
        .map(|q| parse_memory(q) as f64 / (1024.0 * 1024.0 * 1024.0));
    // `memory.guest` is what a resize changes; some VMs set only the request.
    let gib = guest.unwrap_or_else(|| vm_memory_gib(vm));
    (vm_cpu_cores(vm), (gib * 1024.0).round() as u64)
}

/// Samples every VM in the server's namespace. Read-only, so every replica keeps its own.
pub fn spawn_usage_sampler_loop(state: SharedState) {
    tokio::spawn(async move {
        loop {
            let (namespace, client) = {
                let s = state.read().await;
                (s.namespace.clone(), s.client())
            };
            match client.list_vms(&namespace).await {
                Ok(vms) => {
                    let mut names = Vec::new();
                    for vm in &vms {
                        let name = vm.metadata.name.clone().unwrap_or_default();
                        let size = vm_size(vm);
                        let usage =
                            super::fabric_vm_handlers::quick_vm_usage(&client, &namespace, &name)
                                .await;
                        if let Some(cpu_percent) = usage.cpu_percent {
                            let bytes = (size.1 > 0).then_some(size.1 as f64 * 1024.0 * 1024.0);
                            History::global().record(
                                &name,
                                size,
                                Sample {
                                    at: chrono::Utc::now().timestamp().max(0) as u64,
                                    cpu_percent,
                                    memory_percent: usage.memory_percent(bytes),
                                },
                            );
                        }
                        names.push(name);
                    }
                    History::global().retain(&names);
                }
                Err(e) => log::warn!("usage sampler: failed to list VMs: {e}"),
            }
            tokio::time::sleep(std::time::Duration::from_secs(advice::SAMPLE_INTERVAL_SECS)).await;
        }
    });
}

fn measured_text(m: &Measured) -> String {
    let memory = m
        .memory_p95
        .map(|p| format!(", memory {p:.0}%"))
        .unwrap_or_else(|| ", memory not measured".into());
    format!(
        "95th percentile CPU {:.0}% (peak {:.0}%){memory}, over {:.0} hours ({} samples)",
        m.cpu_p95, m.cpu_max, m.hours, m.samples
    )
}

/// The recommendations for one VM's measurements. `monthly_cost` only prices the saving.
fn recommendations_for(
    name: &str,
    m: &Measured,
    cpus: u32,
    memory_mib: u64,
    monthly_cost: f64,
) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    let mut push = |rec: OptimizationRecommendation, target: Option<(u32, u64)>| {
        let mut v = json!(rec);
        v["measured"] = json!(m);
        v["current"] = json!({ "cpus": cpus, "memory_mib": memory_mib });
        if let Some((cpus, memory_mib)) = target {
            v["suggested"] = json!({ "cpus": cpus, "memory_mib": memory_mib });
        }
        out.push(v);
    };
    if advice::is_idle(m) {
        push(
            OptimizationRecommendation::new(name, RecommendationType::Shutdown, monthly_cost)
                .with_priority(Priority::Critical)
                .with_savings_percent(100.0)
                .with_description(format!("VM looks idle: {}", measured_text(m)))
                .add_action("Verify whether the VM is still needed")
                .add_action("Stop it, or give it a power schedule")
                .with_impact(Impact::High),
            None,
        );
    }
    if let Some(size) = advice::smaller_size(m, cpus, memory_mib) {
        let share = |old: f64, new: f64| if old > 0.0 { (old - new) / old } else { 0.0 };
        let percent = (share(f64::from(cpus), f64::from(size.cpus))
            + share(memory_mib as f64, size.memory_mib as f64))
            * 50.0;
        push(
            OptimizationRecommendation::new(
                name,
                RecommendationType::RightSize,
                monthly_cost * percent / 100.0,
            )
            .with_priority(Priority::High)
            .with_savings_percent(percent)
            .with_description(format!(
                "Reduce from {cpus} vCPU / {memory_mib} MiB to {} vCPU / {} MiB: {}",
                size.cpus,
                size.memory_mib,
                measured_text(m)
            ))
            .add_action(format!(
                "Resize to {} vCPU and {} MiB",
                size.cpus, size.memory_mib
            ))
            .with_impact(Impact::Medium),
            Some((size.cpus, size.memory_mib)),
        );
    }
    out
}

/// The advice for the server's namespace, as JSON.
pub(super) async fn advice_report(state: &SharedState) -> anyhow::Result<serde_json::Value> {
    let (namespace, client) = {
        let s = state.read().await;
        (s.namespace.clone(), s.client())
    };
    let vms = client.list_vms(&namespace).await?;
    let min_hours = advice::min_hours();
    let mut recommendations = Vec::new();
    let (mut unmeasured, mut collecting) = (0u32, 0u32);
    for vm in &vms {
        let name = vm.metadata.name.clone().unwrap_or_default();
        let (cpus, memory_mib) = vm_size(vm);
        let samples = History::global().samples(&name, (cpus, memory_mib));
        if samples.is_empty() {
            unmeasured += 1;
            continue;
        }
        let Some(measured) = advice::summarize(&samples, min_hours) else {
            collecting += 1;
            continue;
        };
        let cost = estimated_monthly_cost(f64::from(cpus), memory_mib as f64 / 1024.0);
        recommendations.extend(recommendations_for(
            &name, &measured, cpus, memory_mib, cost,
        ));
    }
    Ok(json!({
        "recommendations": recommendations,
        "unmeasured_vms": unmeasured,
        "collecting_vms": collecting,
        "min_hours": min_hours,
        "cost_basis": {
            "cpu_per_core_hour": cpu_rate(),
            "memory_per_gb_hour": memory_rate(),
            "note": "estimated from allocated resources, not real billing data",
        },
    }))
}

pub async fn resource_optimizer_handler(State(state): State<SharedState>) -> impl IntoResponse {
    match advice_report(&state).await {
        Ok(report) => Json(report).into_response(),
        Err(e) => {
            let (st, j) = err_json(500, "OPTIMIZER_FAILED", &sanitize_error(&e));
            (st, j).into_response()
        }
    }
}
