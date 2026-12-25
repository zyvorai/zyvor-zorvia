// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Ready-made apps: a Deployment or StatefulSet with its Service, volume claims
//! and (for databases) a password Secret.
//!
//! Every object created here carries `zorvia.io/managed=true` and
//! `zorvia.io/app=<name>`, and every change first reads the object and refuses
//! it unless both labels match. Nothing here sets `privileged` or `hostPath`,
//! and Secret values are never read back or logged.
//!
//! [`undo`] takes back the last scale, stop, start or edit; [`expiry`] removes
//! apps that were deployed for a limited time.

use std::collections::{BTreeMap, BTreeSet};

use k8s_openapi::api::apps::v1::{Deployment, StatefulSet};
use k8s_openapi::api::core::v1::{
    Event, PersistentVolumeClaim, Pod, Secret, Service, ServicePort, ServiceSpec,
};
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use k8s_openapi::apimachinery::pkg::util::intstr::IntOrString;
use kube::api::{Api, DeleteParams, ListParams, Patch, PatchParams, PostParams};
use kube::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::kube::expose::LABEL_MANAGED;

pub mod expiry;
pub mod undo;

pub const LABEL_APP: &str = "zorvia.io/app";
pub const LABEL_TEMPLATE: &str = "zorvia.io/app-template";
/// Replica count to restore when a stopped app is started again.
const ANNOTATION_REPLICAS: &str = "zorvia.io/replicas";
const ANNOTATION_RESTARTED: &str = "kubectl.kubernetes.io/restartedAt";

const MAX_REPLICAS: i32 = 20;
const MAX_VOLUME_GB: u32 = 2048;
const MAX_ENV: usize = 100;
const PASSWORD_LEN: usize = 32;
const PASSWORD_KEY: &str = "password";
/// Env names the templates own; neither settable nor removable by an edit.
const RESERVED_ENV: [&str; 3] = ["PGDATA", "POSTGRES_PASSWORD", "REDIS_PASSWORD"];

// ── Errors ──────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct AppError {
    pub status: u16,
    pub code: &'static str,
    pub message: String,
}

impl AppError {
    fn new(status: u16, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
        }
    }
    fn invalid(message: impl Into<String>) -> Self {
        Self::new(400, "INVALID", message)
    }
    fn conflict(message: impl Into<String>) -> Self {
        Self::new(409, "CONFLICT", message)
    }
    fn not_managed(kind: &str, name: &str) -> Self {
        Self::new(
            403,
            "NOT_MANAGED",
            format!("{kind} {name} is not an app managed by Zorvia; it was left untouched"),
        )
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl From<kube::Error> for AppError {
    fn from(e: kube::Error) -> Self {
        // Only the API server's status is passed on; transport errors may carry internals.
        match e {
            kube::Error::Api(s) => {
                let (status, code) = match s.code {
                    403 => (403, "FORBIDDEN"),
                    404 => (404, "NOT_FOUND"),
                    409 => (409, "CONFLICT"),
                    400 | 422 => (400, "REJECTED"),
                    _ => (500, "KUBE_ERROR"),
                };
                Self::new(status, code, s.message.clone())
            }
            other => {
                log::warn!("apps: kube request failed: {other}");
                Self::new(500, "KUBE_ERROR", "Kubernetes request failed")
            }
        }
    }
}

type Result<T> = std::result::Result<T, AppError>;

// ── Requests ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Template {
    Nginx,
    Redis,
    Postgres,
    Custom,
}

struct Preset {
    image: &'static str,
    port: i32,
    mount_path: &'static str,
    /// Used when the request names no volume size.
    default_volume_gb: u32,
    password_env: Option<&'static str>,
}

