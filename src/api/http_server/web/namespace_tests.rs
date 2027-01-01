// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! VMs across namespaces: what the list shows, and which namespace each action reaches.
//! The router runs against a fake apiserver that records every request it is sent.

use super::*;
use axum::body::Body;
use axum::http::Request;
use serde_json::{json, Value};
use std::sync::Mutex;
use tower::ServiceExt;

type Log = Arc<Mutex<Vec<String>>>;

const PASSWORD: &str = "Chosen-Pass-1";

fn vm(namespace: &str, name: &str) -> Value {
    json!({
        "apiVersion": "kubevirt.io/v1",
        "kind": "VirtualMachine",
        "metadata": { "name": name, "namespace": namespace, "uid": format!("{namespace}-{name}") },
        "spec": { "running": false, "template": { "spec": { "domain": { "resources": {} } } } }
    })
}

/// `web` in `team-b` is the big one: 6 cores and 12Gi, set as hotplug leaves it.
fn sized(namespace: &str) -> Value {
    let mut vm = vm(namespace, "web");
    vm["spec"]["template"]["spec"]["domain"] = match namespace {
        "team-b" => {
            json!({ "cpu": { "cores": 6 }, "memory": { "guest": "12Gi" }, "resources": {} })
        }
        _ => json!({ "resources": { "requests": { "memory": "256Mi" } } }),
    };
    vm
}

