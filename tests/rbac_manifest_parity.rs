// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Every install path must grant the permissions the console's features need. The k3s quick-deploy
//! manifest once lacked `services` (Expose SSH/VNC failed silently), the KubeVirt console/VNC/pause
//! subresources and CDI, because it had drifted behind `deploy/k8s.yaml` and the Helm chart.

use serde_yaml::Value;
use std::fs;

/// (apiGroup, resource, verb) that a working console install must be allowed to do.
const REQUIRED: &[(&str, &str, &str)] = &[
    ("", "services", "create"),
    ("", "services", "delete"),
    (
        "subresources.kubevirt.io",
        "virtualmachineinstances/console",
        "get",
    ),
    (
        "subresources.kubevirt.io",
        "virtualmachineinstances/vnc",
        "get",
    ),
    (
        "subresources.kubevirt.io",
        "virtualmachineinstances/pause",
        "update",
    ),
    (
        "subresources.kubevirt.io",
        "virtualmachineinstances/unpause",
        "update",
    ),
    ("cdi.kubevirt.io", "datavolumes", "create"),
    ("coordination.k8s.io", "leases", "create"),
];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_sequence)
        .map(|s| {
            s.iter()
                .filter_map(|x| x.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn cluster_role_allows(path: &str, group: &str, resource: &str, verb: &str) -> bool {
    let text = read(path);
    for doc in serde_yaml::Deserializer::from_str(&text) {
        let value: Value = serde::Deserialize::deserialize(doc)
            .unwrap_or_else(|e| panic!("{path}: invalid YAML: {e}"));
        let is_role = value.get("kind").and_then(Value::as_str) == Some("ClusterRole")
            && value
                .get("metadata")
                .and_then(|m| m.get("name"))
                .and_then(Value::as_str)
                == Some("zorvia");
        if !is_role {
            continue;
        }
        for rule in value
            .get("rules")
            .and_then(Value::as_sequence)
            .into_iter()
            .flatten()
        {
            if strings(rule.get("apiGroups")).iter().any(|g| g == group)
                && strings(rule.get("resources")).iter().any(|r| r == resource)
                && strings(rule.get("verbs"))
                    .iter()
                    .any(|v| v == verb || v == "*")
            {
                return true;
            }
        }
    }
    false
}

#[test]
fn plain_manifests_grant_everything_the_console_needs() {
    for path in ["deploy/k8s.yaml", "deploy/k3s-zorvia-web.yaml"] {
        for (group, resource, verb) in REQUIRED {
            assert!(
                cluster_role_allows(path, group, resource, verb),
                "{path}: ClusterRole 'zorvia' is missing {verb} on {resource} (group '{group}')"
            );
        }
    }
}

#[test]
fn helm_chart_rbac_mentions_the_same_resources() {
    // The chart template is not valid YAML before rendering, so check the text.
    let text = read("charts/zorvia/templates/rbac.yaml");
    for (_, resource, _) in REQUIRED {
        assert!(
            text.contains(resource),
            "charts/zorvia/templates/rbac.yaml does not mention {resource}"
        );
    }
}

/// Workload writes (the Apps page) are opt-in: no default install grants them.
#[test]
fn app_workload_rules_are_opt_in() {
    for path in ["deploy/k8s.yaml", "deploy/k3s-zorvia-web.yaml"] {
        for resource in ["deployments", "statefulsets"] {
            for verb in ["create", "update", "patch", "delete"] {
                assert!(
                    !cluster_role_allows(path, "apps", resource, verb),
                    "{path}: the default role must not grant {verb} on {resource}"
                );
            }
        }
    }
    let extra = read("deploy/apps-rbac.yaml");
    assert!(extra.contains(r#"resources: ["deployments", "statefulsets"]"#));
    assert!(read("charts/zorvia/values.yaml").contains("\n  apps: false\n"));
    let chart = read("charts/zorvia/templates/rbac.yaml");
    assert_eq!(chart.matches("{{- if .Values.rbac.apps }}").count(), 2);
}
