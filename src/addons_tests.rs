// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

use super::*;

fn live(labels: Value) -> DynamicObject {
    serde_json::from_value(json!({
        "apiVersion": "v1", "kind": "Service", "metadata": { "name": "x", "labels": labels }
    }))
    .unwrap()
}

#[test]
fn catalog_is_netra_and_setura_gateway() {
    let ids: Vec<&str> = CATALOG.iter().map(|a| a.id).collect();
    assert_eq!(ids, ["netra", "setura-gateway"]);
    assert!(find("netra").is_ok());
    assert_eq!(find("../netra").err().unwrap().status, 404);
}

#[test]
fn off_unless_asked_for() {
    for v in [None, Some(""), Some("0"), Some("false"), Some("no")] {
        assert!(!enabled_value(v), "{v:?}");
    }
    for v in ["1", "true", "TRUE", " yes "] {
        assert!(enabled_value(Some(v)), "{v}");
    }
}

#[test]
fn every_object_is_labelled_and_stays_in_its_namespace() {
    for addon in &CATALOG {
        for o in objects(addon).unwrap() {
            let labels = &o.body["metadata"]["labels"];
            assert_eq!(labels[LABEL_MANAGED], "true", "{}", o.label());
            assert_eq!(labels[LABEL_ADDON], addon.id, "{}", o.label());
            assert_eq!(o.namespace, o.namespace.map(|_| addon.namespace));
            assert_ne!(o.kind, "CustomResourceDefinition");
            assert_ne!(o.kind, "Namespace");
        }
    }
}

#[test]
fn manifests_run_the_pinned_images() {
    for (addon, image) in [
        (&CATALOG[0], "ghcr.io/zyvorai/netra:0.35.0"),
        (&CATALOG[0], "ghcr.io/zyvorai/netra-agent:0.35.0"),
        (&CATALOG[1], "ghcr.io/zyvorai/zyvor-setura-gateway:0.10.0"),
    ] {
        assert!(addon.manifest.contains(image), "{} {image}", addon.id);
    }
}

#[test]
fn secrets_are_generated_not_vendored() {
    for addon in &CATALOG {
        assert!(!addon.manifest.contains("\nkind: Secret"));
        let secret = |o: Vec<Object>| {
            o.into_iter()
                .find(|o| o.kind == "Secret")
                .unwrap()
                .body
                .clone()
        };
        let one = secret(objects(addon).unwrap());
        let two = secret(objects(addon).unwrap());
        assert_eq!(one["metadata"]["name"], addon.secret.0);
        for (key, len) in addon.secret.1 {
            assert_eq!(one["stringData"][*key].as_str().unwrap().len(), *len);
            assert_ne!(one["stringData"][*key], two["stringData"][*key]);
        }
    }
}

#[test]
fn accounts_and_roles_come_first() {
    for addon in &CATALOG {
        let order: Vec<u8> = objects(addon)
            .unwrap()
            .iter()
            .map(|o| apply_order(&o.kind))
            .collect();
        assert!(order.windows(2).all(|w| w[0] <= w[1]));
    }
}

#[test]
fn only_objects_with_both_labels_are_ours() {
    let netra = &CATALOG[0];
    let ours = json!({ LABEL_MANAGED: "true", LABEL_ADDON: "netra" });
    assert!(owned(&live(ours), netra));
    for labels in [
        json!({}),
        json!({ "app.kubernetes.io/managed-by": "Helm" }),
        json!({ LABEL_MANAGED: "true" }),
        json!({ LABEL_ADDON: "netra" }),
        json!({ LABEL_MANAGED: "true", LABEL_ADDON: "setura-gateway" }),
    ] {
        assert!(!owned(&live(labels.clone()), netra), "{labels}");
    }
}

#[test]
fn state_reflects_what_is_there() {
    assert_eq!(state_of(5, 0, 0), State::NotInstalled);
    assert_eq!(state_of(5, 5, 0), State::Installed);
    assert_eq!(state_of(5, 2, 0), State::Partial);
    assert_eq!(state_of(5, 4, 1), State::Conflict);
    let c = |ready, desired| Component {
        kind: "DaemonSet".into(),
        name: "a".into(),
        ready,
        desired,
    };
    assert!(all_ready(&[c(3, 3)]));
    assert!(!all_ready(&[c(2, 3)]));
    assert!(!all_ready(&[c(0, 0)]));
    assert!(!all_ready(&[]));
}