impl Template {
    pub fn as_str(self) -> &'static str {
        match self {
            Template::Nginx => "nginx",
            Template::Redis => "redis",
            Template::Postgres => "postgres",
            Template::Custom => "custom",
        }
    }

    fn preset(self) -> Preset {
        let (image, port, mount_path, default_volume_gb, password_env) = match self {
            Template::Nginx => ("nginx:1.27-alpine", 80, "/usr/share/nginx/html", 0, None),
            Template::Redis => ("redis:7.4-alpine", 6379, "/data", 1, Some("REDIS_PASSWORD")),
            Template::Postgres => (
                "postgres:17-alpine",
                5432,
                "/var/lib/postgresql/data",
                5,
                Some("POSTGRES_PASSWORD"),
            ),
            Template::Custom => ("", 0, "/data", 0, None),
        };
        Preset {
            image,
            port,
            mount_path,
            default_volume_gb,
            password_env,
        }
    }

    /// Databases here are single instances: more replicas would be independent
    /// copies behind one Service, not a cluster.
    fn max_replicas(self) -> i32 {
        match self {
            Template::Redis | Template::Postgres => 1,
            Template::Nginx | Template::Custom => MAX_REPLICAS,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct EnvEntry {
    pub name: String,
    #[serde(default)]
    pub value: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateApp {
    pub name: String,
    pub namespace: String,
    pub template: Template,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub port: Option<i32>,
    #[serde(default)]
    pub env: Vec<EnvEntry>,
    #[serde(default)]
    pub replicas: Option<i32>,
    /// `0` means no volume.
    #[serde(default)]
    pub volume_gb: Option<u32>,
    #[serde(default)]
    pub mount_path: Option<String>,
    /// Hours until the app removes itself; absent means forever.
    #[serde(default)]
    pub keep_hours: Option<u32>,
}

/// A request with defaults applied and every field checked.
#[derive(Debug, Clone)]
struct Spec {
    name: String,
    namespace: String,
    template: Template,
    image: String,
    port: i32,
    env: Vec<EnvEntry>,
    replicas: i32,
    volume_gb: u32,
    mount_path: String,
    keep_hours: Option<u32>,
}

/// DNS-1035 label, short enough for `data-<name>-<ordinal>` and pod labels.
pub fn valid_app_name(s: &str) -> bool {
    s.len() <= 40
        && s.starts_with(|c: char| c.is_ascii_lowercase())
        && !s.ends_with('-')
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub fn valid_namespace(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 63
        && !s.starts_with('-')
        && !s.ends_with('-')
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn check_image(image: &str) -> Result<()> {
    if image.is_empty()
        || image.len() > 255
        || !image
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-/:@".contains(c))
    {
        return Err(AppError::invalid("invalid image reference"));
    }
    Ok(())
}

fn check_env(env: &[EnvEntry]) -> Result<()> {
    if env.len() > MAX_ENV {
        return Err(AppError::invalid("too many environment variables"));
    }
    let mut seen = BTreeSet::new();
    for e in env {
        let ok = !e.name.is_empty()
            && !e.name.starts_with(|c: char| c.is_ascii_digit())
            && e.name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c));
        if !ok {
            return Err(AppError::invalid("invalid environment variable name"));
        }
        if RESERVED_ENV.contains(&e.name.as_str()) {
            return Err(AppError::invalid(format!(
                "{} is managed by Zorvia",
                e.name
            )));
        }
        if e.value.len() > 32_768 || e.value.contains('\0') {
            return Err(AppError::invalid("environment value too long or binary"));
        }
        if !seen.insert(e.name.as_str()) {
            return Err(AppError::invalid(format!("{} is set twice", e.name)));
        }
    }
    Ok(())
}

fn check_replicas(template: Template, replicas: i32) -> Result<()> {
    let max = template.max_replicas();
    if !(0..=max).contains(&replicas) {
        return Err(AppError::invalid(format!(
            "replicas for {} must be between 0 and {max}",
            template.as_str()
        )));
    }
    Ok(())
}

impl CreateApp {
    fn resolve(self) -> Result<Spec> {
        let preset = self.template.preset();
        if !valid_app_name(&self.name) {
            return Err(AppError::invalid(
                "name must be 1-40 lowercase letters, digits or '-', starting with a letter",
            ));
        }
        if !valid_namespace(&self.namespace) {
            return Err(AppError::invalid("invalid namespace"));
        }
        let image = self
            .image
            .map(|i| i.trim().to_string())
            .filter(|i| !i.is_empty())
            .unwrap_or_else(|| preset.image.to_string());
        check_image(&image)?;
        let port = self.port.unwrap_or(preset.port);
        if !(1..=65535).contains(&port) {
            return Err(AppError::invalid("port must be between 1 and 65535"));
        }
        check_env(&self.env)?;
        let replicas = self.replicas.unwrap_or(1);
        check_replicas(self.template, replicas)?;
        let volume_gb = self.volume_gb.unwrap_or(preset.default_volume_gb);
        if volume_gb > MAX_VOLUME_GB {
            return Err(AppError::invalid("volume size too large"));
        }
        if self.template == Template::Postgres && volume_gb == 0 {
            return Err(AppError::invalid("postgres needs a volume"));
        }
        let mount_path = match (self.template, self.mount_path) {
            (Template::Custom, Some(p)) if !p.trim().is_empty() => p.trim().to_string(),
            _ => preset.mount_path.to_string(),
        };
        if !mount_path.starts_with('/')
            || mount_path == "/"
            || mount_path.contains(':')
            || mount_path.split('/').any(|s| s == "..")
        {
            return Err(AppError::invalid(
                "mount path must be an absolute directory",
            ));
        }
        if let Some(h) = self.keep_hours {
            expiry::check_hours(h)?;
        }
        Ok(Spec {
            keep_hours: self.keep_hours,
            name: self.name,
            namespace: self.namespace,
            template: self.template,
            image,
            port,
            env: self.env,
            replicas,
            volume_gb,
            mount_path,
        })
    }
}

// ── Manifests ───────────────────────────────────────────────────────

fn app_labels(name: &str, template: Template) -> BTreeMap<String, String> {
    BTreeMap::from([
        (LABEL_MANAGED.to_string(), "true".to_string()),
        (LABEL_APP.to_string(), name.to_string()),
        (LABEL_TEMPLATE.to_string(), template.as_str().to_string()),
    ])
}

fn selector(name: &str) -> BTreeMap<String, String> {
    BTreeMap::from([(LABEL_APP.to_string(), name.to_string())])
}

fn meta(spec: &Spec, name: &str) -> ObjectMeta {
    ObjectMeta {
        name: Some(name.to_string()),
        namespace: Some(spec.namespace.clone()),
        labels: Some(app_labels(&spec.name, spec.template)),
        ..Default::default()
    }
}

/// A ClusterIP Service over whatever carries `selector`; `expose` switches the type.
fn selector_service(
    metadata: ObjectMeta,
    selector: BTreeMap<String, String>,
    port: i32,
) -> Service {
    Service {
        metadata,
        spec: Some(ServiceSpec {
            type_: Some("ClusterIP".into()),
            selector: Some(selector),
            ports: Some(vec![ServicePort {
                name: Some("app".into()),
                port,
                target_port: Some(IntOrString::Int(port)),
                protocol: Some("TCP".into()),
                ..Default::default()
            }]),
            ..Default::default()
        }),
        status: None,
    }
}

fn secret_name(app: &str) -> String {
    format!("{app}-auth")
}

fn pvc_name(app: &str, ordinal: i32) -> String {
    format!("data-{app}-{ordinal}")
}

fn generate_password() -> String {
    use rand::distr::{Alphanumeric, SampleString};
    Alphanumeric.sample_string(&mut rand::rng(), PASSWORD_LEN)
}

fn password_secret(spec: &Spec) -> Secret {
    Secret {
        metadata: meta(spec, &secret_name(&spec.name)),
        type_: Some("Opaque".into()),
        string_data: Some(BTreeMap::from([(
            PASSWORD_KEY.to_string(),
            generate_password(),
        )])),
        ..Default::default()
    }
}

fn pod_template(spec: &Spec) -> Value {
    let preset = spec.template.preset();
    let mut env: Vec<Value> = spec
        .env
        .iter()
        .map(|e| json!({ "name": e.name, "value": e.value }))
        .collect();
    if let Some(var) = preset.password_env {
        env.push(json!({
            "name": var,
            "valueFrom": { "secretKeyRef": { "name": secret_name(&spec.name), "key": PASSWORD_KEY } },
        }));
    }
    if spec.template == Template::Postgres {
        // A fresh volume has lost+found at its root, which initdb refuses.
        env.push(json!({ "name": "PGDATA", "value": "/var/lib/postgresql/data/pgdata" }));
    }
    let mut container = json!({
        "name": "app",
        "image": spec.image,
        "ports": [{ "containerPort": spec.port }],
        "env": env,
        "securityContext": { "privileged": false, "allowPrivilegeEscalation": false },
    });
    if spec.template == Template::Redis {
        container["args"] = json!([
            "sh",
            "-c",
            "exec redis-server --requirepass \"$REDIS_PASSWORD\" --appendonly yes --dir /data",
        ]);
    }
    if spec.volume_gb > 0 {
        container["volumeMounts"] = json!([{ "name": "data", "mountPath": spec.mount_path }]);
    }
    json!({
        "metadata": { "labels": app_labels(&spec.name, spec.template) },
        "spec": { "automountServiceAccountToken": false, "containers": [container] },
    })
}

fn build<T: serde::de::DeserializeOwned>(value: Value) -> Result<T> {
    serde_json::from_value(value)
        .map_err(|_| AppError::new(500, "BUILD_FAILED", "could not build the manifest"))
}

fn workload_meta(spec: &Spec) -> ObjectMeta {
    let mut m = meta(spec, &spec.name);
    if let Some(h) = spec.keep_hours {
        let at = chrono::Utc::now() + chrono::Duration::hours(h.into());
        expiry::set_label(&mut m, at);
    }
    m
}

fn deployment(spec: &Spec) -> Result<Deployment> {
    build(json!({
        "apiVersion": "apps/v1",
        "kind": "Deployment",
        "metadata": workload_meta(spec),
        "spec": {
            "replicas": spec.replicas,
            "selector": { "matchLabels": selector(&spec.name) },
            "template": pod_template(spec),
        },
    }))
}

fn stateful_set(spec: &Spec) -> Result<StatefulSet> {
    build(json!({
        "apiVersion": "apps/v1",
        "kind": "StatefulSet",
        "metadata": workload_meta(spec),
        "spec": {
            "replicas": spec.replicas,
            "serviceName": spec.name,
            "selector": { "matchLabels": selector(&spec.name) },
            "template": pod_template(spec),
            "volumeClaimTemplates": [{
                "metadata": { "name": "data", "labels": app_labels(&spec.name, spec.template) },
                "spec": {
                    "accessModes": ["ReadWriteOnce"],
                    "resources": { "requests": { "storage": format!("{}Gi", spec.volume_gb) } },
                },
            }],
        },
    }))
}

// ── Ownership ───────────────────────────────────────────────────────

/// True only for an object this module made for the app `app`.
pub fn is_owned(meta: &ObjectMeta, app: &str) -> bool {
    meta.labels.as_ref().is_some_and(|l| {
        l.get(LABEL_MANAGED).map(String::as_str) == Some("true")
            && l.get(LABEL_APP).map(String::as_str) == Some(app)
    })
}

fn template_of(meta: &ObjectMeta) -> Template {
    match meta
        .labels
        .as_ref()
        .and_then(|l| l.get(LABEL_TEMPLATE))
        .map(String::as_str)
    {
        Some("nginx") => Template::Nginx,
        Some("redis") => Template::Redis,
        Some("postgres") => Template::Postgres,
        _ => Template::Custom,
    }
}

#[derive(Clone)]
enum Workload {
    Deployment(Box<Deployment>),
    StatefulSet(Box<StatefulSet>),
}

impl Workload {
    fn meta(&self) -> &ObjectMeta {
        match self {
            Workload::Deployment(d) => &d.metadata,
            Workload::StatefulSet(s) => &s.metadata,
        }
    }
    fn meta_mut(&mut self) -> &mut ObjectMeta {
        match self {
            Workload::Deployment(d) => &mut d.metadata,
            Workload::StatefulSet(s) => &mut s.metadata,
        }
    }
    fn kind(&self) -> &'static str {
        match self {
            Workload::Deployment(_) => "Deployment",
            Workload::StatefulSet(_) => "StatefulSet",
        }
    }
    fn replicas(&self) -> i32 {
        match self {
            Workload::Deployment(d) => d.spec.as_ref().and_then(|s| s.replicas),
            Workload::StatefulSet(s) => s.spec.as_ref().and_then(|s| s.replicas),
        }
        .unwrap_or(1)
    }
    fn ready(&self) -> i32 {
        match self {
            Workload::Deployment(d) => d.status.as_ref().and_then(|s| s.ready_replicas),
            Workload::StatefulSet(s) => s.status.as_ref().and_then(|s| s.ready_replicas),
        }
        .unwrap_or(0)
    }
    fn set_replicas(&mut self, n: i32) {
        match self {
            Workload::Deployment(d) => {
                if let Some(s) = d.spec.as_mut() {
                    s.replicas = Some(n);
                }
            }
            Workload::StatefulSet(st) => {
                if let Some(s) = st.spec.as_mut() {
                    s.replicas = Some(n);
                }
            }
        }
    }
    fn template(&self) -> Option<&k8s_openapi::api::core::v1::PodTemplateSpec> {
        match self {
            Workload::Deployment(d) => d.spec.as_ref().map(|s| &s.template),
            Workload::StatefulSet(st) => st.spec.as_ref().map(|s| &s.template),
        }
    }
    fn template_mut(&mut self) -> Option<&mut k8s_openapi::api::core::v1::PodTemplateSpec> {
        match self {
            Workload::Deployment(d) => d.spec.as_mut().map(|s| &mut s.template),
            Workload::StatefulSet(st) => st.spec.as_mut().map(|s| &mut s.template),
        }
    }
    fn volume_size(&self) -> Option<String> {
        let Workload::StatefulSet(st) = self else {
            return None;
        };
        st.spec
            .as_ref()?
            .volume_claim_templates
            .as_ref()?
            .first()?
            .spec
            .as_ref()?
            .resources
            .as_ref()?
            .requests
            .as_ref()?
            .get("storage")
            .map(|q| q.0.clone())
    }
}

fn api<K>(client: &Client, ns: &str) -> Api<K>
where
    K: kube::Resource<Scope = k8s_openapi::NamespaceResourceScope>,
    K::DynamicType: Default,
{
    Api::namespaced(client.clone(), ns)
}

/// The app's workload, only if it carries Zorvia's labels.
async fn owned_workload(client: &Client, ns: &str, name: &str) -> Result<Workload> {
    if !valid_namespace(ns) || !valid_app_name(name) {
        return Err(AppError::invalid("invalid namespace or app name"));
    }
    let found = match api::<Deployment>(client, ns).get_opt(name).await? {
        Some(d) => Workload::Deployment(Box::new(d)),
        None => match api::<StatefulSet>(client, ns).get_opt(name).await? {
            Some(s) => Workload::StatefulSet(Box::new(s)),
            None => return Err(AppError::new(404, "NOT_FOUND", "no such app")),
        },
    };
    if !is_owned(found.meta(), name) {
        return Err(AppError::not_managed(found.kind(), name));
    }
    Ok(found)
}

/// `replace` carries the resourceVersion read with the labels, so a concurrent
/// change (including someone removing the labels) fails with a conflict.
async fn replace(client: &Client, ns: &str, name: &str, w: &Workload) -> Result<()> {
    let pp = PostParams::default();
    match w {
        Workload::Deployment(d) => {
            api::<Deployment>(client, ns).replace(name, &pp, d).await?;
        }
        Workload::StatefulSet(s) => {
            api::<StatefulSet>(client, ns).replace(name, &pp, s).await?;
        }
    }
    Ok(())
}

/// Refuse to mount a claim that already exists and is not this app's.
async fn check_claims(
    client: &Client,
    ns: &str,
    name: &str,
    template: Template,
    replicas: i32,
) -> Result<bool> {
    let claims = api::<PersistentVolumeClaim>(client, ns);
    let mut reused = false;
    for i in 0..replicas.max(1) {
        let claim = pvc_name(name, i);
        if let Some(c) = claims.get_opt(&claim).await? {
            if !is_owned(&c.metadata, name) || template_of(&c.metadata) != template {
                return Err(AppError::conflict(format!(
                    "volume claim {claim} already exists and does not belong to this app"
                )));
            }
            reused = true;
        }
    }
    Ok(reused)
}

/// Labels of an existing Secret, without ever receiving its data: an empty merge
/// patch changes nothing and the metadata-only response carries no values (and
/// needs no `get` on secrets).
async fn secret_meta(client: &Client, ns: &str, name: &str) -> Result<Option<ObjectMeta>> {
    match api::<Secret>(client, ns)
        .patch_metadata(name, &PatchParams::default(), &Patch::Merge(json!({})))
        .await
    {
        Ok(m) => Ok(Some(m.metadata)),
        Err(kube::Error::Api(s)) if s.code == 404 => Ok(None),
        Err(e) => Err(e.into()),
    }
}

// ── Create ──────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct Created {
    pub name: String,
    pub namespace: String,
    pub kind: &'static str,
    /// Where the password lives; its value is never returned.
    pub secret: Option<String>,
    pub reused_volume: bool,
}

pub async fn create(client: &Client, req: CreateApp) -> Result<Created> {
    let spec = req.resolve()?;
    let (ns, name) = (spec.namespace.as_str(), spec.name.as_str());

    if api::<Deployment>(client, ns).get_opt(name).await?.is_some()
        || api::<StatefulSet>(client, ns)
            .get_opt(name)
            .await?
            .is_some()
    {
        return Err(AppError::conflict(format!("{name} already exists in {ns}")));
    }
    let reused_volume = if spec.volume_gb > 0 {
        check_claims(client, ns, name, spec.template, spec.replicas).await?
    } else {
        false
    };

    let pp = PostParams::default();
    let mut secret = None;
    let mut new_secret = false;
    if spec.template.preset().password_env.is_some() {
        let sname = secret_name(name);
        match api::<Secret>(client, ns)
            .create(&pp, &password_secret(&spec))
            .await
        {
            Ok(_) => new_secret = true,
            // Kept by an earlier delete together with the volume.
            Err(kube::Error::Api(s)) if s.code == 409 => {
                let owned = secret_meta(client, ns, &sname)
                    .await?
                    .is_some_and(|m| is_owned(&m, name));
                if !owned {
                    return Err(AppError::conflict(format!(
                        "secret {sname} already exists and does not belong to this app"
                    )));
                }
            }
            Err(e) => return Err(e.into()),
        }
        secret = Some(sname);
    }

    let result = create_rest(client, &spec, new_secret && reused_volume).await;
    match result {
        Ok(kind) => Ok(Created {
            name: spec.name.clone(),
            namespace: spec.namespace.clone(),
            kind,
            secret,
            reused_volume,
        }),
        Err(e) => {
            // Roll back only what this request made.
            if let (true, Some(s)) = (new_secret, secret) {
                if let Err(err) = api::<Secret>(client, ns)
                    .delete(&s, &DeleteParams::default())
                    .await
                {
                    log::warn!(
                        "apps: could not remove secret {ns}/{s} after a failed create: {err}"
                    );
                }
            }
            Err(e)
        }
    }
}

async fn create_rest(client: &Client, spec: &Spec, password_lost: bool) -> Result<&'static str> {
    let (ns, name) = (spec.namespace.as_str(), spec.name.as_str());
    if password_lost && spec.template == Template::Postgres {
        return Err(AppError::conflict(
            "a kept volume exists but its password Secret is gone; a new password would not \
             open the old database. Delete the volume claim or use another name",
        ));
    }
    let pp = PostParams::default();
    let services = api::<Service>(client, ns);
    let svc = selector_service(meta(spec, name), selector(name), spec.port);
    services.create(&pp, &svc).await?;

    let made = if spec.volume_gb > 0 {
        match stateful_set(spec) {
            Ok(s) => api::<StatefulSet>(client, ns)
                .create(&pp, &s)
                .await
                .map(|_| "StatefulSet")
                .map_err(AppError::from),
            Err(e) => Err(e),
        }
    } else {
        match deployment(spec) {
            Ok(d) => api::<Deployment>(client, ns)
                .create(&pp, &d)
                .await
                .map(|_| "Deployment")
                .map_err(AppError::from),
            Err(e) => Err(e),
        }
    };
    if made.is_err() {
        if let Err(err) = services.delete(name, &DeleteParams::default()).await {
            log::warn!("apps: could not remove service {ns}/{name} after a failed create: {err}");
        }
    }
    made
}