/// `web` exists in both `default` and `team-b`. `cluster_list` false mimics a namespaced Role.
fn apiserver(log: Log, cluster_list: bool) -> kube::Client {
    let service = tower::service_fn(move |request: http::Request<kube::client::Body>| {
        let log = log.clone();
        async move {
            let path = request.uri().path().to_string();
            log.lock()
                .unwrap()
                .push(format!("{} {path}", request.method()));
            let list = |items: Vec<Value>| {
                (
                    200,
                    json!({ "apiVersion": "v1", "kind": "List", "metadata": {}, "items": items }),
                )
            };
            let status = |code: u16, reason: &str| {
                (
                    code,
                    json!({ "apiVersion": "v1", "kind": "Status", "status": "Failure",
                            "message": reason, "reason": reason, "code": code }),
                )
            };
            let segments: Vec<&str> = path.trim_start_matches('/').split('/').collect();
            let (code, body) = match segments.as_slice() {
                ["apis", "kubevirt.io", "v1", "virtualmachines"] if cluster_list => {
                    list(vec![sized("default"), sized("team-b")])
                }
                ["apis", "kubevirt.io", "v1", "virtualmachines"] => status(403, "Forbidden"),
                ["apis", "kubevirt.io", "v1", "namespaces", ns, "virtualmachines"] => {
                    list(vec![sized(ns)])
                }
                ["apis", "kubevirt.io", "v1", "namespaces", ns, "virtualmachines", name] => {
                    (200, vm(ns, name))
                }
                ["api", "v1", "nodes"] => list(vec![json!({
                    "apiVersion": "v1", "kind": "Node", "metadata": { "name": "n1" },
                    "status": { "allocatable": { "cpu": "16", "memory": "64Gi" } }
                })]),
                ["apis", "kubevirt.io", "v1", "namespaces", ns, "virtualmachineinstances", name] => {
                    (
                        200,
                        json!({
                            "apiVersion": "kubevirt.io/v1", "kind": "VirtualMachineInstance",
                            "metadata": { "name": name, "namespace": ns },
                            "spec": { "domain": { "resources": {} } },
                            "status": { "nodeName": "n1" }
                        }),
                    )
                }
                _ => status(404, "NotFound"),
            };
            Ok::<_, std::convert::Infallible>(
                http::Response::builder()
                    .status(code)
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
        }
    });
    kube::Client::new(service, "default")
}

async fn app(log: Log, cluster_list: bool) -> Router {
    let kube_client = KubeClient::from_client(apiserver(log, cluster_list));
    let fleet = Arc::new(
        crate::multi_cluster::fleet::FleetService::from_env(kube_client.client(), "default".into())
            .await
            .unwrap(),
    );
    let db = crate::api::auth::UserDb::open(":memory:").unwrap();
    db.seed_admin_flagged("admin", PASSWORD, false).unwrap();
    build_router(Arc::new(RwLock::new(WebState {
        namespace: "default".into(),
        kube_client,
        fleet,
        lab_api_key: None,
        auth: Arc::new(crate::api::auth::AuthState::for_test(db)),
        kryton: None,
        atlas: None,
        audit: Arc::new(RwLock::new(crate::audit_trail::AuditTrail::from_env())),
        rate_limiter: RateLimiterState::new(10_000, 60),
    })))
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if !token.is_empty() {
        req = req.header("authorization", format!("Bearer {token}"));
    }
    let req = match body {
        Some(b) => req
            .header("content-type", "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn login(app: &Router, username: &str) -> String {
    let (st, body) = call(
        app,
        "POST",
        "/api/v1/auth/login",
        "",
        Some(json!({ "username": username, "password": PASSWORD })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{body}");
    body["token"].as_str().unwrap().to_string()
}

fn namespaces_of(list: &Value) -> Vec<String> {
    list.as_array()
        .unwrap_or_else(|| panic!("not a list: {list}"))
        .iter()
        .map(|v| v["namespace"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn the_lists_show_every_namespace_and_can_be_narrowed() {
    let app = app(Log::default(), true).await;
    let token = login(&app, "admin").await;

    let (st, body) = call(&app, "GET", "/api/vms", &token, None).await;
    assert_eq!(st, StatusCode::OK, "{body}");
    assert_eq!(namespaces_of(&body), ["default", "team-b"]);
    assert_eq!(
        (body[0]["local"].clone(), body[1]["local"].clone()),
        (json!(true), json!(false))
    );

    let (_, body) = call(&app, "GET", "/api/v1/vms", &token, None).await;
    assert_eq!(namespaces_of(&body["data"]), ["default", "team-b"]);

    for uri in ["/api/vms?namespace=team-b", "/api/v1/vms?namespace=team-b"] {
        let (_, body) = call(&app, "GET", uri, &token, None).await;
        let list = if body.is_array() {
            &body
        } else {
            &body["data"]
        };
        assert_eq!(namespaces_of(list), ["team-b"], "{uri}");
    }
}

#[tokio::test]
async fn without_a_cluster_wide_list_the_own_namespace_is_shown() {
    let app = app(Log::default(), false).await;
    let token = login(&app, "admin").await;
    let (st, body) = call(&app, "GET", "/api/vms", &token, None).await;
    assert_eq!(st, StatusCode::OK, "{body}");
    assert_eq!(namespaces_of(&body), ["default"]);
}

#[tokio::test]
async fn node_usage_counts_vms_in_every_namespace_it_may_list() {
    for (cluster_list, vms, cpu, memory_gib) in [(true, 2, 7.0, 12.25), (false, 1, 1.0, 0.25)] {
        let app = app(Log::default(), cluster_list).await;
        let token = login(&app, "admin").await;

        let (st, body) = call(&app, "GET", "/api/capacity/overview", &token, None).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["vm_count"], vms, "{body}");
        assert_eq!(body["used_cpu"], cpu, "{body}");
        assert_eq!(body["used_memory_gib"], memory_gib, "{body}");
        assert_eq!(body["nodes"][0]["vm_count"], vms, "{body}");

        let (_, body) = call(&app, "GET", "/api/zones", &token, None).await;
        assert_eq!(body[0]["vm_count"], vms, "{body}");

        // Both are called `web`; the route names no namespace, so it is the server's.
        let (st, body) = call(&app, "GET", "/api/placement/web", &token, None).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["workload"], "default/web");
    }
}

#[tokio::test]
async fn a_restricted_user_reads_and_reaches_only_their_namespaces() {
    let log = Log::default();
    let app = app(log.clone(), true).await;
    let admin = login(&app, "admin").await;
    let (st, user) = call(
        &app,
        "POST",
        "/api/v1/users",
        &admin,
        Some(json!({ "username": "bee", "password": PASSWORD, "role": "user" })),
    )
    .await;
    assert!(st.is_success(), "{user}");
    let id = user["id"].as_str().expect("user id").to_string();
    let (st, b) = call(
        &app,
        "PUT",
        &format!("/api/v1/users/{id}/namespaces"),
        &admin,
        Some(json!({ "namespaces": ["team-b"] })),
    )
    .await;
    assert!(st.is_success(), "{b}");
    let token = login(&app, "bee").await;
    log.lock().unwrap().clear();

    for uri in [
        "/api/capacity/overview",
        "/api/capacity/fit",
        "/api/zones",
        "/api/placement/web",
        "/api/placement/rebalance",
        "/api/v1/maintenance/plan?node=n1",
    ] {
        let (st, b) = call(&app, "GET", uri, &token, None).await;
        assert_eq!(st, StatusCode::FORBIDDEN, "{uri}: {b}");
    }
    assert!(log.lock().unwrap().is_empty());

    for uri in ["/api/vms", "/api/v1/vms"] {
        let (st, body) = call(&app, "GET", uri, &token, None).await;
        assert_eq!(st, StatusCode::OK, "{uri}: {body}");
        let list = if body.is_array() {
            &body
        } else {
            &body["data"]
        };
        assert_eq!(namespaces_of(list), ["team-b"], "{uri}");
    }
    for (method, uri) in [
        ("GET", "/api/vms?namespace=default"),
        ("GET", "/api/vms/web"),
        ("DELETE", "/api/vms/web"),
        ("DELETE", "/api/vms/web?namespace=default"),
        ("DELETE", "/api/vms/web?namespace=team-b&namespace=default"),
        ("POST", "/api/vms?namespace=team-b"),
    ] {
        let (st, b) = call(&app, method, uri, &token, None).await;
        assert!(
            st == StatusCode::FORBIDDEN || st.is_client_error(),
            "{method} {uri}: {st} {b}"
        );
    }
    let seen = log.lock().unwrap().clone();
    assert!(
        seen.iter().all(|r| r.contains("/namespaces/team-b/")),
        "{seen:?}"
    );

    let (st, b) = call(&app, "GET", "/api/vms/web?namespace=team-b", &token, None).await;
    assert_eq!(st, StatusCode::OK, "{b}");
    assert_eq!(b["namespace"], "team-b");
}

/// VM actions use the requested namespace: every per-VM route is driven with one and must reach
/// only it.
#[tokio::test]
async fn every_vm_route_stays_in_the_namespace_it_names() {
    let log = Log::default();
    let app = app(log.clone(), true).await;
    let token = login(&app, "admin").await;

    // (method, path under /api/vms/web, body, must reach the apiserver)
    let routes: Vec<(&str, &str, Option<Value>, bool)> = vec![
        ("GET", "", None, true),
        ("DELETE", "", None, true),
        ("DELETE", "?delete_disks=true", None, true),
        ("POST", "/start", None, true),
        ("POST", "/stop", None, true),
        ("POST", "/restart", None, true),
        ("POST", "/pause", None, true),
        ("POST", "/resume", None, true),
        ("GET", "/metrics", None, true),
        ("GET", "/guest-insight", None, true),
        ("GET", "/guest/agent", None, true),
        ("GET", "/logs", None, true),
        ("GET", "/disks", None, true),
        ("GET", "/interfaces", None, true),
        ("GET", "/migrations", None, true),
        ("POST", "/migrate", None, true),
        ("GET", "/snapshots", None, true),
        ("POST", "/snapshots", Some(json!({ "name": "s1" })), true),
        ("DELETE", "/snapshots/s1", None, true),
        ("POST", "/snapshots/s1/revert", None, true),
        ("GET", "/ha", None, true),
        (
            "PUT",
            "/ha",
            Some(json!({ "eviction_strategy": "None" })),
            true,
        ),
        ("GET", "/boot", None, true),
        ("GET", "/display", None, true),
        ("GET", "/cpu-model", None, true),
        ("GET", "/watchdog", None, true),
        ("GET", "/serials", None, true),
        ("GET", "/firmware/status", None, true),
        ("POST", "/firmware/uefi", Some(json!({})), false),
        ("GET", "/cpu/affinity", None, true),
        ("POST", "/hotplug/cpu", Some(json!({ "count": 2 })), true),
        (
            "POST",
            "/hotplug/memory",
            Some(json!({ "size_mb": 2048 })),
            true,
        ),
        (
            "POST",
            "/hotplug/disk",
            Some(json!({ "path": "claim" })),
            false,
        ),
        ("DELETE", "/hotplug/disk/d1", None, false),
        (
            "POST",
            "/hotplug/nic",
            Some(json!({ "bridge": "br0" })),
            false,
        ),
        ("DELETE", "/hotplug/nic/n1", None, false),
        (
            "POST",
            "/disks/root/resize",
            Some(json!({ "size": "30Gi" })),
            false,
        ),
        (
            "POST",
            "/port-forwards",
            Some(json!({ "guest_port": 22, "host_port": 0 })),
            false,
        ),
        ("DELETE", "/port-forwards/30022", None, false),
        ("POST", "/cloud-init", Some(json!({})), false),
        ("PUT", "/tags", Some(json!({ "tags": ["a"] })), true),
        ("POST", "/tags", Some(json!({ "tag": "a" })), true),
        ("DELETE", "/tags/a", None, true),
        (
            "POST",
            "/clone",
            Some(json!({ "target_name": "web-clone" })),
            true,
        ),
        ("GET", "/rescue/job1", None, false),
        ("DELETE", "/rescue/job1", None, false),
        ("POST", "/ai/diagnose", None, false),
    ];

    for (method, suffix, body, must_reach) in routes {
        log.lock().unwrap().clear();
        let sep = if suffix.contains('?') { '&' } else { '?' };
        let uri = format!("/api/vms/web{suffix}{sep}namespace=team-b");
        let (st, b) = call(&app, method, &uri, &token, body).await;
        let seen = log.lock().unwrap().clone();
        for request in &seen {
            assert!(
                !request.contains("/namespaces/default/"),
                "{method} {uri} ({st} {b}) reached another namespace: {request}"
            );
        }
        if must_reach {
            assert!(
                seen.iter().any(|r| r.contains("/namespaces/team-b/")),
                "{method} {uri} ({st} {b}) never reached team-b: {seen:?}"
            );
        }
    }
}

#[tokio::test]
async fn old_links_without_a_namespace_use_the_servers_own() {
    let log = Log::default();
    let app = app(log.clone(), true).await;
    let token = login(&app, "admin").await;
    let (st, b) = call(&app, "DELETE", "/api/vms/web", &token, None).await;
    assert!(st.is_success(), "{b}");
    let seen = log.lock().unwrap().clone();
    assert!(
        seen.contains(
            &"DELETE /apis/kubevirt.io/v1/namespaces/default/virtualmachines/web".to_string()
        ),
        "{seen:?}"
    );
    assert!(
        seen.iter().all(|r| !r.contains("/namespaces/team-b/")),
        "{seen:?}"
    );
}

#[tokio::test]
async fn actions_that_only_work_in_the_own_namespace_refuse_another() {
    let log = Log::default();
    let app = app(log.clone(), true).await;
    let token = login(&app, "admin").await;
    for (method, uri) in [
        ("GET", "/api/vms/web/snapshot-schedules?namespace=team-b"),
        ("POST", "/api/vms?namespace=team-b"),
        ("POST", "/api/templates/t/deploy?namespace=team-b"),
        ("DELETE", "/api/vms/web?ns=team-b"),
        ("DELETE", "/api/vms/web?namespace=default&namespace=team-b"),
        ("DELETE", "/api/vms/web?namespace=a%2Fb"),
    ] {
        let (st, b) = call(&app, method, uri, &token, Some(json!({}))).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{method} {uri}: {b}");
    }
    assert!(log.lock().unwrap().is_empty());
}