#[test]
fn confirmation_names_the_privileges() {
    let netra = info(&CATALOG[0]).unwrap().warnings.join("\n");
    for text in [
        "Privileged pods on every node",
        "host network",
        "/sys/fs/bpf",
        "cluster-wide role",
    ] {
        assert!(netra.contains(text), "{text}: {netra}");
    }
    let setura = info(&CATALOG[1]).unwrap().warnings.join("\n");
    assert!(setura.contains("every Secret"), "{setura}");
    assert!(!setura.contains("Privileged"), "{setura}");
}

// ── The permissions cover the manifests ─────────────────────────────

/// Roles of one file with the given name prefix, template lines dropped.
fn granted(path: &str) -> Vec<(bool, Value)> {
    let text =
        std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path);
    let plain: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("{{"))
        .map(|l| {
            l.replace("{{ $ns }}", "ns")
                .replace("{{ include \"zorvia.fullname\" . }}", "zorvia")
                .replace("{{ include \"zorvia.serviceAccountName\" . }}", "zorvia")
                .replace("{{ .Release.Namespace }}", "zorvia-system")
                + "\n"
        })
        .collect();
    let mut rules = Vec::new();
    for doc in serde_yaml::Deserializer::from_str(&plain) {
        let v = Value::deserialize(doc).unwrap_or_else(|e| panic!("{path}: {e}"));
        let cluster = v["kind"] == "ClusterRole";
        if cluster || v["kind"] == "Role" {
            for r in v["rules"].as_array().into_iter().flatten() {
                rules.push((cluster, r.clone()));
            }
        }
    }
    rules
}

fn allows(rules: &[(bool, Value)], need_cluster: bool, g: &str, r: &str, verb: &str) -> bool {
    rules.iter().any(|(cluster, rule)| {
        (!need_cluster || *cluster)
            && strings(&rule["apiGroups"]).contains(&g)
            && strings(&rule["resources"]).contains(&r)
            && strings(&rule["verbs"]).contains(&verb)
    })
}

/// Kubernetes lets Zorvia create a role only if Zorvia holds every rule in it,
/// and it has no `escalate` or `bind`. So each rule must be in our grant.
#[test]
fn chart_and_plain_manifests_cover_the_addons() {
    for path in [
        "charts/zorvia/templates/addons.yaml",
        "deploy/addons-rbac.yaml",
    ] {
        let rules = granted(path);
        for addon in &CATALOG {
            for o in objects(addon).unwrap() {
                let group = o.resource.group.as_str();
                for verb in ["get", "create", "patch", "delete"] {
                    assert!(
                        allows(
                            &rules,
                            o.namespace.is_none(),
                            group,
                            &o.resource.plural,
                            verb
                        ),
                        "{path}: cannot {verb} {}",
                        o.label()
                    );
                }
                if o.kind != "Role" && o.kind != "ClusterRole" {
                    continue;
                }
                let cluster = o.kind == "ClusterRole";
                for rule in o.body["rules"].as_array().unwrap() {
                    for g in strings(&rule["apiGroups"]) {
                        for r in strings(&rule["resources"]) {
                            for v in strings(&rule["verbs"]) {
                                assert!(
                                    allows(&rules, cluster, g, r, v),
                                    "{path}: {} needs {v} {g}/{r}",
                                    o.label()
                                );
                            }
                        }
                    }
                }
            }
        }
        for (_, rule) in &rules {
            for word in ["*", "escalate", "bind", "impersonate"] {
                assert!(!strings(&rule["verbs"]).contains(&word), "{path}: {word}");
                assert!(!strings(&rule["resources"]).contains(&word), "{path}");
            }
        }
    }
}

#[test]
fn addons_are_off_in_the_chart_by_default() {
    let read =
        |p: &str| std::fs::read_to_string(format!("{}/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert!(read("charts/zorvia/values.yaml").contains("\naddons:\n  enabled: false\n"));
    let chart = read("charts/zorvia/templates/addons.yaml");
    assert!(chart.contains("{{- if .Values.addons.enabled }}"));
    for path in ["deploy/k8s.yaml", "deploy/k3s-zorvia-web.yaml"] {
        assert!(!read(path).contains("ZORVIA_ADDONS_ENABLED"), "{path}");
    }
}
