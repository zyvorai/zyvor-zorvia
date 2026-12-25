// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Apps that remove themselves.
//!
//! The expiry is a label (Unix seconds) on the workload. It is a label and not
//! an annotation because `kubectl rollout undo` copies old annotations back onto
//! a Deployment, which could revive an expiry someone had removed.
//!
//! The reaper deletes automatically, so it only ever removes less when in
//! doubt: the workload must carry both ownership labels and a well-formed expiry
//! in the past, every object is read before anything is written, and a failed
//! read leaves the app untouched. Volume claims are never deleted.

use chrono::{DateTime, Duration, SecondsFormat, Utc};
use k8s_openapi::api::apps::v1::{Deployment, StatefulSet};
use k8s_openapi::api::core::v1::{PersistentVolumeClaim, Secret, Service};
use kube::api::{Api, DeleteParams, ListParams, Preconditions};
use kube::Client;

use super::*;

pub const LABEL_EXPIRES: &str = "zorvia.io/expires-at";
/// Set by the reaper before it deletes anything, so "Keep" cannot half-succeed.
const ANNOTATION_REMOVING: &str = "zorvia.io/removing";
/// The lifetimes that can be chosen, in hours.
pub const KEEP_HOURS: [u32; 3] = [1, 2, 24];
/// No expiry this module wrote is older than this; smaller numbers are junk.
const EARLIEST: i64 = 1_700_000_000;

pub(super) fn check_hours(hours: u32) -> Result<()> {
    if !KEEP_HOURS.contains(&hours) {
        return Err(AppError::invalid("keep for 1, 2 or 24 hours"));
    }
    Ok(())
}

/// The expiry, only if the label is exactly a plausible Unix time.
pub(super) fn expires_at(meta: &ObjectMeta) -> Option<DateTime<Utc>> {
    let text = meta.labels.as_ref()?.get(LABEL_EXPIRES)?;
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let seconds: i64 = text.parse().ok().filter(|s| *s >= EARLIEST)?;
    DateTime::from_timestamp(seconds, 0)
}

