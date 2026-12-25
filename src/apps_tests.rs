// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! `apps` against a fake API server that records every request.

use super::*;
use kube::client::Body;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Fake {
    /// Objects by URL path.
    objects: BTreeMap<String, Value>,
    /// (method, path, body)
    requests: Vec<(String, String, Value)>,
}

type Shared = Arc<Mutex<Fake>>;

fn status(code: u16) -> Value {
    json!({ "apiVersion": "v1", "kind": "Status", "status": "Failure", "code": code,
            "message": "nope", "reason": "" })
}

fn client(fake: Shared) -> Client {
    let service = tower::service_fn(move |req: http::Request<Body>| {
        let fake = fake.clone();
        async move {
            let method = req.method().to_string();
            let path = req.uri().path().to_string();
            let bytes = req.into_body().collect_bytes().await.expect("body");
            let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
            let mut f = fake.lock().expect("lock");
            f.requests
                .push((method.clone(), path.clone(), body.clone()));
            let (code, out) = match method.as_str() {
                "GET" => match f.objects.get(&path) {
                    Some(v) => (200, v.clone()),
                    None => {
                        // A collection: everything one level below the path.
                        let prefix = format!("{path}/");
                        let items: Vec<Value> = f
                            .objects
                            .iter()
                            .filter(|(k, _)| {
                                k.strip_prefix(&prefix).is_some_and(|r| !r.contains('/'))
                            })
                            .map(|(_, v)| v.clone())
                            .collect();
                        let last = path.rsplit('/').next().unwrap_or_default();
                        if [
                            "deployments",
                            "statefulsets",
                            "services",
                            "pods",
                            "persistentvolumeclaims",
                            "events",
                        ]
                        .contains(&last)
                        {
                            (200, json!({ "metadata": {}, "items": items }))
                        } else {
                            (404, status(404))
                        }
                    }
                },
                "POST" => {
                    let name = body["metadata"]["name"].as_str().unwrap_or_default();
                    let key = format!("{path}/{name}");
                    if let std::collections::btree_map::Entry::Vacant(e) = f.objects.entry(key) {
                        e.insert(body.clone());
                        (201, body)
                    } else {
                        (409, status(409))
                    }
                }
                "PUT" => {
                    f.objects.insert(path, body.clone());
                    (200, body)
                }
                "PATCH" => match f.objects.get(&path) {
                    Some(v) => (200, json!({ "metadata": v["metadata"] })),
                    None => (404, status(404)),
                },
                "DELETE" => {
                    f.objects.remove(&path);
                    (200, json!({ "kind": "Status", "status": "Success" }))
                }
                _ => (405, status(405)),
            };
            Ok::<_, std::convert::Infallible>(
                http::Response::builder()
                    .status(code)
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&out).expect("json")))
                    .expect("response"),
            )
        }
    });
    Client::new(service, "zorvia-system")
}

const DEPLOY: &str = "/apis/apps/v1/namespaces/team/deployments";
const STS: &str = "/apis/apps/v1/namespaces/team/statefulsets";
const CORE: &str = "/api/v1/namespaces/team";

fn request(template: &str) -> CreateApp {
    serde_json::from_value(json!({ "name": "db", "namespace": "team", "template": template }))
        .expect("request")
}

fn writes(fake: &Shared) -> Vec<(String, String)> {
    fake.lock()
        .expect("lock")
        .requests
        .iter()
        .filter(|(m, _, _)| m != "GET")
        .map(|(m, p, _)| (m.clone(), p.clone()))
        .collect()
}

fn object(fake: &Shared, path: &str) -> Value {
    fake.lock().expect("lock").objects[path].clone()
}

#[tokio::test]
async fn postgres_creates_secret_service_and_safe_statefulset() {
    let fake = Shared::default();
    let made = create(&client(fake.clone()), request("postgres"))
        .await
        .expect("create");
    assert_eq!(made.kind, "StatefulSet");
    assert_eq!(made.secret.as_deref(), Some("db-auth"));

    let secret = object(&fake, &format!("{CORE}/secrets/db-auth"));
    let password = secret["stringData"]["password"].as_str().expect("password");
    assert_eq!(password.len(), PASSWORD_LEN);
    assert_eq!(secret["metadata"]["labels"][LABEL_MANAGED], "true");

    let sts = object(&fake, &format!("{STS}/db"));
    let text = sts.to_string();
    assert!(
        !text.contains(password),
        "password must only be in the Secret"
    );
    assert!(!text.contains("hostPath"));
    assert!(!text.contains("\"privileged\":true"));
    assert_eq!(sts["metadata"]["labels"][LABEL_MANAGED], "true");
    assert_eq!(
        sts["spec"]["volumeClaimTemplates"][0]["spec"]["resources"]["requests"]["storage"],
        "5Gi"
    );
    let pod = &sts["spec"]["template"]["spec"];
    assert_eq!(pod["automountServiceAccountToken"], false);
    assert_eq!(
        object(&fake, &format!("{CORE}/services/db"))["spec"]["type"],
        "ClusterIP"
    );
}