// ── Read ────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct AppSummary {
    pub name: String,
    pub namespace: String,
    pub template: Template,
    pub kind: &'static str,
    pub image: String,
    pub replicas: i32,
    pub ready: i32,
    pub max_replicas: i32,
    pub port: Option<i32>,
    /// Literal variables an edit may change.
    pub env: Vec<EnvEntry>,
    pub secret_name: Option<String>,
    pub service_type: Option<String>,
    pub cluster_ip: Option<String>,
    pub node_port: Option<i32>,
    pub volume_size: Option<String>,
    pub created: Option<String>,
    /// When the app removes itself; `None` means never.
    pub expires_at: Option<String>,
    /// The removal has started and can no longer be cancelled.
    pub removing: bool,
    /// The last change, while it can still be taken back.
    pub undo: Option<undo::UndoInfo>,
}

fn summarize(w: &Workload, services: &[Service]) -> AppSummary {
    let meta = w.meta();
    let name = meta.name.clone().unwrap_or_default();
    let namespace = meta.namespace.clone().unwrap_or_default();
    let container = w
        .template()
        .and_then(|t| t.spec.as_ref())
        .and_then(|s| s.containers.first());
    let all_env = container.and_then(|c| c.env.clone()).unwrap_or_default();
    let secret_name = all_env.iter().find_map(|e| {
        let r = e.value_from.as_ref()?.secret_key_ref.as_ref()?;
        Some(r.name.clone())
    });
    let env = all_env
        .into_iter()
        .filter(|e| e.value_from.is_none() && !RESERVED_ENV.contains(&e.name.as_str()))
        .map(|e| EnvEntry {
            name: e.name,
            value: e.value.unwrap_or_default(),
        })
        .collect();
    let svc = services
        .iter()
        .find(|s| {
            s.metadata.name.as_deref() == Some(name.as_str())
                && s.metadata.namespace.as_deref() == Some(namespace.as_str())
                && is_owned(&s.metadata, &name)
        })
        .and_then(|s| s.spec.as_ref());
    let svc_port = svc.and_then(|s| s.ports.as_ref()).and_then(|p| p.first());
    let template = template_of(meta);
    AppSummary {
        template,
        kind: w.kind(),
        image: container.and_then(|c| c.image.clone()).unwrap_or_default(),
        replicas: w.replicas(),
        ready: w.ready(),
        max_replicas: template.max_replicas(),
        port: svc_port.map(|p| p.port),
        env,
        secret_name,
        service_type: svc.and_then(|s| s.type_.clone()),
        cluster_ip: svc.and_then(|s| s.cluster_ip.clone()),
        node_port: svc_port.and_then(|p| p.node_port),
        volume_size: w.volume_size(),
        expires_at: expiry::expires_at(meta).map(expiry::rfc3339),
        removing: expiry::removing(meta, chrono::Utc::now()),
        undo: undo::info(w),
        created: meta.creation_timestamp.as_ref().map(|t| t.0.to_string()),
        name,
        namespace,
    }
}

