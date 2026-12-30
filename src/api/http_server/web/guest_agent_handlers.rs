// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Read-only views into a running guest through the GuestKit (Zyvor) guest agent:
//! agent version/health/snapshot readiness and the guest's own package, user,
//! certificate, container and security inventories. See docs/GUEST_AGENT.md.
//!
//! Needs the Zyvor agent (`guest_agent: "zyvor"` at creation) to be connected; the
//! stock qemu-guest-agent does not speak these methods. Only a fixed read-only method
//! set is reachable (`crate::guest_rpc`).

use super::*;

const AGENT_TIMEOUT_SECS: u64 = 20;

/// A failed agent call. The stock qemu-guest-agent counts as connected but rejects the
/// Zyvor methods, so say that instead of an opaque server error.
fn agent_error(e: &dyn std::fmt::Display) -> (StatusCode, Json<serde_json::Value>) {
    let msg = e.to_string();
    // The client may only see "Internal server error"; keep the reason in the server log.
    log::warn!("guest agent call failed: {msg}");
    if msg.contains("failed to switch protocol: 403") {
        err_json(
            409,
            "GUEST_EXEC_FORBIDDEN",
            "Zorvia is not allowed to run commands in VM pods, so it cannot reach the guest agent. Its Kubernetes role needs create on pods/exec",
        )
    } else if msg.contains("guestkit") && msg.contains("has not been found") {
        err_json(
            409,
            "GUEST_AGENT_UNSUPPORTED",
            "The agent in this VM does not provide these views. It is the stock qemu-guest-agent or an older Zyvor agent",
        )
    } else {
        err_json(502, "GUEST_AGENT_ERROR", &sanitize_error(e))
    }
}

/// Same name rule the other VM sub-resource handlers apply before using a VM name in a
/// Kubernetes label selector.
fn valid_vm_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 253
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.')
        && !s.starts_with(['-', '.'])
        && !s.ends_with(['-', '.'])
}

async fn connected_client(
    state: &SharedState,
    name: &str,
) -> Result<(kube::Client, String), Box<axum::response::Response>> {
    if !valid_vm_name(name) {
        let (st, j) = err_json(400, "INVALID_NAME", "Invalid VM name");
        return Err(Box::new((st, j).into_response()));
    }
    let s = state.read().await;
    let namespace = s.namespace.clone();
    let client = s.client();
    drop(s);
    match client.guest_ready_report(&namespace, name).await {
        Ok(r) if r.agent_connected => Ok((client.client(), namespace)),
        Ok(_) => {
            if let Err(e) = client.ensure_vm_or_vmi(&namespace, name).await {
                let (st, j) = lookup_error(&e);
                return Err(Box::new((st, j).into_response()));
            }
            let (st, j) = err_json(
                409,
                "GUEST_AGENT_NOT_CONNECTED",
                "The guest agent is not connected (create the VM with guest_agent: \"zyvor\", or wait for it to start)",
            );
            Err(Box::new((st, j).into_response()))
        }
        Err(e) => {
            let (st, j) = lookup_error(&e);
            Err(Box::new((st, j).into_response()))
        }
    }
}

/// `GET /vms/{name}/guest/agent`: agent version, health and snapshot readiness.
pub async fn guest_agent_info(
    State(state): State<SharedState>,
    Path(name): Path<String>,
) -> impl IntoResponse {
    let (kube, ns) = match connected_client(&state, &name).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let call = |m: &'static str| {
        let kube = kube.clone();
        let (ns, name) = (ns.clone(), name.clone());
        async move {
            crate::guest_rpc::call(
                &kube,
                &ns,
                &name,
                m,
                &serde_json::json!({}),
                AGENT_TIMEOUT_SECS,
            )
            .await
        }
    };
    let version = call("guestkit.getVersion").await;
    let version = match version {
        Ok(v) => v,
        Err(e) => {
            let (st, j) = agent_error(&e);
            return (st, j).into_response();
        }
    };
    let health = call("guestkit.getAgentHealth").await.ok();
    let readiness = call("guestkit.getSnapshotReadiness")
        .await
        .ok()
        .map(|r| crate::guest_rpc::summarize_readiness(&r));
    Json(serde_json::json!({
        "vm_name": name,
        "agent": "zyvor",
        "version": version,
        "health": health,
        "snapshot_readiness": readiness,
    }))
    .into_response()
}

/// `GET /vms/{name}/guest/inventory/{kind}` for packages, users, certificates, containers
/// and security.
pub async fn guest_inventory(
    State(state): State<SharedState>,
    Path((name, kind)): Path<(String, String)>,
) -> impl IntoResponse {
    let Some(method) = crate::guest_rpc::inventory_method(&kind) else {
        let (st, j) = err_json(
            404,
            "UNKNOWN_INVENTORY",
            "Use one of: packages, users, certificates, containers, security",
        );
        return (st, j).into_response();
    };
    let (kube, ns) = match connected_client(&state, &name).await {
        Ok(v) => v,
        Err(r) => return *r,
    };
    match crate::guest_rpc::call(
        &kube,
        &ns,
        &name,
        method,
        &serde_json::json!({}),
        AGENT_TIMEOUT_SECS,
    )
    .await
    {
        Ok(v) => Json(serde_json::json!({ "vm_name": name, "kind": kind, "inventory": v }))
            .into_response(),
        Err(e) => {
            let (st, j) = agent_error(&e);
            (st, j).into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_agent_is_named_not_hidden() {
        let (st, j) = agent_error(&"no reply from the guest agent: error: guest agent command failed: unable to execute QEMU agent command 'guestkit-rpc': The command guestkit-rpc has not been found");
        assert_eq!(st.as_u16(), 409);
        assert!(j.0.to_string().contains("qemu-guest-agent"));
        let (st, j) = agent_error(&"failed to upgrade to a WebSocket connection: failed to switch protocol: 403 Forbidden");
        assert_eq!(st.as_u16(), 409);
        assert!(j.0.to_string().contains("pods/exec"));
        let (st, _) = agent_error(&"guest agent did not answer within 20s");
        assert_eq!(st.as_u16(), 502);
    }
}
