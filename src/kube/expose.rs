// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

// Port-forward / expose helpers for KubeVirt VMs (NodePort Services).

use anyhow::{Context, Result};
use k8s_openapi::api::core::v1::{Service, ServicePort, ServiceSpec};
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use k8s_openapi::apimachinery::pkg::util::intstr::IntOrString;
use kube::{
    api::{DeleteParams, ListParams, PostParams},
    Api,
};
use serde::Serialize;
use std::collections::BTreeMap;

use super::KubeClient;

pub const LABEL_VM: &str = "zorvia.io/vm";
pub const LABEL_MANAGED: &str = "zorvia.io/managed";
pub const LABEL_GUEST_PORT: &str = "zorvia.io/guest-port";
pub const LABEL_HOST_PORT: &str = "zorvia.io/host-port";
pub const LABEL_PROTOCOL: &str = "zorvia.io/protocol";

#[derive(Debug, Clone, Serialize)]
pub struct PortForwardInfo {
    pub host_port: i32,
    pub guest_port: i32,
    pub protocol: String,
    pub service_name: String,
    pub node_port: Option<i32>,
    pub expose_host: String,
}

impl KubeClient {
    fn svc_api(&self, namespace: &str) -> Api<Service> {
        Api::namespaced(self.client.clone(), namespace)
    }

    /// List NodePort/ClusterIP services managed for a VM.
    pub async fn list_port_forwards(
        &self,
        namespace: &str,
        vm_name: &str,
    ) -> Result<Vec<PortForwardInfo>> {
        let svcs = self.svc_api(namespace);
        let lp = ListParams::default().labels(&format!("{}={}", LABEL_VM, vm_name));
        let list = svcs.list(&lp).await?;
        let expose_host = expose_host();
        let mut out = Vec::new();
        for svc in list.items {
            let meta = &svc.metadata;
            let labels = meta.labels.clone().unwrap_or_default();
            if labels.get(LABEL_MANAGED).map(|v| v.as_str()) != Some("true") {
                continue;
            }
            let guest_port = labels
                .get(LABEL_GUEST_PORT)
                .and_then(|s| s.parse().ok())
                .or_else(|| {
                    svc.spec
                        .as_ref()
                        .and_then(|s| s.ports.as_ref())
                        .and_then(|p| p.first())
                        .map(|p| p.port)
                })
                .unwrap_or(0);
            let protocol = labels
                .get(LABEL_PROTOCOL)
                .cloned()
                .unwrap_or_else(|| "tcp".into());
            let node_port = svc
                .spec
                .as_ref()
                .and_then(|s| s.ports.as_ref())
                .and_then(|p| p.first())
                .and_then(|p| p.node_port);
            let host_port = labels
                .get(LABEL_HOST_PORT)
                .and_then(|s| s.parse().ok())
                .or(node_port)
                .unwrap_or(0);
            out.push(PortForwardInfo {
                host_port,
                guest_port,
                protocol,
                service_name: meta.name.clone().unwrap_or_default(),
                node_port,
                expose_host: expose_host.clone(),
            });
        }
        Ok(out)
    }

    /// Create (or replace) a NodePort Service exposing a guest port on the VMI.
    pub async fn add_port_forward(
        &self,
        namespace: &str,
        vm_name: &str,
        guest_port: i32,
        protocol: &str,
        preferred_node_port: Option<i32>,
    ) -> Result<PortForwardInfo> {
        let svcs = self.svc_api(namespace);
        let proto = protocol.to_uppercase();
        let name = format!(
            "{}-p{}-{}",
            sanitize_dns(vm_name),
            guest_port,
            proto.to_lowercase()
        );

        // Delete existing with same name if present
        let _ = svcs.delete(&name, &DeleteParams::default()).await;

        let mut labels = BTreeMap::new();
        labels.insert(LABEL_VM.to_string(), vm_name.to_string());
        labels.insert(LABEL_MANAGED.to_string(), "true".to_string());
        labels.insert(LABEL_GUEST_PORT.to_string(), guest_port.to_string());
        labels.insert(LABEL_PROTOCOL.to_string(), protocol.to_lowercase());
        if let Some(np) = preferred_node_port {
            labels.insert(LABEL_HOST_PORT.to_string(), np.to_string());
        }

        let selector = vm_pod_selector(vm_name);

        let mut port = ServicePort {
            name: Some("fwd".into()),
            port: guest_port,
            target_port: Some(IntOrString::Int(guest_port)),
            protocol: Some(proto.clone()),
            ..Default::default()
        };
        if let Some(np) = preferred_node_port {
            if (30000..=32767).contains(&np) {
                port.node_port = Some(np);
            }
        }

        let svc = Service {
            metadata: ObjectMeta {
                name: Some(name.clone()),
                namespace: Some(namespace.to_string()),
                labels: Some(labels),
                ..Default::default()
            },
            spec: Some(ServiceSpec {
                type_: Some("NodePort".into()),
                selector: Some(selector),
                ports: Some(vec![port]),
                ..Default::default()
            }),
            status: None,
        };

        let created = svcs
            .create(&PostParams::default(), &svc)
            .await
            .with_context(|| format!("create Service {}", name))?;

        let node_port = created
            .spec
            .as_ref()
            .and_then(|s| s.ports.as_ref())
            .and_then(|p| p.first())
            .and_then(|p| p.node_port);

        Ok(PortForwardInfo {
            host_port: node_port.unwrap_or(0),
            guest_port,
            protocol: protocol.to_lowercase(),
            service_name: name,
            node_port,
            expose_host: expose_host(),
        })
    }