async fn list_in(
    client: &Client,
    ns: Option<&str>,
) -> std::result::Result<Vec<AppSummary>, kube::Error> {
    fn scoped<K>(client: &Client, ns: Option<&str>) -> Api<K>
    where
        K: kube::Resource<Scope = k8s_openapi::NamespaceResourceScope>,
        K::DynamicType: Default,
    {
        match ns {
            Some(ns) => Api::namespaced(client.clone(), ns),
            None => Api::all(client.clone()),
        }
    }
    let lp = ListParams::default().labels(&format!("{LABEL_MANAGED}=true,{LABEL_APP}"));
    let services: Vec<Service> = scoped::<Service>(client, ns).list(&lp).await?.items;
    let mut workloads: Vec<Workload> = Vec::new();
    for d in scoped::<Deployment>(client, ns).list(&lp).await?.items {
        workloads.push(Workload::Deployment(Box::new(d)));
    }
    for s in scoped::<StatefulSet>(client, ns).list(&lp).await?.items {
        workloads.push(Workload::StatefulSet(Box::new(s)));
    }
    let mut out: Vec<AppSummary> = workloads
        .iter()
        .filter(|w| {
            w.meta()
                .name
                .as_deref()
                .is_some_and(|n| is_owned(w.meta(), n))
        })
        .map(|w| summarize(w, &services))
        .collect();
    out.sort_by(|a, b| (&a.namespace, &a.name).cmp(&(&b.namespace, &b.name)));
    Ok(out)
}