#[tokio::test]
async fn nginx_without_a_volume_is_a_deployment() {
    let fake = Shared::default();
    let made = create(&client(fake.clone()), request("nginx"))
        .await
        .expect("create");
    assert_eq!(made.kind, "Deployment");
    assert!(made.secret.is_none());
    assert!(!writes(&fake).iter().any(|(_, p)| p.contains("secrets")));
}

#[test]
fn requests_are_validated() {
    let bad = |v: Value| {
        serde_json::from_value::<CreateApp>(v)
            .expect("shape")
            .resolve()
            .is_err()
    };
    let base = |k: &str, v: Value| {
        let mut r = json!({ "name": "a", "namespace": "team", "template": "nginx" });
        r[k] = v;
        r
    };
    assert!(bad(base("name", json!("1abc"))));
    assert!(bad(base("name", json!("a/../b"))));
    assert!(bad(base("namespace", json!("a/b"))));
    assert!(bad(base("image", json!("nginx latest"))));
    assert!(bad(base("port", json!(0))));
    assert!(bad(base("replicas", json!(21))));
    assert!(bad(base("env", json!([{ "name": "A=B", "value": "x" }]))));
    assert!(bad(base("env", json!([{ "name": "PGDATA" }]))));
    assert!(bad(
        json!({ "name": "a", "namespace": "t", "template": "custom" })
    ));
    assert!(bad(
        json!({ "name": "a", "namespace": "t", "template": "postgres", "replicas": 2 })
    ));
    assert!(bad(
        json!({ "name": "a", "namespace": "t", "template": "postgres", "volume_gb": 0 })
    ));
    assert!(bad(json!({
        "name": "a", "namespace": "t", "template": "custom", "image": "x", "port": 80,
        "volume_gb": 1, "mount_path": "/a/../b"
    })));
    assert!(serde_json::from_value::<CreateApp>(base("privileged", json!(true))).is_err());
}

#[tokio::test]
async fn unmanaged_objects_are_never_changed() {
    let fake = Shared::default();
    // Right name, but someone else's: no labels, or only the VM port-forward label.
    for labels in [json!({}), json!({ "zorvia.io/managed": "true" })] {
        fake.lock().expect("lock").objects.insert(
            format!("{DEPLOY}/db"),
            json!({ "metadata": { "name": "db", "namespace": "team", "labels": labels },
                    "spec": { "replicas": 1, "selector": {}, "template": {} } }),
        );
        let c = client(fake.clone());
        let edit_req = EditApp {
            image: Some("evil".into()),
            env: None,
        };
        for result in [
            scale(&c, "team", "db", 3).await.map(|_| ()),
            stop(&c, "team", "db").await.map(|_| ()),
            start(&c, "team", "db").await.map(|_| ()),
            restart(&c, "team", "db").await,
            edit(&c, "team", "db", edit_req).await,
            expose(&c, "team", "db", ExposeType::NodePort)
                .await
                .map(|_| ()),
            delete(&c, "team", "db", Volumes::Delete).await.map(|_| ()),
            events(&c, "team", "db").await.map(|_| ()),
        ] {
            assert_eq!(result.expect_err("refused").code, "NOT_MANAGED");
        }
    }
    assert!(writes(&fake).is_empty());
}

#[tokio::test]
async fn stop_remembers_the_replica_count() {
    let fake = Shared::default();
    let c = client(fake.clone());
    let mut req = request("nginx");
    req.replicas = Some(3);
    create(&c, req).await.expect("create");
    stop(&c, "team", "db").await.expect("stop");
    assert_eq!(
        object(&fake, &format!("{DEPLOY}/db"))["spec"]["replicas"],
        0
    );
    assert_eq!(start(&c, "team", "db").await.expect("start"), 3);
    assert_eq!(
        object(&fake, &format!("{DEPLOY}/db"))["spec"]["replicas"],
        3
    );
}

#[tokio::test]
async fn edit_keeps_the_secret_reference() {
    let fake = Shared::default();
    let c = client(fake.clone());
    create(&c, request("postgres")).await.expect("create");
    let change = EditApp {
        image: Some("postgres:17".into()),
        env: Some(vec![EnvEntry {
            name: "POSTGRES_DB".into(),
            value: "shop".into(),
        }]),
    };
    edit(&c, "team", "db", change).await.expect("edit");
    let sts = object(&fake, &format!("{STS}/db"));
    let container = &sts["spec"]["template"]["spec"]["containers"][0];
    assert_eq!(container["image"], "postgres:17");
    let names: Vec<&str> = container["env"]
        .as_array()
        .expect("env")
        .iter()
        .filter_map(|e| e["name"].as_str())
        .collect();
    assert_eq!(names, ["POSTGRES_DB", "POSTGRES_PASSWORD", "PGDATA"]);
}