pub(super) fn rfc3339(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub(super) fn set_label(meta: &mut ObjectMeta, at: DateTime<Utc>) {
    meta.labels
        .get_or_insert_with(Default::default)
        .insert(LABEL_EXPIRES.into(), at.timestamp().to_string());
}

/// Whether the reaper has started on this app.
pub(super) fn removing(meta: &ObjectMeta, now: DateTime<Utc>) -> bool {
    meta.annotations
        .as_ref()
        .is_some_and(|a| a.contains_key(ANNOTATION_REMOVING))
        && expires_at(meta).is_some_and(|at| at <= now)
}

/// `None` keeps the app forever; `Some(hours)` adds that long to its expiry.
/// A forever app cannot be given an expiry here.
pub async fn set_expiry(
    client: &Client,
    ns: &str,
    name: &str,
    hours: Option<u32>,
) -> Result<Option<String>> {
    if let Some(h) = hours {
        check_hours(h)?;
    }
    let mut w = owned_workload(client, ns, name).await?;
    let now = Utc::now();
    if removing(w.meta(), now) {
        return Err(AppError::conflict(format!(
            "{name} has expired and is already being removed"
        )));
    }
    let next = match hours {
        None => None,
        Some(h) => {
            let current = expires_at(w.meta())
                .ok_or_else(|| AppError::conflict(format!("{name} has no expiry to extend")))?;
            Some(current.max(now) + Duration::hours(h.into()))
        }
    };
    match next {
        Some(at) => set_label(w.meta_mut(), at),
        None => {
            if let Some(l) = w.meta_mut().labels.as_mut() {
                l.remove(LABEL_EXPIRES);
            }
        }
    }
    if let Some(a) = w.meta_mut().annotations.as_mut() {
        a.remove(ANNOTATION_REMOVING);
    }
    replace(client, ns, name, &w).await?;
    Ok(next.map(rfc3339))
}

#[derive(Debug)]
pub struct Reaped {
    pub namespace: String,
    pub name: String,
    pub outcome: Result<Deleted>,
}

fn expired(meta: &ObjectMeta, now: DateTime<Utc>) -> bool {
    meta.name.as_deref().is_some_and(|n| is_owned(meta, n))
        && expires_at(meta).is_some_and(|at| at <= now)
}

async fn candidates(
    client: &Client,
    ns: Option<&str>,
    now: DateTime<Utc>,
) -> std::result::Result<BTreeSet<(String, String)>, kube::Error> {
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
    let lp =
        ListParams::default().labels(&format!("{LABEL_MANAGED}=true,{LABEL_APP},{LABEL_EXPIRES}"));
    let deployments = scoped::<Deployment>(client, ns).list(&lp).await?.items;
    let sets = scoped::<StatefulSet>(client, ns).list(&lp).await?.items;
    Ok(deployments
        .iter()
        .map(|d| &d.metadata)
        .chain(sets.iter().map(|s| &s.metadata))
        // The selector is not trusted: every condition is checked again here.
        .filter(|m| expired(m, now))
        .filter_map(|m| Some((m.namespace.clone()?, m.name.clone()?)))
        .collect())
}

/// Removes every expired app. An error means nothing could be listed and
/// nothing was touched.
pub async fn reap(client: &Client, now: DateTime<Utc>) -> Result<Vec<Reaped>> {
    let found = match candidates(client, None, now).await {
        // A namespace-scoped install cannot list cluster-wide.
        Err(kube::Error::Api(s)) if s.code == 403 => {
            candidates(client, Some(client.default_namespace()), now).await?
        }
        other => other?,
    };
    let mut out = Vec::new();
    for (namespace, name) in found {
        let outcome = match reap_one(client, &namespace, &name, now).await {
            Ok(None) => continue,
            Ok(Some(d)) => Ok(d),
            Err(e) => {
                log::warn!("apps: expired app {namespace}/{name} not (fully) removed: {e}");
                Err(e)
            }
        };
        out.push(Reaped {
            namespace,
            name,
            outcome,
        });
    }
    Ok(out)
}

fn only(uid: Option<String>) -> DeleteParams {
    DeleteParams {
        preconditions: Some(Preconditions {
            uid,
            resource_version: None,
        }),
        ..Default::default()
    }
}

/// Already gone is as good as deleted.
fn gone<T>(result: std::result::Result<T, kube::Error>) -> Result<()> {
    match result {
        Ok(_) => Ok(()),
        Err(kube::Error::Api(s)) if s.code == 404 => Ok(()),
        Err(e) => Err(e.into()),
    }
}

fn claim_of(c: &PersistentVolumeClaim, app: &str) -> bool {
    let labelled = c
        .metadata
        .labels
        .as_ref()
        .and_then(|l| l.get(LABEL_APP))
        .is_some_and(|v| v == app);
    let named = c
        .metadata
        .name
        .as_deref()
        .and_then(|n| n.strip_prefix(&format!("data-{app}-")))
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    labelled || named
}

/// `Ok(None)` when, on a fresh read, there is nothing this may remove.
async fn reap_one(
    client: &Client,
    ns: &str,
    name: &str,
    now: DateTime<Utc>,
) -> Result<Option<Deleted>> {
    if !valid_namespace(ns) || !valid_app_name(name) {
        return Ok(None);
    }
    // ── Read everything first; any error leaves the app as it is.
    let deployment = api::<Deployment>(client, ns).get_opt(name).await?;
    let set = api::<StatefulSet>(client, ns).get_opt(name).await?;
    let mut w = match (deployment, set) {
        (Some(d), None) => Workload::Deployment(Box::new(d)),
        (None, Some(s)) => Workload::StatefulSet(Box::new(s)),
        (Some(_), Some(_)) => {
            log::warn!("apps: {ns}/{name} is both a Deployment and a StatefulSet; not removing");
            return Ok(None);
        }
        (None, None) => return Ok(None),
    };
    if !expired(w.meta(), now) {
        return Ok(None);
    }
    let claims: Vec<String> = api::<PersistentVolumeClaim>(client, ns)
        .list(&ListParams::default())
        .await?
        .items
        .iter()
        .filter(|c| claim_of(c, name))
        .filter_map(|c| c.metadata.name.clone())
        .collect();
    let secret = if template_of(w.meta()).preset().password_env.is_some() {
        let sname = secret_name(name);
        secret_meta(client, ns, &sname)
            .await?
            .filter(|m| is_owned(m, name))
            .map(|m| (sname, m.uid))
    } else {
        None
    };
    let services = api::<Service>(client, ns);
    let service = services
        .get_opt(name)
        .await?
        .filter(|s| is_owned(&s.metadata, name));

    // ── Claim it. Fails with a conflict if anything (a "Keep") got there first.
    w.meta_mut()
        .annotations
        .get_or_insert_with(Default::default)
        .insert(ANNOTATION_REMOVING.into(), rfc3339(now));
    replace(client, ns, name, &w).await?;

    // ── Delete, the workload last so an interrupted removal is picked up again.
    let mut out = Deleted::default();
    if let Some(s) = service {
        gone(services.delete(name, &only(s.metadata.uid)).await)?;
        log::info!("apps: expired: deleted Service {ns}/{name}");
        out.deleted.push(format!("Service/{name}"));
    }
    out.kept
        .extend(claims.iter().map(|c| format!("PersistentVolumeClaim/{c}")));
    if let Some((sname, uid)) = secret {
        if claims.is_empty() {
            gone(api::<Secret>(client, ns).delete(&sname, &only(uid)).await)?;
            log::info!("apps: expired: deleted Secret {ns}/{sname}");
            out.deleted.push(format!("Secret/{sname}"));
        } else {
            // Needed to open the kept volume again.
            out.kept.push(format!("Secret/{sname}"));
        }
    }
    let dp = only(w.meta().uid.clone());
    match &w {
        Workload::Deployment(_) => gone(api::<Deployment>(client, ns).delete(name, &dp).await)?,
        Workload::StatefulSet(_) => gone(api::<StatefulSet>(client, ns).delete(name, &dp).await)?,
    }
    log::info!(
        "apps: expired: deleted {} {ns}/{name}; kept [{}]",
        w.kind(),
        out.kept.join(", ")
    );
    out.deleted.push(format!("{}/{name}", w.kind()));
    Ok(Some(out))
}