/// Apps in one namespace, or everywhere. A namespace-scoped install cannot list
/// cluster-wide, so "everywhere" then means Zorvia's own namespace.
pub async fn list(client: &Client, ns: Option<&str>) -> Result<Vec<AppSummary>> {
    if ns.is_some_and(|n| !valid_namespace(n)) {
        return Err(AppError::invalid("invalid namespace"));
    }
    match list_in(client, ns).await {
        Err(kube::Error::Api(s)) if s.code == 403 && ns.is_none() => {
            Ok(list_in(client, Some(client.default_namespace())).await?)
        }
        other => Ok(other?),
    }
}

async fn app_pods(client: &Client, ns: &str, name: &str) -> Result<Vec<Pod>> {
    let lp = ListParams::default().labels(&format!("{LABEL_APP}={name},{LABEL_MANAGED}=true"));
    Ok(api::<Pod>(client, ns).list(&lp).await?.items)
}

/// The app's pods, for the log and terminal panels.
pub async fn pods(client: &Client, ns: &str, name: &str) -> Result<Vec<Pod>> {
    owned_workload(client, ns, name).await?;
    app_pods(client, ns, name).await
}

/// Whether an event's object is the app's workload, pod, claim or ReplicaSet.
fn event_belongs(kind: &str, object: &str, app: &str, pods: &BTreeSet<String>) -> bool {
    match kind {
        "Deployment" | "StatefulSet" | "Service" => object == app,
        "Pod" => pods.contains(object),
        "PersistentVolumeClaim" => object
            .strip_prefix(&format!("data-{app}-"))
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())),
        "ReplicaSet" => object
            .strip_prefix(&format!("{app}-"))
            .is_some_and(|h| !h.is_empty() && !h.contains('-')),
        _ => false,
    }
}

