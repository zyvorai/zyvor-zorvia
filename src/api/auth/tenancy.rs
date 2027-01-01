// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Per-user namespace allow-lists.
//!
//! A user with `namespaces = NULL` is unrestricted (the legacy behaviour and
//! what every Admin has). A user with a list is confined to those namespaces
//! and, because most routes act on the server's default namespace or on
//! cluster-wide data, to an explicit allow-list of VM-centric route prefixes.
//! Unknown routes fail closed for restricted users.

/// Route prefixes (under `/api`) a namespace-restricted identity may use.
const RESTRICTED_ALLOWED_PREFIXES: &[&str] = &[
    "/vms",
    "/v1/vms",
    "/v1/snapshots",
    "/snapshots",
    "/images",
    "/templates",
    "/v1/auth",
    "/health",
    "/v1/health",
    "/readyz",
    "/features",
    "/v1/features",
    "/instance",
    "/v1/instance",
    "/capabilities",
];

fn has_prefix(path: &str, prefix: &str) -> bool {
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Namespace named in the path: `/v1/vms/{ns}/…` or `/v1/snapshots/{ns}/…`.
fn path_namespace(path: &str) -> Option<&str> {
    let segs: Vec<&str> = path.trim_matches('/').split('/').collect();
    (segs.len() >= 3 && segs[0] == "v1" && (segs[1] == "vms" || segs[1] == "snapshots"))
        .then(|| segs[2])
}

/// `Ok(())` if a restricted identity may make this request. `query` is the decoded query string.
pub fn check_namespace_access(
    allowed: &[String],
    default_namespace: &str,
    method: &str,
    api_path: &str,
    query: &[(String, String)],
) -> Result<(), String> {
    let path = api_path.trim_end_matches('/');
    if !RESTRICTED_ALLOWED_PREFIXES
        .iter()
        .any(|p| has_prefix(path, p))
    {
        return Err("This route is not available to namespace-restricted users".into());
    }
    if query
        .iter()
        .any(|(k, v)| k == "all_namespaces" && (v == "true" || v == "1"))
    {
        return Err("all_namespaces is not available to namespace-restricted users".into());
    }
    let in_query: Vec<&str> = query
        .iter()
        .filter(|(k, _)| k == "namespace" || k == "ns")
        .map(|(_, v)| v.as_str())
        .collect();
    let in_path = path_namespace(path);
    // The VM lists answer with what the caller may see: they filter by the allow-list.
    if in_query.is_empty() && method == "GET" && (path == "/vms" || path == "/v1/vms") {
        return Ok(());
    }
    // Every namespace named must be allowed; a request that names none acts in the default.
    let mut needed = in_query;
    needed.extend(in_path);
    if in_path.is_none() && !query.iter().any(|(k, _)| k == "namespace") {
        needed.push(default_namespace);
    }
    match needed.iter().find(|ns| !allowed.iter().any(|a| a == *ns)) {
        None => Ok(()),
        Some(ns) => Err(format!("No access to namespace '{ns}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(allowed: &[&str], method: &str, path: &str, query: &str) -> bool {
        let allowed: Vec<String> = allowed.iter().map(|s| s.to_string()).collect();
        let query: Vec<(String, String)> = query
            .split('&')
            .filter_map(|kv| kv.split_once('='))
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        check_namespace_access(&allowed, "default", method, path, &query).is_ok()
    }

    #[test]
    fn explicit_namespace_must_be_allowed() {
        let al = ["team-a"];
        assert!(check(&al, "GET", "/v1/vms/team-a/web", ""));
        assert!(!check(&al, "GET", "/v1/vms/team-b/web", ""));
        assert!(!check(&al, "GET", "/v1/snapshots/team-b/web", ""));
        assert!(check(&al, "GET", "/v1/vms", "namespace=team-a"));
        assert!(!check(&al, "GET", "/v1/vms", "namespace=team-b"));
        assert!(!check(&al, "GET", "/v1/vms", "ns=kube-system"));
        assert!(check(&al, "POST", "/vms/web/start", "namespace=team-a"));
        assert!(!check(&al, "DELETE", "/vms/web", "namespace=team-b"));
    }

    #[test]
    fn a_second_or_path_namespace_is_not_a_way_around() {
        let al = ["team-a"];
        for (path, query) in [
            ("/vms/web", "namespace=team-a&namespace=team-b"),
            ("/vms/web", "ns=team-a&namespace=team-b"),
            ("/v1/vms/team-b/web", "namespace=team-a"),
            ("/v1/snapshots", "ns=team-a"),
        ] {
            assert!(!check(&al, "DELETE", path, query), "{path}?{query}");
        }
    }

    #[test]
    fn default_namespace_routes_need_it_allowed() {
        assert!(check(&["default"], "POST", "/vms/web/start", ""));
        assert!(!check(&["team-a"], "POST", "/vms/web/start", ""));
        assert!(!check(&["team-a"], "POST", "/vms", ""));
        assert!(!check(&["team-a"], "GET", "/vms/web", ""));
    }

    #[test]
    fn the_vm_lists_are_open_because_they_filter() {
        assert!(check(&["team-a"], "GET", "/vms", ""));
        assert!(check(&["team-a"], "GET", "/v1/vms", ""));
        assert!(!check(&["team-a"], "GET", "/v1/snapshots", ""));
    }

    #[test]
    fn all_namespaces_and_unknown_routes_fail_closed() {
        let al = ["default"];
        assert!(!check(
            &al,
            "GET",
            "/v1/adopt/report",
            "all_namespaces=true"
        ));
        assert!(!check(&al, "GET", "/v1/vms", "all_namespaces=true"));
        for p in [
            "/audit/logs",
            "/events/stream",
            "/storage/volumes",
            "/v1/atlas/status",
            "/dashboard/overview",
            "/vmsx",
            "/migrations/x",
        ] {
            assert!(!check(&al, "GET", p, ""), "{p}");
        }
    }
}
