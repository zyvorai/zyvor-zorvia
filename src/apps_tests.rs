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
    /// Requests matching (method, path suffix) fail with this status.
    fail: Vec<(&'static str, &'static str, u16)>,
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
            let injected = f
                .fail
                .iter()
                .find(|(m, p, _)| *m == method && path.ends_with(p))
                .map(|(_, _, code)| *code);
            let method = match injected {
                Some(_) => "FAIL".to_string(),
                None => method,
            };
            let (code, out) = match method.as_str() {
                "FAIL" => {
                    let code = injected.unwrap_or(500);
                    (code, status(code))
                }
                "GET" => match f.objects.get(&path) {
                    Some(v) => (200, v.clone()),
                    None => {
                        // A collection: everything one level below the path.
                        let prefix = format!("{path}/");
                        // Label selectors are ignored on purpose: the code
                        // under test must check labels itself.
                        let cluster_wide = !path.contains("/namespaces/");
                        let kind = format!("/{}", path.rsplit('/').next().unwrap_or_default());
                        let items: Vec<Value> = f
                            .objects
                            .iter()
                            .filter(|(k, _)| {
                                if cluster_wide {
                                    k.rsplit_once('/').is_some_and(|(c, _)| c.ends_with(&kind))
                                } else {
                                    k.strip_prefix(&prefix).is_some_and(|r| !r.contains('/'))
                                }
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
            undo::undo(&c, "team", "db", "x").await.map(|_| ()),
            expiry::set_expiry(&c, "team", "db", None).await.map(|_| ()),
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

// ── Undo ────────────────────────────────────────────────────────────

fn workload(fake: &Shared, c: &str) -> Workload {
    let v = object(fake, &format!("{c}/db"));
    if c == DEPLOY {
        Workload::Deployment(Box::new(serde_json::from_value(v).expect("deployment")))
    } else {
        Workload::StatefulSet(Box::new(serde_json::from_value(v).expect("statefulset")))
    }
}

fn offered(fake: &Shared) -> Option<undo::UndoInfo> {
    undo::info(&workload(fake, DEPLOY))
}

fn env(pairs: &[(&str, &str)]) -> Vec<EnvEntry> {
    pairs
        .iter()
        .map(|(n, v)| EnvEntry {
            name: (*n).into(),
            value: (*v).into(),
        })
        .collect()
}

async fn nginx(fake: &Shared, extra: Value) -> Client {
    let c = client(fake.clone());
    let mut body = json!({ "name": "db", "namespace": "team", "template": "nginx" });
    for (k, v) in extra.as_object().expect("object") {
        body[k] = v.clone();
    }
    create(&c, serde_json::from_value(body).expect("request"))
        .await
        .expect("create");
    c
}

fn replicas(fake: &Shared) -> Value {
    object(fake, &format!("{DEPLOY}/db"))["spec"]["replicas"].clone()
}

#[tokio::test]
async fn undo_takes_back_scale_stop_and_start_once() {
    let fake = Shared::default();
    let c = nginx(&fake, json!({ "replicas": 3 })).await;
    assert!(offered(&fake).is_none());

    scale(&c, "team", "db", 5).await.expect("scale");
    let u = offered(&fake).expect("undo offered");
    assert_eq!(u.restores, ["Replicas: 5 back to 3"]);
    undo::undo(&c, "team", "db", &u.id).await.expect("undo");
    assert_eq!(replicas(&fake), 3);
    assert!(offered(&fake).is_none());
    assert!(undo::undo(&c, "team", "db", &u.id).await.is_err());

    stop(&c, "team", "db").await.expect("stop");
    let u = offered(&fake).expect("undo offered");
    assert_eq!(u.action, undo::Action::Stop);
    undo::undo(&c, "team", "db", &u.id).await.expect("undo");
    assert_eq!(replicas(&fake), 3);

    stop(&c, "team", "db").await.expect("stop");
    start(&c, "team", "db").await.expect("start");
    let u = offered(&fake).expect("undo offered");
    assert_eq!(u.action, undo::Action::Start);
    undo::undo(&c, "team", "db", &u.id).await.expect("undo");
    assert_eq!(replicas(&fake), 0);
    assert_eq!(start(&c, "team", "db").await.expect("start"), 3);
}

#[tokio::test]
async fn undo_of_an_edit_restores_image_and_env_in_order() {
    let fake = Shared::default();
    let c = nginx(
        &fake,
        json!({ "env": [{ "name": "A", "value": "1" }, { "name": "B", "value": "" }] }),
    )
    .await;
    let original =
        object(&fake, &format!("{DEPLOY}/db"))["spec"]["template"]["spec"]["containers"][0].clone();
    let change = EditApp {
        image: Some("nginx:2".into()),
        env: Some(env(&[("B", "two"), ("C", "3")])),
    };
    edit(&c, "team", "db", change).await.expect("edit");
    let u = offered(&fake).expect("undo offered");
    assert_eq!(u.restores.len(), 4, "{:?}", u.restores);
    assert!(u.keeps.is_empty());
    undo::undo(&c, "team", "db", &u.id).await.expect("undo");
    let after =
        object(&fake, &format!("{DEPLOY}/db"))["spec"]["template"]["spec"]["containers"][0].clone();
    assert_eq!(after["image"], original["image"]);
    assert_eq!(after["env"][0], original["env"][0]);
    assert_eq!(after["env"][1]["name"], "B");
    assert_eq!(after["env"].as_array().map(Vec::len), Some(2));
}

#[tokio::test]
async fn secret_looking_values_never_reach_an_annotation() {
    let fake = Shared::default();
    let c = nginx(
        &fake,
        json!({ "env": [
            { "name": "API_TOKEN", "value": "hunter2-token" },
            { "name": "DATABASE_URL", "value": "postgres://u:hunter2-url@db/x" },
            { "name": "MODE", "value": "a" },
        ] }),
    )
    .await;
    let change = EditApp {
        image: None,
        env: Some(env(&[("MODE", "b"), ("NEW_PASSWORD", "hunter2-new")])),
    };
    edit(&c, "team", "db", change).await.expect("edit");
    let annotations = object(&fake, &format!("{DEPLOY}/db"))["metadata"]["annotations"].to_string();
    assert!(!annotations.contains("hunter2"), "{annotations}");
    let u = offered(&fake).expect("undo offered");
    assert_eq!(u.keeps.len(), 2, "{:?}", u.keeps);
    assert!(!format!("{:?}{:?}", u.restores, u.keeps).contains("hunter2"));
    undo::undo(&c, "team", "db", &u.id).await.expect("undo");
    let after = object(&fake, &format!("{DEPLOY}/db"))["spec"]["template"]["spec"]["containers"][0]
        ["env"]
        .clone();
    assert_eq!(after, json!([{ "name": "MODE", "value": "a" }]));
}

#[tokio::test]
async fn an_edit_of_only_a_secret_offers_no_undo() {
    let fake = Shared::default();
    let c = nginx(
        &fake,
        json!({ "env": [{ "name": "API_KEY", "value": "old" }] }),
    )
    .await;
    scale(&c, "team", "db", 2).await.expect("scale");
    let change = EditApp {
        image: None,
        env: Some(env(&[("API_KEY", "new")])),
    };
    edit(&c, "team", "db", change).await.expect("edit");
    assert!(offered(&fake).is_none());
    let annotations = object(&fake, &format!("{DEPLOY}/db"))["metadata"]["annotations"].clone();
    assert!(annotations.get(undo::ANNOTATION_UNDO).is_none());
}

#[tokio::test]
async fn undo_is_refused_after_any_later_change() {
    let fake = Shared::default();
    let c = nginx(&fake, json!({})).await;
    scale(&c, "team", "db", 2).await.expect("scale");
    let u = offered(&fake).expect("undo offered");

    assert_eq!(
        undo::undo(&c, "team", "db", "something-else")
            .await
            .expect_err("stale id")
            .status,
        409
    );
    // Someone changes the image outside Zorvia.
    fake.lock()
        .expect("lock")
        .objects
        .get_mut(&format!("{DEPLOY}/db"))
        .expect("deployment")["spec"]["template"]["spec"]["containers"][0]["image"] =
        json!("other:1");
    assert!(offered(&fake).is_none());
    let err = undo::undo(&c, "team", "db", &u.id)
        .await
        .expect_err("refused");
    assert_eq!(err.status, 409);
    assert!(err.message.contains("changed since"), "{}", err.message);
    assert_eq!(replicas(&fake), 2);
}

// ── Expiry ──────────────────────────────────────────────────────────

fn later(hours: i64) -> chrono::DateTime<chrono::Utc> {
    chrono::Utc::now() + chrono::Duration::hours(hours)
}

/// A Deployment exactly as given, to hand the reaper.
fn plant(fake: &Shared, name: &str, labels: Value) {
    fake.lock().expect("lock").objects.insert(
        format!("{DEPLOY}/{name}"),
        json!({ "metadata": { "name": name, "namespace": "team", "labels": labels },
                "spec": { "replicas": 1, "selector": {}, "template": {} } }),
    );
}

fn owned_labels(name: &str, expires: Option<&str>) -> Value {
    let mut l = json!({ "zorvia.io/managed": "true", "zorvia.io/app": name });
    if let Some(e) = expires {
        l[expiry::LABEL_EXPIRES] = json!(e);
    }
    l
}

#[tokio::test]
async fn the_reaper_leaves_unlabelled_unexpired_and_malformed_objects_alone() {
    let fake = Shared::default();
    let past = "1750000000";
    let future = later(2).timestamp().to_string();
    let expired_by = |labels: Value| {
        let mut l = labels;
        l[expiry::LABEL_EXPIRES] = json!(past);
        l
    };
    plant(&fake, "no-labels", expired_by(json!({})));
    plant(
        &fake,
        "no-app",
        expired_by(json!({ "zorvia.io/managed": "true" })),
    );
    plant(
        &fake,
        "no-managed",
        expired_by(json!({ "zorvia.io/app": "no-managed" })),
    );
    plant(
        &fake,
        "not-true",
        expired_by(json!({ "zorvia.io/managed": "false", "zorvia.io/app": "not-true" })),
    );
    plant(
        &fake,
        "other-app",
        expired_by(owned_labels("someone", None)),
    );
    plant(&fake, "forever", owned_labels("forever", None));
    plant(&fake, "young", owned_labels("young", Some(&future)));
    for (i, bad) in [
        "",
        "soon",
        "0",
        "1",
        "-1750000000",
        "+1750000000",
        "1750000000s",
        "2026-12-25T00:00:00Z",
        "99999999999999999999",
    ]
    .iter()
    .enumerate()
    {
        let name = format!("bad-{i}");
        plant(&fake, &name, owned_labels(&name, Some(bad)));
    }
    // Both kinds under one name: ambiguous.
    plant(&fake, "twin", owned_labels("twin", Some(past)));
    let twin = object(&fake, &format!("{DEPLOY}/twin"));
    fake.lock()
        .expect("lock")
        .objects
        .insert(format!("{STS}/twin"), twin);

    let out = expiry::reap(&client(fake.clone()), chrono::Utc::now())
        .await
        .expect("reap");
    assert!(out.is_empty(), "{out:?}");
    assert!(writes(&fake).is_empty(), "{:?}", writes(&fake));
}

#[tokio::test]
async fn expired_app_is_removed_once_and_only_after_its_time() {
    let fake = Shared::default();
    let c = nginx(&fake, json!({ "keep_hours": 1 })).await;
    let sts_template = object(&fake, &format!("{DEPLOY}/db"))["spec"]["template"].clone();
    assert!(!sts_template.to_string().contains(expiry::LABEL_EXPIRES));

    assert!(expiry::reap(&c, chrono::Utc::now())
        .await
        .expect("reap")
        .is_empty());
    let out = expiry::reap(&c, later(2)).await.expect("reap");
    let done = out[0].outcome.as_ref().expect("removed");
    assert_eq!(done.deleted, ["Service/db", "Deployment/db"]);
    assert!(fake.lock().expect("lock").objects.is_empty());
    assert!(expiry::reap(&c, later(2)).await.expect("reap").is_empty());
}

#[tokio::test]
async fn expiry_without_a_volume_removes_the_generated_secret() {
    let fake = Shared::default();
    let c = client(fake.clone());
    let mut req = request("redis");
    req.volume_gb = Some(0);
    req.keep_hours = Some(1);
    create(&c, req).await.expect("create");
    let out = expiry::reap(&c, later(2)).await.expect("reap");
    let done = out[0].outcome.as_ref().expect("removed");
    assert!(done.deleted.contains(&"Secret/db-auth".to_string()));
    assert!(fake.lock().expect("lock").objects.is_empty());
}

#[tokio::test]
async fn expiry_keeps_the_volume_and_its_secret() {
    let fake = Shared::default();
    let c = client(fake.clone());
    let mut req = request("postgres");
    req.keep_hours = Some(24);
    create(&c, req).await.expect("create");
    add_claim(&fake, "postgres");
    let out = expiry::reap(&c, later(25)).await.expect("reap");
    let done = out[0].outcome.as_ref().expect("removed");
    assert_eq!(done.deleted, ["Service/db", "StatefulSet/db"]);
    assert_eq!(
        done.kept,
        ["PersistentVolumeClaim/data-db-0", "Secret/db-auth"]
    );
    let left: Vec<String> = fake.lock().expect("lock").objects.keys().cloned().collect();
    assert_eq!(
        left,
        [
            format!("{CORE}/persistentvolumeclaims/data-db-0"),
            format!("{CORE}/secrets/db-auth")
        ]
    );
}

#[tokio::test]
async fn expiry_does_not_delete_a_foreign_service() {
    let fake = Shared::default();
    plant(&fake, "db", owned_labels("db", Some("1750000000")));
    fake.lock().expect("lock").objects.insert(
        format!("{CORE}/services/db"),
        json!({ "metadata": { "name": "db", "namespace": "team" } }),
    );
    expiry::reap(&client(fake.clone()), chrono::Utc::now())
        .await
        .expect("reap");
    assert!(object(&fake, &format!("{CORE}/services/db")).is_object());
}

#[tokio::test]
async fn a_failed_read_or_claim_removes_nothing() {
    for failure in [
        ("GET", "/deployments", 500),
        ("GET", "/statefulsets", 500),
        ("GET", "/statefulsets/db", 500),
        ("GET", "/persistentvolumeclaims", 500),
        ("GET", "/services/db", 500),
        ("PATCH", "/secrets/db-auth", 500),
        // Someone pressed Keep between the read and the claim.
        ("PUT", "/deployments/db", 409),
    ] {
        let fake = Shared::default();
        let c = client(fake.clone());
        let mut req = request("redis");
        req.volume_gb = Some(0);
        req.keep_hours = Some(1);
        create(&c, req).await.expect("create");
        fake.lock().expect("lock").fail.push(failure);
        let _ = expiry::reap(&c, later(2)).await;
        assert!(
            !writes(&fake).iter().any(|(m, _)| m == "DELETE"),
            "{failure:?}"
        );
        assert_eq!(fake.lock().expect("lock").objects.len(), 3, "{failure:?}");
    }
}

#[tokio::test]
async fn an_interrupted_removal_is_finished_and_cannot_be_kept() {
    let fake = Shared::default();
    let c = nginx(&fake, json!({})).await;
    {
        let mut f = fake.lock().expect("lock");
        let d = f.objects.get_mut(&format!("{DEPLOY}/db")).expect("d");
        d["metadata"]["labels"][expiry::LABEL_EXPIRES] = json!("1750000000");
        f.fail.push(("DELETE", "/deployments/db", 500));
    }
    let out = expiry::reap(&c, chrono::Utc::now()).await.expect("reap");
    assert!(out[0].outcome.is_err());
    let err = expiry::set_expiry(&c, "team", "db", None)
        .await
        .expect_err("too late");
    assert_eq!(err.status, 409);

    fake.lock().expect("lock").fail.clear();
    let out = expiry::reap(&c, chrono::Utc::now()).await.expect("reap");
    assert!(out[0].outcome.is_ok());
    assert!(fake.lock().expect("lock").objects.is_empty());
}

#[tokio::test]
async fn keep_and_extend() {
    let fake = Shared::default();
    let c = nginx(&fake, json!({ "keep_hours": 1 })).await;
    let at = |fake: &Shared| expiry::expires_at(workload(fake, DEPLOY).meta());
    let first = at(&fake).expect("expiry");
    expiry::set_expiry(&c, "team", "db", Some(2))
        .await
        .expect("extend");
    assert_eq!(at(&fake), Some(first + chrono::Duration::hours(2)));
    assert!(expiry::set_expiry(&c, "team", "db", Some(3)).await.is_err());

    assert_eq!(
        expiry::set_expiry(&c, "team", "db", None)
            .await
            .expect("keep"),
        None
    );
    assert!(at(&fake).is_none());
    assert!(expiry::reap(&c, later(1000))
        .await
        .expect("reap")
        .is_empty());
    // A forever app is never given an expiry after the fact.
    let err = expiry::set_expiry(&c, "team", "db", Some(1))
        .await
        .expect_err("refused");
    assert_eq!(err.status, 409);
}

#[tokio::test]
async fn forever_is_the_default_and_lifetimes_are_fixed() {
    let fake = Shared::default();
    nginx(&fake, json!({})).await;
    assert!(expiry::expires_at(workload(&fake, DEPLOY).meta()).is_none());
    let mut req = request("nginx");
    req.keep_hours = Some(3);
    assert!(req.resolve().is_err());
}