    /// Delete a managed port-forward Service by host/node port.
    pub async fn remove_port_forward(
        &self,
        namespace: &str,
        vm_name: &str,
        host_port: i32,
    ) -> Result<()> {
        let list = self.list_port_forwards(namespace, vm_name).await?;
        let svcs = self.svc_api(namespace);
        for pf in list {
            if pf.host_port == host_port || pf.node_port == Some(host_port) {
                svcs.delete(&pf.service_name, &DeleteParams::default())
                    .await
                    .with_context(|| format!("delete Service {}", pf.service_name))?;
                return Ok(());
            }
        }
        anyhow::bail!("No port-forward found for host_port {}", host_port)
    }

    /// Delete all managed Services for a VM (used on VM delete).
    pub async fn delete_vm_port_forwards(&self, namespace: &str, vm_name: &str) -> Result<()> {
        let list = self.list_port_forwards(namespace, vm_name).await?;
        let svcs = self.svc_api(namespace);
        for pf in list {
            let _ = svcs
                .delete(&pf.service_name, &DeleteParams::default())
                .await;
        }
        Ok(())
    }
}

/// Selects the virt-launcher pod of one VM by the name label KubeVirt sets on it.
fn vm_pod_selector(vm_name: &str) -> BTreeMap<String, String> {
    BTreeMap::from([("vm.kubevirt.io/name".to_string(), vm_name.to_string())])
}

pub(crate) fn expose_host() -> String {
    std::env::var("ZORVIA_EXPOSE_HOST")
        .or_else(|_| std::env::var("HOST"))
        .unwrap_or_else(|_| "127.0.0.1".into())
}

fn sanitize_dns(name: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    if s.len() > 40 {
        s.truncate(40);
    }
    s.trim_matches('-').to_string()
}

#[cfg(test)]
mod dns_tests {
    use super::*;

    #[test]
    fn port_forward_selects_the_label_kubevirt_sets_on_launcher_pods() {
        let selector = vm_pod_selector("web-01");
        assert_eq!(selector.len(), 1);
        assert_eq!(selector["vm.kubevirt.io/name"], "web-01");
    }

    #[test]
    fn sanitize_dns_lowercases_and_replaces_invalid_chars() {
        assert_eq!(sanitize_dns("My_VM.Name"), "my-vm-name");
        assert_eq!(sanitize_dns("web-01"), "web-01");
        assert_eq!(sanitize_dns("a b/c"), "a-b-c");
    }

    #[test]
    fn sanitize_dns_trims_edge_dashes() {
        assert_eq!(sanitize_dns("--abc--"), "abc");
        assert_eq!(sanitize_dns("_abc_"), "abc");
        assert_eq!(sanitize_dns("---"), "");
        assert_eq!(sanitize_dns(""), "");
    }

    #[test]
    fn sanitize_dns_truncates_to_40_then_trims() {
        let long = "a".repeat(100);
        assert_eq!(sanitize_dns(&long).len(), 40);
        // The 40th char is a dash after replacement: it must not survive.
        let s = format!("{}_{}", "a".repeat(39), "b".repeat(10));
        assert_eq!(sanitize_dns(&s), "a".repeat(39));
    }

    #[test]
    fn sanitize_dns_replaces_non_ascii_per_char() {
        // 'é' is one char (not ASCII alphanumeric) -> one dash.
        assert_eq!(sanitize_dns("caféx"), "caf-x");
        assert_eq!(sanitize_dns("日本"), "");
    }
}