/// When an event was last seen, as `YYYY-MM-DDTHH:MM:SS[.f]Z`. Newer events
/// (the scheduler's, for one) set only `eventTime`.
pub fn event_seen(e: &Event) -> Option<String> {
    e.last_timestamp
        .as_ref()
        .map(|t| t.0.to_string())
        .or_else(|| e.event_time.as_ref().map(|t| t.0.to_string()))
}

pub async fn events(client: &Client, ns: &str, name: &str) -> Result<Vec<Event>> {
    owned_workload(client, ns, name).await?;
    let pods: BTreeSet<String> = app_pods(client, ns, name)
        .await?
        .into_iter()
        .filter_map(|p| p.metadata.name)
        .collect();
    let mut events: Vec<Event> = api::<Event>(client, ns)
        .list(&ListParams::default())
        .await?
        .items
        .into_iter()
        .filter(|e| {
            event_belongs(
                e.involved_object.kind.as_deref().unwrap_or_default(),
                e.involved_object.name.as_deref().unwrap_or_default(),
                name,
                &pods,
            )
        })
        .collect();
    events.sort_by_key(event_seen);
    Ok(events)
}

// ── Operate ─────────────────────────────────────────────────────────

async fn apply_replicas(
    client: &Client,
    ns: &str,
    name: &str,
    mut w: Workload,
    replicas: i32,
    action: undo::Action,
) -> Result<i32> {
    let template = template_of(w.meta());
    check_replicas(template, replicas)?;
    if matches!(w, Workload::StatefulSet(_)) && replicas > w.replicas() {
        check_claims(client, ns, name, template, replicas).await?;
    }
    let current = w.replicas();
    let before = w.clone();
    if replicas == 0 && current > 0 {
        w.meta_mut()
            .annotations
            .get_or_insert_with(Default::default)
            .insert(ANNOTATION_REPLICAS.into(), current.to_string());
    }
    w.set_replicas(replicas);
    undo::record(&before, &mut w, action);
    replace(client, ns, name, &w).await?;
    Ok(replicas)
}

