// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! One-level undo for scale, stop, start and edit.
//!
//! The values from before the change are kept in an annotation on the workload,
//! written in the same request as the change. Undo is offered only while the
//! replica count and pod template are still exactly what that change left.
//!
//! Values that look like secrets are never written to the annotation; an edit
//! that changes one says so, and undo leaves it alone. Delete and restart are
//! not undoable.

use k8s_openapi::api::core::v1::{Container, EnvVar, PodTemplateSpec};
use kube::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::*;

pub(super) const ANNOTATION_UNDO: &str = "zorvia.io/undo";
/// Larger records are not kept (all annotations together are limited to 256 KiB).
const MAX_RECORD: usize = 32 * 1024;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Scale,
    Stop,
    Start,
    Edit,
}

#[derive(Debug, Serialize, Deserialize)]
struct Record {
    id: String,
    action: Action,
    /// Fingerprint of the workload as the change left it.
    after: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    replicas: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    env: Option<EnvUndo>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct EnvUndo {
    /// Previous definitions of changed or removed variables.
    restore: Vec<EnvVar>,
    /// Names the change added.
    remove: Vec<String>,
    /// Previous order, names only.
    order: Vec<String>,
    /// Changed variables whose old value looked secret and was not saved.
    unsaved: Vec<String>,
}

/// What the page shows before undoing.
#[derive(Debug, Serialize)]
pub struct UndoInfo {
    pub id: String,
    pub action: Action,
    pub restores: Vec<String>,
    pub keeps: Vec<String>,
}

/// Errs towards "secret": a false positive only means that value is not restored.
pub(super) fn looks_secret(var: &EnvVar) -> bool {
    // A reference names where a value lives; it is not the value.
    let Some(value) = var.value.as_deref().filter(|v| !v.is_empty()) else {
        return false;
    };
    let name = var.name.to_ascii_uppercase();
    [
        "PASS",
        "PWD",
        "SECRET",
        "TOKEN",
        "KEY",
        "CRED",
        "AUTH",
        "DSN",
        "CONNECTION",
        "COOKIE",
        "SALT",
        "PRIVATE",
    ]
    .iter()
    .any(|word| name.contains(word))
        || value.contains("-----BEGIN")
        || value
            .split_once("://")
            .is_some_and(|(_, rest)| rest.contains('@'))
}

fn container(w: &Workload) -> Option<&Container> {
    w.template()?.spec.as_ref()?.containers.first()
}

fn env_of(w: &Workload) -> Vec<EnvVar> {
    container(w).and_then(|c| c.env.clone()).unwrap_or_default()
}

/// Hash of everything undo could overwrite or that would roll the pods.
fn fingerprint(w: &Workload) -> String {
    let mut template: Option<PodTemplateSpec> = w.template().cloned();
    // The API server drops empty strings and lists; compare without them.
    for c in template
        .iter_mut()
        .filter_map(|t| t.spec.as_mut())
        .flat_map(|s| s.containers.iter_mut())
    {
        for e in c.env.iter_mut().flatten() {
            e.value = e.value.take().filter(|v| !v.is_empty());
        }
        c.env = c.env.take().filter(|e| !e.is_empty());
    }
    let text = serde_json::to_string(&(w.replicas(), template)).unwrap_or_default();
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn same_var(a: &EnvVar, b: &EnvVar) -> bool {
    a.value.as_deref().unwrap_or_default() == b.value.as_deref().unwrap_or_default()
        && a.value_from == b.value_from
}

fn env_diff(before: &[EnvVar], after: &[EnvVar]) -> Option<EnvUndo> {
    let mut undo = EnvUndo {
        order: before.iter().map(|e| e.name.clone()).collect(),
        ..Default::default()
    };
    for old in before {
        if after.iter().any(|n| n.name == old.name && same_var(old, n)) {
            continue;
        }
        if looks_secret(old) {
            undo.unsaved.push(old.name.clone());
        } else {
            undo.restore.push(old.clone());
        }
    }
    undo.remove = after
        .iter()
        .filter(|n| !before.iter().any(|o| o.name == n.name))
        .map(|n| n.name.clone())
        .collect();
    let changed = !(undo.restore.is_empty() && undo.remove.is_empty() && undo.unsaved.is_empty());
    changed.then_some(undo)
}

/// Notes on `after`, the object about to be written, how to get back to `before`.
/// A change that alters nothing leaves the earlier note in place.
pub(super) fn record(before: &Workload, after: &mut Workload, action: Action) {
    let replicas = (before.replicas() != after.replicas()).then(|| before.replicas());
    let old_image = container(before).and_then(|c| c.image.clone());
    let image = old_image.filter(|i| container(after).and_then(|c| c.image.as_ref()) != Some(i));
    let env = env_diff(&env_of(before), &env_of(after));
    if replicas.is_none() && image.is_none() && env.is_none() {
        return;
    }
    let restorable = replicas.is_some()
        || image.is_some()
        || env
            .as_ref()
            .is_some_and(|e| !(e.restore.is_empty() && e.remove.is_empty()));
    let record = Record {
        id: uuid::Uuid::new_v4().to_string(),
        action,
        after: fingerprint(after),
        replicas,
        image,
        env,
    };
    let text = restorable
        .then(|| serde_json::to_string(&record).ok())
        .flatten()
        .filter(|t| t.len() <= MAX_RECORD);
    let annotations = after
        .meta_mut()
        .annotations
        .get_or_insert_with(Default::default);
    match text {
        Some(t) => {
            annotations.insert(ANNOTATION_UNDO.into(), t);
        }
        None => {
            annotations.remove(ANNOTATION_UNDO);
        }
    }
}

fn stored(w: &Workload) -> Option<Record> {
    let text = w.meta().annotations.as_ref()?.get(ANNOTATION_UNDO)?;
    serde_json::from_str(text).ok()
}

fn describe(w: &Workload, r: Record) -> UndoInfo {
    let mut restores = Vec::new();
    let mut keeps = Vec::new();
    if let Some(n) = r.replicas {
        restores.push(format!("Replicas: {} back to {n}", w.replicas()));
    }
    if let Some(i) = &r.image {
        let now = container(w)
            .and_then(|c| c.image.clone())
            .unwrap_or_default();
        restores.push(format!("Image: {now} back to {i}"));
    }
    if let Some(env) = r.env {
        for e in env.restore {
            restores.push(match (&e.value_from, &e.value) {
                (Some(_), _) => format!("Variable {}: back to its reference", e.name),
                (None, v) => format!(
                    "Variable {}: back to \"{}\"",
                    e.name,
                    v.as_deref().unwrap_or_default()
                ),
            });
        }
        for name in env.remove {
            restores.push(format!("Variable {name}: removed again"));
        }
        for name in env.unsaved {
            keeps.push(format!(
                "Variable {name} stays as it is now: it looks secret, so its old value was not saved"
            ));
        }
    }
    UndoInfo {
        id: r.id,
        action: r.action,
        restores,
        keeps,
    }
}

/// The undo on offer, if the workload is still as that change left it.
pub(super) fn info(w: &Workload) -> Option<UndoInfo> {
    let r = stored(w)?;
    (r.after == fingerprint(w)).then(|| describe(w, r))
}

/// Puts back what change `id` replaced, and forgets the note.
pub async fn undo(client: &Client, ns: &str, name: &str, id: &str) -> Result<Action> {
    let mut w = owned_workload(client, ns, name).await?;
    let record = stored(&w)
        .ok_or_else(|| AppError::conflict(format!("there is nothing to undo for {name}")))?;
    if record.id != id {
        return Err(AppError::conflict(format!(
            "{name} has a newer change than the one shown; nothing was undone. Refresh and try again"
        )));
    }
    if record.after != fingerprint(&w) {
        return Err(AppError::conflict(format!(
            "{name} has changed since that action (restart, another edit or an outside tool), \
             so undo would overwrite the newer change; nothing was done"
        )));
    }
    if let Some(n) = record.replicas {
        let template = template_of(w.meta());
        check_replicas(template, n)?;
        let current = w.replicas();
        if matches!(w, Workload::StatefulSet(_)) && n > current {
            check_claims(client, ns, name, template, n).await?;
        }
        if n == 0 && current > 0 {
            w.meta_mut()
                .annotations
                .get_or_insert_with(Default::default)
                .insert(ANNOTATION_REPLICAS.into(), current.to_string());
        }
        w.set_replicas(n);
    }
    if record.image.is_some() || record.env.is_some() {
        let c = w
            .template_mut()
            .and_then(|t| t.spec.as_mut())
            .and_then(|s| s.containers.first_mut())
            .ok_or_else(|| AppError::conflict("the app has no container"))?;
        if let Some(i) = record.image {
            c.image = Some(i);
        }
        if let Some(env) = record.env {
            let mut next = c.env.take().unwrap_or_default();
            next.retain(|e| !env.remove.contains(&e.name));
            for old in env.restore {
                match next.iter_mut().find(|e| e.name == old.name) {
                    Some(e) => *e = old,
                    None => next.push(old),
                }
            }
            next.sort_by_key(|e| {
                env.order
                    .iter()
                    .position(|n| *n == e.name)
                    .unwrap_or(usize::MAX)
            });
            c.env = Some(next);
        }
    }
    if let Some(a) = w.meta_mut().annotations.as_mut() {
        a.remove(ANNOTATION_UNDO);
    }
    replace(client, ns, name, &w).await?;
    Ok(record.action)
}
