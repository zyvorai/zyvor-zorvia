// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Zyvor add-ons: other Zyvor products an admin can install into this cluster.
//!
//! The manifests are rendered from each product's Helm chart at a pinned release
//! (`scripts/render-addons.sh`) and embedded here, so nothing is downloaded and
//! no `helm` runs. Each add-on lives in a fixed namespace.
//!
//! Every object is applied (server-side) with `zorvia.io/managed=true` and
//! `zorvia.io/addon=<id>`. An existing object without both labels is never
//! touched: install refuses before changing anything, and uninstall leaves it.
//! CustomResourceDefinitions and the namespaces are never removed.
//!
//! Off unless `ZORVIA_ADDONS_ENABLED` is set (chart value `addons.enabled`,
//! which also grants the permissions this needs).

use kube::api::{Api, DeleteParams, ListParams, Patch, PatchParams, Preconditions};
use kube::core::{ApiResource, DynamicObject, GroupVersionKind};
use kube::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::apps::AppError;
use crate::kube::expose::LABEL_MANAGED;

pub const LABEL_ADDON: &str = "zorvia.io/addon";
const FIELD_MANAGER: &str = "zorvia-addons";
const GATEWAY_API: &str = "gateway.networking.k8s.io";

pub struct Addon {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub version: &'static str,
    pub namespace: &'static str,
    manifest: &'static str,
    /// Generated at install time: (Secret name, [(key, length)]).
    secret: (&'static str, &'static [(&'static str, usize)]),
    after_install: &'static str,
    on_uninstall: &'static str,
}

pub static CATALOG: [Addon; 2] = [
    Addon {
        id: "netra",
        name: "Netra",
        description: "eBPF network observability and enforcement, with an agent on every node.",
        version: "0.35.0",
        namespace: "netra-system",
        manifest: include_str!("addons/manifests/netra.yaml"),
        secret: ("netra-auth", &[("api-key", 16), ("agent-key", 64)]),
        after_install: "Sign in as admin. The password is the api-key in Secret netra-auth: kubectl -n netra-system get secret netra-auth -o jsonpath='{.data.api-key}' | base64 -d. The console is Service netra, port 30870 (HTTPS, self-signed).",
        on_uninstall: "Netra's state volume (flow history, rules, audit log) and its generated keys are deleted. eBPF state already pinned on the nodes may remain until they restart.",
    },
    Addon {
        id: "setura-gateway",
        name: "Setura Gateway",
        description: "Gateway API controller and data plane (one binary, no Envoy).",
        version: "0.10.0",
        namespace: "setura-system",
        manifest: include_str!("addons/manifests/setura-gateway.yaml"),
        secret: ("setura-gateway-admin", &[("token", 40)]),
        after_install: "Create a Gateway with gatewayClassName setura. The Service setura-gateway in setura-system is ClusterIP; change its type to expose it.",
        on_uninstall: "Gateways using the setura class stop being served. Your Gateways, routes and the Gateway API CRDs stay.",
    },
];

/// Whether the operator turned add-ons on (`addons.enabled`).
pub fn enabled() -> bool {
    enabled_value(std::env::var("ZORVIA_ADDONS_ENABLED").ok().as_deref())
}

fn enabled_value(v: Option<&str>) -> bool {
    matches!(
        v.map(|v| v.trim().to_ascii_lowercase()).as_deref(),
        Some("1" | "true" | "yes")
    )
}

fn error(status: u16, code: &'static str, message: impl Into<String>) -> AppError {
    AppError {
        status,
        code,
        message: message.into(),
    }
}

pub fn disabled_error() -> AppError {
    error(
        403,
        "ADDONS_DISABLED",
        "Zyvor add-ons are turned off. Set the Helm value addons.enabled=true to turn them on.",
    )
}

pub fn find(id: &str) -> Result<&'static Addon, AppError> {
    CATALOG
        .iter()
        .find(|a| a.id == id)
        .ok_or_else(|| error(404, "NOT_FOUND", "no such add-on"))
}

/// (plural, namespaced) of every kind an add-on may contain.
fn kind_info(kind: &str) -> Option<(&'static str, bool)> {
    Some(match kind {
        "ServiceAccount" => ("serviceaccounts", true),
        "Secret" => ("secrets", true),
        "Service" => ("services", true),
        "PersistentVolumeClaim" => ("persistentvolumeclaims", true),
        "Deployment" => ("deployments", true),
        "DaemonSet" => ("daemonsets", true),
        "Role" => ("roles", true),
        "RoleBinding" => ("rolebindings", true),
        "ClusterRole" => ("clusterroles", false),
        "ClusterRoleBinding" => ("clusterrolebindings", false),
        "GatewayClass" => ("gatewayclasses", false),
        _ => return None,
    })
}

/// What has to exist before what; uninstall runs backwards.
fn apply_order(kind: &str) -> u8 {
    match kind {
        "ServiceAccount" | "Secret" | "PersistentVolumeClaim" => 0,
        "ClusterRole" | "Role" => 1,
        "ClusterRoleBinding" | "RoleBinding" => 2,
        "Service" => 3,
        "Deployment" | "DaemonSet" => 4,
        _ => 5,
    }
}

#[derive(Debug, Clone)]
struct Object {
    kind: String,
    name: String,
    namespace: Option<&'static str>,
    resource: ApiResource,
    body: Value,
}

impl Object {
    fn api(&self, client: &Client) -> Api<DynamicObject> {
        match self.namespace {
            Some(ns) => Api::namespaced_with(client.clone(), ns, &self.resource),
            None => Api::all_with(client.clone(), &self.resource),
        }
    }

    fn label(&self) -> String {
        match self.namespace {
            Some(ns) => format!("{} {ns}/{}", self.kind, self.name),
            None => format!("{} {}", self.kind, self.name),
        }
    }
}

fn object(addon: &Addon, mut body: Value) -> Result<Object, AppError> {
    let bad = |m: String| error(500, "BAD_MANIFEST", m);
    let text = |v: &Value| v.as_str().map(str::to_owned);
    let kind = text(&body["kind"]).ok_or_else(|| bad("object without kind".into()))?;
    let name = text(&body["metadata"]["name"]).ok_or_else(|| bad(format!("{kind} unnamed")))?;
    let api_version = text(&body["apiVersion"]).unwrap_or_default();
    let (plural, namespaced) =
        kind_info(&kind).ok_or_else(|| bad(format!("unexpected kind {kind}")))?;
    let (group, version) = api_version
        .split_once('/')
        .unwrap_or(("", api_version.as_str()));
    let resource =
        ApiResource::from_gvk_with_plural(&GroupVersionKind::gvk(group, version, &kind), plural);
    let namespace = namespaced.then_some(addon.namespace);
    if let Some(ns) = body["metadata"]["namespace"].as_str() {
        if Some(ns) != namespace {
            return Err(bad(format!("{kind} {name} is in namespace {ns}")));
        }
    }
    if let Some(ns) = namespace {
        body["metadata"]["namespace"] = ns.into();
    }
    let labels = &mut body["metadata"]["labels"];
    if !labels.is_object() {
        *labels = json!({});
    }
    labels[LABEL_MANAGED] = "true".into();
    labels[LABEL_ADDON] = addon.id.into();
    Ok(Object {
        kind,
        name,
        namespace,
        resource,
        body,
    })
}

fn random(len: usize) -> String {
    use rand::distr::{Alphanumeric, SampleString};
    Alphanumeric.sample_string(&mut rand::rng(), len)
}

/// Everything one add-on consists of, in apply order. Secret values are new on
/// every call; an existing Secret is never rewritten.
fn objects(addon: &Addon) -> Result<Vec<Object>, AppError> {
    let mut out = Vec::new();
    for doc in serde_yaml::Deserializer::from_str(addon.manifest) {
        let value = Value::deserialize(doc)
            .map_err(|e| error(500, "BAD_MANIFEST", format!("{}: {e}", addon.id)))?;
        if !value.is_null() {
            out.push(object(addon, value)?);
        }
    }
    let (name, keys) = addon.secret;
    let data: serde_json::Map<String, Value> = keys
        .iter()
        .map(|(k, len)| ((*k).to_string(), Value::String(random(*len))))
        .collect();
    out.push(object(
        addon,
        json!({
            "apiVersion": "v1",
            "kind": "Secret",
            "metadata": { "name": name },
            "type": "Opaque",
            "stringData": data,
        }),
    )?);
    out.sort_by_key(|o| apply_order(&o.kind));
    Ok(out)
}

fn owned(existing: &DynamicObject, addon: &Addon) -> bool {
    existing.metadata.labels.as_ref().is_some_and(|l| {
        l.get(LABEL_MANAGED).map(String::as_str) == Some("true")
            && l.get(LABEL_ADDON).map(String::as_str) == Some(addon.id)
    })
}

// ── What installing means ───────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct Info {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub version: &'static str,
    pub namespace: &'static str,
    /// Objects that install creates.
    pub creates: Vec<String>,
    /// What an admin should know before agreeing.
    pub warnings: Vec<String>,
    pub after_install: &'static str,
    pub on_uninstall: &'static str,
}

fn strings(v: &Value) -> Vec<&str> {
    v.as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// Read out of the manifests themselves, so the confirmation cannot drift.
fn warnings(objects: &[Object]) -> Vec<String> {
    let mut out = Vec::new();
    for o in objects {
        let pod = &o.body["spec"]["template"]["spec"];
        if pod.is_object() {
            let containers = ["initContainers", "containers"]
                .iter()
                .filter_map(|k| pod[*k].as_array())
                .flatten();
            let mut privileged = false;
            let mut root = false;
            for c in containers {
                privileged |= c["securityContext"]["privileged"] == true;
                root |= c["securityContext"]["runAsUser"] == 0;
            }
            if privileged {
                let nodes = if o.kind == "DaemonSet" {
                    " on every node"
                } else {
                    ""
                };
                out.push(format!("Privileged pods{nodes} ({} {}).", o.kind, o.name));
            }
            let mut host = Vec::new();
            if pod["hostNetwork"] == true {
                host.push("host network".to_string());
            }
            if pod["hostPID"] == true {
                host.push("host processes".to_string());
            }
            let paths: Vec<&str> = pod["volumes"]
                .as_array()
                .map(|v| {
                    v.iter()
                        .filter_map(|v| v["hostPath"]["path"].as_str())
                        .collect()
                })
                .unwrap_or_default();
            if !paths.is_empty() {
                host.push(format!("host paths {}", paths.join(", ")));
            }
            if !host.is_empty() {
                out.push(format!("Host access ({}): {}.", o.name, host.join("; ")));
            }
            if root && !privileged {
                out.push(format!("A container of {} runs as root.", o.name));
            }
        }
        if o.kind == "ClusterRole" {
            let rules = o.body["rules"].as_array().cloned().unwrap_or_default();
            let secrets = rules
                .iter()
                .any(|r| strings(&r["resources"]).contains(&"secrets"));
            let extra = if secrets {
                ", including reading every Secret in the cluster"
            } else {
                ""
            };
            out.push(format!("A cluster-wide role ({}){extra}.", o.name));
        }
    }
    out
}

pub fn info(addon: &Addon) -> Result<Info, AppError> {
    let objects = objects(addon)?;
    Ok(Info {
        id: addon.id,
        name: addon.name,
        description: addon.description,
        version: addon.version,
        namespace: addon.namespace,
        creates: objects.iter().map(Object::label).collect(),
        warnings: warnings(&objects),
        after_install: addon.after_install,
        on_uninstall: addon.on_uninstall,
    })
}

// ── Status ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    NotInstalled,
    Installed,
    /// Some of it is there; installing again completes it.
    Partial,
    /// Something of the same name exists that Zorvia did not create.
    Conflict,
    /// Not looked at: add-ons are off, or the cluster could not be read.
    Unknown,
}

#[derive(Debug, Serialize)]
pub struct Component {
    pub kind: String,
    pub name: String,
    pub ready: i64,
    pub desired: i64,
}

#[derive(Debug, Serialize)]
pub struct Status {
    pub state: State,
    pub ready: bool,
    pub components: Vec<Component>,
    pub detail: Option<String>,
}

impl Status {
    pub fn unknown(detail: Option<String>) -> Self {
        Self {
            state: State::Unknown,
            ready: false,
            components: Vec::new(),
            detail,
        }
    }
}

fn state_of(total: usize, ours: usize, foreign: usize) -> State {
    if foreign > 0 {
        State::Conflict
    } else if ours == 0 {
        State::NotInstalled
    } else if ours == total {
        State::Installed
    } else {
        State::Partial
    }
}

/// (ready, desired) pods of a Deployment or DaemonSet.
fn component(o: &Object, live: &DynamicObject) -> Option<Component> {
    let number = |v: &Value| v.as_i64().unwrap_or(0);
    let status = &live.data["status"];
    let (ready, desired) = match o.kind.as_str() {
        "Deployment" => (
            number(&status["readyReplicas"]),
            live.data["spec"]["replicas"].as_i64().unwrap_or(1),
        ),
        "DaemonSet" => (
            number(&status["numberReady"]),
            number(&status["desiredNumberScheduled"]),
        ),
        _ => return None,
    };
    Some(Component {
        kind: o.kind.clone(),
        name: o.name.clone(),
        ready,
        desired,
    })
}

fn all_ready(components: &[Component]) -> bool {
    !components.is_empty()
        && components
            .iter()
            .all(|c| c.desired > 0 && c.ready >= c.desired)
}

/// A node agent installed somewhere else would run next to this one, on the
/// same nodes, over the same eBPF state.
async fn agents_elsewhere(client: &Client, objects: &[Object]) -> Result<Vec<String>, AppError> {
    let mut found = Vec::new();
    for o in objects.iter().filter(|o| o.kind == "DaemonSet") {
        let lp = ListParams::default().fields(&format!("metadata.name={}", o.name));
        let all: Api<DynamicObject> = Api::all_with(client.clone(), &o.resource);
        for d in all.list(&lp).await?.items {
            if d.metadata.namespace.as_deref() != o.namespace {
                let ns = d.metadata.namespace.unwrap_or_default();
                found.push(format!("DaemonSet {ns}/{}", o.name));
            }
        }
    }
    Ok(found)
}

fn conflict_message(addon: &Addon, foreign: &[String]) -> String {
    format!(
        "{} already exists and was not installed by Zorvia (for example by Helm): {}. Nothing was changed. Remove it first, or keep managing it where it came from.",
        addon.name,
        foreign.join(", ")
    )
}

fn removing_message(objects: &[String]) -> String {
    format!("Still being removed: {}.", objects.join(", "))
}

pub async fn status(client: &Client, addon: &Addon) -> Result<Status, AppError> {
    let objects = objects(addon)?;
    let mut foreign = agents_elsewhere(client, &objects).await?;
    let mut ours = 0;
    let mut removing = Vec::new();
    let mut components = Vec::new();
    for o in &objects {
        match o.api(client).get_opt(&o.name).await? {
            Some(live) if owned(&live, addon) => {
                ours += 1;
                if live.metadata.deletion_timestamp.is_some() {
                    removing.push(o.label());
                } else {
                    components.extend(component(o, &live));
                }
            }
            Some(_) => foreign.push(o.label()),
            None => {}
        }
    }
    let mut state = state_of(objects.len(), ours, foreign.len());
    if state == State::Installed && !removing.is_empty() {
        state = State::Partial;
    }
    let detail = if !foreign.is_empty() {
        Some(conflict_message(addon, &foreign))
    } else {
        (!removing.is_empty()).then(|| removing_message(&removing))
    };
    Ok(Status {
        ready: state == State::Installed && all_ready(&components),
        detail,
        state,
        components,
    })
}

// ── Install and uninstall ───────────────────────────────────────────

/// The Setura controller works on Gateway API objects; Zorvia does not install
/// those CRDs.
async fn require_crds(client: &Client, objects: &[Object]) -> Result<(), AppError> {
    if !objects.iter().any(|o| o.resource.group == GATEWAY_API) {
        return Ok(());
    }
    let served = match client
        .list_api_group_resources(&format!("{GATEWAY_API}/v1"))
        .await
    {
        Ok(list) => list.resources.into_iter().map(|r| r.name).collect(),
        Err(kube::Error::Api(s)) if s.code == 404 => Vec::new(),
        Err(e) => return Err(e.into()),
    };
    if ["gatewayclasses", "gateways", "httproutes"]
        .iter()
        .all(|n| served.iter().any(|s| s == n))
    {
        return Ok(());
    }
    Err(error(
        409,
        "MISSING_CRDS",
        "The Gateway API CRDs are not installed. Install them first: kubectl apply --server-side -f https://github.com/kubernetes-sigs/gateway-api/releases/download/v1.7.0/standard-install.yaml",
    ))
}

async fn require_namespace(client: &Client, namespace: &str) -> Result<(), AppError> {
    let api: Api<k8s_openapi::api::core::v1::Namespace> = Api::all(client.clone());
    if api.get_opt(namespace).await?.is_some() {
        return Ok(());
    }
    Err(error(
        409,
        "NOT_PREPARED",
        format!("Namespace {namespace} does not exist. It is created with the add-on permissions (Helm value addons.enabled=true)."),
    ))
}

#[derive(Debug, Serialize)]
pub struct Installed {
    pub applied: Vec<String>,
}

/// Creates or completes an add-on. Everything is checked before anything is
/// written.
pub async fn install(client: &Client, addon: &Addon) -> Result<Installed, AppError> {
    let objects = objects(addon)?;
    require_crds(client, &objects).await?;
    require_namespace(client, addon.namespace).await?;

    let mut foreign = agents_elsewhere(client, &objects).await?;
    let mut present = Vec::with_capacity(objects.len());
    let mut removing = Vec::new();
    for o in &objects {
        let live = o.api(client).get_opt(&o.name).await?;
        if live.as_ref().is_some_and(|l| !owned(l, addon)) {
            foreign.push(o.label());
        } else if live
            .as_ref()
            .is_some_and(|l| l.metadata.deletion_timestamp.is_some())
        {
            removing.push(o.label());
        }
        present.push(live.is_some());
    }
    if !foreign.is_empty() {
        return Err(error(409, "NOT_MANAGED", conflict_message(addon, &foreign)));
    }
    // Applying over an object that is going away would lose it again.
    if !removing.is_empty() {
        let message = format!("{} Try again when it is gone.", removing_message(&removing));
        return Err(error(409, "REMOVING", message));
    }

    let mut applied = Vec::new();
    for (o, present) in objects.iter().zip(present) {
        // Keys already handed out stay valid.
        if present && o.kind == "Secret" {
            continue;
        }
        let mut params = PatchParams::apply(FIELD_MANAGER);
        // Only ever forced over an object already checked to be ours.
        params.force = present;
        o.api(client)
            .patch(&o.name, &params, &Patch::Apply(&o.body))
            .await
            .map_err(|e| {
                let e = AppError::from(e);
                error(
                    e.status,
                    e.code,
                    format!(
                        "{}: {}. {} object(s) were applied before this; install again or uninstall.",
                        o.label(),
                        e.message,
                        applied.len()
                    ),
                )
            })?;
        applied.push(o.label());
    }
    Ok(Installed { applied })
}

#[derive(Debug, Default, Serialize)]
pub struct Removed {
    pub deleted: Vec<String>,
    /// Present but not labelled as this add-on's, so left alone.
    pub kept: Vec<String>,
}

/// Removes what [`install`] created, and nothing else.
pub async fn uninstall(client: &Client, addon: &Addon) -> Result<Removed, AppError> {
    let mut out = Removed::default();
    for o in objects(addon)?.iter().rev() {
        let api = o.api(client);
        let live = match api.get_opt(&o.name).await {
            Ok(live) => live,
            // The kind itself is gone (CRDs removed), so there is nothing to delete.
            Err(kube::Error::Api(s)) if s.code == 404 => None,
            Err(e) => return Err(e.into()),
        };
        let Some(live) = live else { continue };
        if !owned(&live, addon) {
            out.kept.push(o.label());
            continue;
        }
        let params = DeleteParams {
            preconditions: Some(Preconditions {
                uid: live.metadata.uid.clone(),
                resource_version: None,
            }),
            ..DeleteParams::background()
        };
        match api.delete(&o.name, &params).await {
            Ok(_) => out.deleted.push(o.label()),
            Err(kube::Error::Api(s)) if s.code == 404 => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "addons_tests.rs"]
mod tests;