pub async fn scale(client: &Client, ns: &str, name: &str, replicas: i32) -> Result<i32> {
    let w = owned_workload(client, ns, name).await?;
    apply_replicas(client, ns, name, w, replicas, undo::Action::Scale).await
}

pub async fn stop(client: &Client, ns: &str, name: &str) -> Result<i32> {
    let w = owned_workload(client, ns, name).await?;
    apply_replicas(client, ns, name, w, 0, undo::Action::Stop).await
}

pub async fn start(client: &Client, ns: &str, name: &str) -> Result<i32> {
    let w = owned_workload(client, ns, name).await?;
    if w.replicas() > 0 {
        return Ok(w.replicas());
    }
    let n = w
        .meta()
        .annotations
        .as_ref()
        .and_then(|a| a.get(ANNOTATION_REPLICAS))
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
        .clamp(1, template_of(w.meta()).max_replicas());
    apply_replicas(client, ns, name, w, n, undo::Action::Start).await
}

/// Same effect as `kubectl rollout restart`.
pub async fn restart(client: &Client, ns: &str, name: &str) -> Result<()> {
    let mut w = owned_workload(client, ns, name).await?;
    if let Some(t) = w.template_mut() {
        t.metadata
            .get_or_insert_with(Default::default)
            .annotations
            .get_or_insert_with(Default::default)
            .insert(ANNOTATION_RESTARTED.into(), chrono::Utc::now().to_rfc3339());
    }
    replace(client, ns, name, &w).await
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditApp {
    #[serde(default)]
    pub image: Option<String>,
    /// Replaces the literal variables; Secret-backed ones are kept.
    #[serde(default)]
    pub env: Option<Vec<EnvEntry>>,
}

pub async fn edit(client: &Client, ns: &str, name: &str, change: EditApp) -> Result<()> {
    let image = change.image.map(|i| i.trim().to_string());
    if let Some(i) = &image {
        check_image(i)?;
    }
    if let Some(env) = &change.env {
        check_env(env)?;
    }
    let mut w = owned_workload(client, ns, name).await?;
    let before = w.clone();
    let container = w
        .template_mut()
        .and_then(|t| t.spec.as_mut())
        .and_then(|s| s.containers.first_mut())
        .ok_or_else(|| AppError::conflict("the app has no container"))?;
    if let Some(i) = image {
        container.image = Some(i);
    }
    if let Some(env) = change.env {
        let mut next: Vec<k8s_openapi::api::core::v1::EnvVar> = env
            .into_iter()
            .map(|e| k8s_openapi::api::core::v1::EnvVar {
                name: e.name,
                value: Some(e.value),
                value_from: None,
            })
            .collect();
        let kept: Vec<_> = container
            .env
            .take()
            .unwrap_or_default()
            .into_iter()
            .filter(|e| e.value_from.is_some() || RESERVED_ENV.contains(&e.name.as_str()))
            .filter(|k| !next.iter().any(|n| n.name == k.name))
            .collect();
        next.extend(kept);
        container.env = Some(next);
    }
    undo::record(&before, &mut w, undo::Action::Edit);
    replace(client, ns, name, &w).await
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum ExposeType {
    ClusterIP,
    NodePort,
}

pub async fn expose(
    client: &Client,
    ns: &str,
    name: &str,
    kind: ExposeType,
) -> Result<Option<i32>> {
    let w = owned_workload(client, ns, name).await?;
    let type_ = match kind {
        ExposeType::ClusterIP => "ClusterIP",
        ExposeType::NodePort => "NodePort",
    };
    let services = api::<Service>(client, ns);
    let Some(mut svc) = services.get_opt(name).await? else {
        let port = w
            .template()
            .and_then(|t| t.spec.as_ref())
            .and_then(|s| s.containers.first())
            .and_then(|c| c.ports.as_ref())
            .and_then(|p| p.first())
            .map(|p| p.container_port)
            .ok_or_else(|| AppError::conflict("the app declares no port"))?;
        let metadata = ObjectMeta {
            name: Some(name.to_string()),
            namespace: Some(ns.to_string()),
            labels: Some(app_labels(name, template_of(w.meta()))),
            ..Default::default()
        };
        let mut svc = selector_service(metadata, selector(name), port);
        if let Some(s) = svc.spec.as_mut() {
            s.type_ = Some(type_.into());
        }
        let made = services.create(&PostParams::default(), &svc).await?;
        return Ok(node_port(&made));
    };
    if !is_owned(&svc.metadata, name) {
        return Err(AppError::not_managed("Service", name));
    }
    if let Some(s) = svc.spec.as_mut() {
        s.type_ = Some(type_.into());
        if kind == ExposeType::ClusterIP {
            s.external_traffic_policy = None;
            for p in s.ports.iter_mut().flatten() {
                p.node_port = None;
            }
        }
    }
    let made = services.replace(name, &PostParams::default(), &svc).await?;
    Ok(node_port(&made))
}

fn node_port(s: &Service) -> Option<i32> {
    s.spec.as_ref()?.ports.as_ref()?.first()?.node_port
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Volumes {
    /// Keeps the claims and the password Secret, so the same name picks them up again.
    Keep,
    Delete,
}

#[derive(Debug, Serialize, Default)]
pub struct Deleted {
    pub deleted: Vec<String>,
    pub kept: Vec<String>,
}

pub async fn delete(client: &Client, ns: &str, name: &str, volumes: Volumes) -> Result<Deleted> {
    let w = owned_workload(client, ns, name).await?;
    let dp = DeleteParams::default();
    let mut out = Deleted::default();

    // Read everything to be removed before removing anything.
    let claims_api = api::<PersistentVolumeClaim>(client, ns);
    let lp = ListParams::default().labels(&format!("{LABEL_APP}={name},{LABEL_MANAGED}=true"));
    let claims: Vec<String> = claims_api
        .list(&lp)
        .await?
        .items
        .into_iter()
        .filter(|c| is_owned(&c.metadata, name))
        .filter_map(|c| c.metadata.name)
        .collect();
    let secret = if template_of(w.meta()).preset().password_env.is_some() {
        let sname = secret_name(name);
        secret_meta(client, ns, &sname)
            .await?
            .filter(|m| is_owned(m, name))
            .map(|_| sname)
    } else {
        None
    };
    let services = api::<Service>(client, ns);
    let service = services
        .get_opt(name)
        .await?
        .filter(|s| is_owned(&s.metadata, name));

    // The workload goes last: while it exists the app stays listed, so a
    // half-finished delete can be retried.
    if service.is_some() {
        services.delete(name, &dp).await?;
        out.deleted.push(format!("Service/{name}"));
    }
    match volumes {
        Volumes::Delete => {
            for c in claims {
                claims_api.delete(&c, &dp).await?;
                out.deleted.push(format!("PersistentVolumeClaim/{c}"));
            }
            if let Some(s) = secret {
                api::<Secret>(client, ns).delete(&s, &dp).await?;
                out.deleted.push(format!("Secret/{s}"));
            }
        }
        Volumes::Keep => {
            out.kept
                .extend(claims.iter().map(|c| format!("PersistentVolumeClaim/{c}")));
            out.kept.extend(secret.map(|s| format!("Secret/{s}")));
        }
    }
    match w {
        Workload::Deployment(_) => {
            api::<Deployment>(client, ns).delete(name, &dp).await?;
        }
        Workload::StatefulSet(_) => {
            api::<StatefulSet>(client, ns).delete(name, &dp).await?;
        }
    }
    out.deleted.push(format!("{}/{name}", w.kind()));
    Ok(out)
}

#[cfg(all(test, feature = "web"))]
#[path = "apps_tests.rs"]
mod tests;