#[tokio::test]
async fn expose_switches_the_service_type() {
    let fake = Shared::default();
    let c = client(fake.clone());
    create(&c, request("nginx")).await.expect("create");
    expose(&c, "team", "db", ExposeType::NodePort)
        .await
        .expect("expose");
    let svc = object(&fake, &format!("{CORE}/services/db"));
    assert_eq!(svc["spec"]["type"], "NodePort");
    assert_eq!(svc["spec"]["selector"][LABEL_APP], "db");
}

/// The claim the StatefulSet controller would have made.
fn add_claim(fake: &Shared, template: &str) {
    fake.lock().expect("lock").objects.insert(
        format!("{CORE}/persistentvolumeclaims/data-db-0"),
        json!({ "metadata": { "name": "data-db-0", "namespace": "team", "labels": {
            "zorvia.io/managed": "true", "zorvia.io/app": "db",
            "zorvia.io/app-template": template } } }),
    );
}

#[tokio::test]
async fn delete_keep_leaves_volume_and_secret_and_recreate_reuses_them() {
    let fake = Shared::default();
    let c = client(fake.clone());
    create(&c, request("postgres")).await.expect("create");
    add_claim(&fake, "postgres");
    let password =
        object(&fake, &format!("{CORE}/secrets/db-auth"))["stringData"]["password"].clone();

    let out = delete(&c, "team", "db", Volumes::Keep)
        .await
        .expect("delete");
    assert_eq!(
        out.kept,
        ["PersistentVolumeClaim/data-db-0", "Secret/db-auth"]
    );
    assert!(!writes(&fake)
        .iter()
        .any(|(m, p)| m == "DELETE" && (p.contains("secrets") || p.contains("claims"))));

    let again = create(&c, request("postgres")).await.expect("recreate");
    assert!(again.reused_volume);
    let after = object(&fake, &format!("{CORE}/secrets/db-auth"))["stringData"]["password"].clone();
    assert_eq!(after, password);
}

#[tokio::test]
async fn delete_with_volumes_removes_claim_and_secret() {
    let fake = Shared::default();
    let c = client(fake.clone());
    create(&c, request("redis")).await.expect("create");
    add_claim(&fake, "redis");
    let out = delete(&c, "team", "db", Volumes::Delete)
        .await
        .expect("delete");
    assert!(out.kept.is_empty());
    assert!(fake.lock().expect("lock").objects.is_empty());
}

#[tokio::test]
async fn a_foreign_volume_claim_is_not_adopted() {
    let fake = Shared::default();
    fake.lock().expect("lock").objects.insert(
        format!("{CORE}/persistentvolumeclaims/data-db-0"),
        json!({ "metadata": { "name": "data-db-0", "namespace": "team" } }),
    );
    let err = create(&client(fake.clone()), request("postgres"))
        .await
        .expect_err("refused");
    assert_eq!(err.status, 409);
    assert!(writes(&fake).is_empty());
}

#[test]
fn events_are_matched_to_the_app_only() {
    let pods = BTreeSet::from(["web-5f6-abc".to_string()]);
    assert!(event_belongs("Pod", "web-5f6-abc", "web", &pods));
    assert!(event_belongs("ReplicaSet", "web-5f6", "web", &pods));
    assert!(event_belongs(
        "PersistentVolumeClaim",
        "data-web-0",
        "web",
        &pods
    ));
    assert!(!event_belongs("ReplicaSet", "web-api-5f6", "web", &pods));
    assert!(!event_belongs("Pod", "web-other", "web", &pods));
    assert!(!event_belongs("VirtualMachine", "web", "web", &pods));
}

#[test]
fn events_with_only_an_event_time_are_placed_by_it() {
    let event = |v: Value| serde_json::from_value::<Event>(v).expect("event");
    let base = |extra: (&str, &str)| {
        let mut v = json!({"metadata": {"name": "e"}, "involvedObject": {}});
        v[extra.0] = json!(extra.1);
        event(v)
    };
    let pulled = base(("lastTimestamp", "2026-12-25T10:00:02Z"));
    let scheduled = base(("eventTime", "2026-12-25T10:00:01.000000Z"));
    let started = base(("lastTimestamp", "2026-12-25T10:00:03Z"));
    let mut events = [started, pulled, scheduled];
    events.sort_by_key(event_seen);
    let seen: Vec<_> = events.iter().filter_map(event_seen).collect();
    assert!(seen[0].starts_with("2026-12-25T10:00:01"), "{seen:?}");
    assert!(seen[2].starts_with("2026-12-25T10:00:03"), "{seen:?}");
}