/// Why exposing a port failed, in terms a user can act on. Built from the error chain of
/// [`KubeClient::add_port_forward`]; never contains raw cluster text (service-account names,
/// internal URLs), only a stable `code`, a plain-language `message`, and the HTTP status the
/// standalone route should answer with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PortForwardFailure {
    pub code: &'static str,
    pub message: String,
    #[serde(skip)]
    pub http_status: u16,
}

/// Turn the error from `add_port_forward` into a [`PortForwardFailure`].
///
/// The context added by `add_port_forward` ("create Service x") hides the real reason, so this walks
/// the whole chain looking for the Kubernetes API response underneath.
pub fn classify_port_forward_error(
    err: &anyhow::Error,
    namespace: &str,
    guest_port: i32,
) -> PortForwardFailure {
    for cause in err.chain() {
        if let Some(kube::Error::Api(resp)) = cause.downcast_ref::<kube::Error>() {
            return match resp.code {
                401 | 403 => PortForwardFailure {
                    code: "RBAC_FORBIDDEN",
                    message: format!(
                        "Zorvia is not allowed to create Services in namespace '{namespace}'. Grant its service account create and delete on \"services\" (the ClusterRole in deploy/k8s.yaml and the Helm chart already include it), then add the port again."
                    ),
                    http_status: 500,
                },
                409 => PortForwardFailure {
                    code: "PORT_IN_USE",
                    message: format!(
                        "A NodePort for guest port {guest_port} is already allocated. Pick a different host port or remove the existing forward first."
                    ),
                    http_status: 409,
                },
                422 => PortForwardFailure {
                    code: "PORT_INVALID",
                    message: format!(
                        "Kubernetes rejected the port settings for guest port {guest_port}: the host port must be inside the cluster's NodePort range (default 30000-32767)."
                    ),
                    http_status: 400,
                },
                404 => PortForwardFailure {
                    code: "NAMESPACE_NOT_FOUND",
                    message: format!("Namespace '{namespace}' was not found."),
                    http_status: 404,
                },
                other => PortForwardFailure {
                    code: "PORT_FORWARD_FAILED",
                    message: format!(
                        "Kubernetes refused to expose guest port {guest_port} (HTTP {other}, {}).",
                        resp.reason
                    ),
                    http_status: 500,
                },
            };
        }
    }
    PortForwardFailure {
        code: "KUBE_UNAVAILABLE",
        message: format!(
            "Could not reach the Kubernetes API to expose guest port {guest_port}. Check the cluster and try again."
        ),
        http_status: 503,
    }
}

#[cfg(test)]
mod classify_tests {
    use super::*;

    fn api_err(code: u16, reason: &str) -> anyhow::Error {
        let status = kube::core::Status::failure(
            "services is forbidden: User \"system:serviceaccount:zorvia-system:zorvia\" cannot create resource",
            reason,
        )
        .with_code(code);
        let e = kube::Error::Api(Box::new(status));
        anyhow::Error::new(e).context("create Service vm-p22-tcp")
    }

    #[test]
    fn forbidden_is_explained_and_does_not_leak_the_service_account() {
        let f = classify_port_forward_error(&api_err(403, "Forbidden"), "default", 22);
        assert_eq!(f.code, "RBAC_FORBIDDEN");
        assert!(f.message.contains("services"));
        assert!(f.message.contains("'default'"));
        assert!(!f.message.contains("system:serviceaccount"));
    }

    #[test]
    fn conflict_and_invalid_map_to_client_errors() {
        let c = classify_port_forward_error(&api_err(409, "AlreadyExists"), "default", 22);
        assert_eq!((c.code, c.http_status), ("PORT_IN_USE", 409));
        let i = classify_port_forward_error(&api_err(422, "Invalid"), "default", 5900);
        assert_eq!((i.code, i.http_status), ("PORT_INVALID", 400));
    }

    #[test]
    fn unknown_api_status_keeps_the_short_reason_only() {
        let f = classify_port_forward_error(&api_err(500, "InternalError"), "default", 22);
        assert_eq!(f.code, "PORT_FORWARD_FAILED");
        assert!(f.message.contains("InternalError"));
        assert!(!f.message.contains("system:serviceaccount"));
    }

    #[test]
    fn non_api_errors_are_reported_as_unreachable() {
        let f = classify_port_forward_error(&anyhow::anyhow!("boom"), "default", 22);
        assert_eq!((f.code, f.http_status), ("KUBE_UNAVAILABLE", 503));
    }
}
