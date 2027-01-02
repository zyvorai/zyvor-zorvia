// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! `zorvia cloud`: build a Kubernetes cluster with virtualization-capable nodes on AWS, Azure or
//! Google Cloud, install KubeVirt, CDI and Zorvia on it, and tear it all down again.
//!
//! The work is split in two so it can be checked without a cloud account:
//!
//! * this module turns a [`CloudSpec`] into an ordered list of [`Step`]s (`create_plan`,
//!   `delete_plan`, `status_plan`). That is pure and unit-tested; `--dry-run` prints it.
//! * [`run_plan`] executes the steps by calling `terraform` (or `tofu`), the cloud's CLI,
//!   `kubectl` and `helm`.
//!
//! Zorvia never reads or stores cloud credentials: Terraform and the cloud CLIs use the
//! credentials you already have (environment, `aws configure`, `az login`, `gcloud auth`).
//! The Terraform for each cloud is embedded in the binary and written to the cluster's own
//! directory, so a plain `zorvia` binary is enough.

use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// KubeVirt and CDI versions installed on the new cluster (the versions Zorvia is run against).
pub const KUBEVIRT_VERSION: &str = "v1.10.0";
pub const CDI_VERSION: &str = "v1.67.0";
pub const ZORVIA_IMAGE_REPO: &str = "ghcr.io/zyvorai/zorvia";
pub const NAMESPACE: &str = "zorvia-system";
const AUTH_SECRET: &str = "zorvia-auth";
const MAX_NODES: u32 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Aws,
    Azure,
    Gcp,
}

impl Provider {
    pub fn parse(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "aws" | "amazon" => Ok(Self::Aws),
            "azure" | "az" => Ok(Self::Azure),
            "gcp" | "google" | "gcs" => Ok(Self::Gcp),
            other => bail!("unknown cloud '{other}': use aws, azure or gcp"),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Aws => "aws",
            Self::Azure => "azure",
            Self::Gcp => "gcp",
        }
    }

    pub fn default_region(self) -> &'static str {
        match self {
            Self::Aws => "us-east-1",
            Self::Azure => "eastus",
            Self::Gcp => "us-central1",
        }
    }

    /// Worker type that can run VMs: bare metal on AWS, nested virtualization elsewhere.
    pub fn default_node_type(self) -> &'static str {
        match self {
            Self::Aws => "c5.metal",
            Self::Azure => "Standard_D8s_v5",
            Self::Gcp => "n2-standard-8",
        }
    }

    /// The cloud's own CLI, used to fetch the cluster's kubeconfig.
    pub fn cli(self) -> &'static str {
        match self {
            Self::Aws => "aws",
            Self::Azure => "az",
            Self::Gcp => "gcloud",
        }
    }

    fn node_var(self) -> &'static str {
        match self {
            Self::Aws => "node_instance_type",
            Self::Azure => "node_vm_size",
            Self::Gcp => "node_machine_type",
        }
    }

    /// The embedded Terraform for this cloud: (file name, contents).
    pub fn terraform_files(self) -> [(&'static str, &'static str); 4] {
        match self {
            Self::Aws => [
                (
                    "versions.tf",
                    include_str!("../../terraform/cloud/aws/versions.tf"),
                ),
                (
                    "variables.tf",
                    include_str!("../../terraform/cloud/aws/variables.tf"),
                ),
                ("main.tf", include_str!("../../terraform/cloud/aws/main.tf")),
                (
                    "outputs.tf",
                    include_str!("../../terraform/cloud/aws/outputs.tf"),
                ),
            ],
            Self::Azure => [
                (
                    "versions.tf",
                    include_str!("../../terraform/cloud/azure/versions.tf"),
                ),
                (
                    "variables.tf",
                    include_str!("../../terraform/cloud/azure/variables.tf"),
                ),
                (
                    "main.tf",
                    include_str!("../../terraform/cloud/azure/main.tf"),
                ),
                (
                    "outputs.tf",
                    include_str!("../../terraform/cloud/azure/outputs.tf"),
                ),
            ],
            Self::Gcp => [
                (
                    "versions.tf",
                    include_str!("../../terraform/cloud/gcp/versions.tf"),
                ),
                (
                    "variables.tf",
                    include_str!("../../terraform/cloud/gcp/variables.tf"),
                ),
                ("main.tf", include_str!("../../terraform/cloud/gcp/main.tf")),
                (
                    "outputs.tf",
                    include_str!("../../terraform/cloud/gcp/outputs.tf"),
                ),
            ],
        }
    }
}

/// What the user asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct CloudSpec {
    pub name: String,
    pub provider: Provider,
    pub region: Option<String>,
    /// Google Cloud only; defaults to `<region>-a`.
    pub zone: Option<String>,
    /// Google Cloud project ID (required on gcp).
    pub project: Option<String>,
    /// Azure subscription ID (required on azure).
    pub subscription: Option<String>,
    pub node_type: Option<String>,
    pub nodes: u32,
    pub kubernetes_version: Option<String>,
    /// Helm chart: a directory or an `oci://` reference.
    pub chart: String,
    pub image_tag: String,
    /// Source ranges allowed to reach the console load balancer; empty means anywhere.
    pub allow_cidrs: Vec<String>,
}

fn is_cidr(s: &str) -> bool {
    let Some((ip, bits)) = s.split_once('/') else {
        return false;
    };
    let Ok(bits) = bits.parse::<u8>() else {
        return false;
    };
    match ip.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(_)) => bits <= 32,
        Ok(std::net::IpAddr::V6(_)) => bits <= 128,
        Err(_) => false,
    }
}

fn plain(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

impl CloudSpec {
    pub fn region(&self) -> &str {
        self.region
            .as_deref()
            .unwrap_or_else(|| self.provider.default_region())
    }

    pub fn zone(&self) -> String {
        self.zone
            .clone()
            .unwrap_or_else(|| format!("{}-a", self.region()))
    }

    pub fn node_type(&self) -> &str {
        self.node_type
            .as_deref()
            .unwrap_or_else(|| self.provider.default_node_type())
    }

    pub fn validate(&self) -> Result<()> {
        let n = &self.name;
        let ok = (3..=24).contains(&n.len())
            && n.as_bytes()[0].is_ascii_lowercase()
            && !n.ends_with('-')
            && n.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !ok {
            bail!("cluster name '{n}' must be 3-24 characters: lowercase letters, digits and '-', starting with a letter");
        }
        if !(1..=MAX_NODES).contains(&self.nodes) {
            bail!("--nodes must be between 1 and {MAX_NODES}");
        }
        for (label, v) in [
            ("--region", self.region.as_deref()),
            ("--zone", self.zone.as_deref()),
            ("--node-type", self.node_type.as_deref()),
            ("--kubernetes-version", self.kubernetes_version.as_deref()),
            ("--project", self.project.as_deref()),
            ("--subscription", self.subscription.as_deref()),
        ] {
            if let Some(v) = v {
                if !plain(v) {
                    bail!("{label} '{v}' has characters that are not allowed");
                }
            }
        }
        match self.provider {
            Provider::Gcp if self.project.is_none() => {
                bail!("--project (the Google Cloud project ID) is required for gcp")
            }
            Provider::Azure if self.subscription.is_none() => bail!(
                "--subscription (the Azure subscription ID) is required for azure; it can also come from AZURE_SUBSCRIPTION_ID or ARM_SUBSCRIPTION_ID"
            ),
            _ => {}
        }
        if self.provider == Provider::Gcp {
            let zone = self.zone();
            if !zone.starts_with(&format!("{}-", self.region())) {
                bail!("zone '{zone}' is not inside region '{}'", self.region());
            }
        }
        if self.chart.trim().is_empty() {
            bail!("--chart is empty");
        }
        if !plain(&self.image_tag) {
            bail!("--image-tag '{}' is not a valid tag", self.image_tag);
        }
        for c in &self.allow_cidrs {
            if !is_cidr(c) {
                bail!("--allow-cidr '{c}' is not a CIDR such as 203.0.113.0/24");
            }
        }
        Ok(())
    }

    /// Terraform variables as the contents of `zorvia.auto.tfvars.json`.
    pub fn tfvars(&self) -> Value {
        let mut m = Map::new();
        m.insert("name".into(), json!(self.name));
        m.insert("region".into(), json!(self.region()));
        m.insert(self.provider.node_var().into(), json!(self.node_type()));
        m.insert("node_count".into(), json!(self.nodes));
        if let Some(v) = &self.kubernetes_version {
            m.insert("kubernetes_version".into(), json!(v));
        }
        match self.provider {
            Provider::Aws => {}
            Provider::Azure => {
                if let Some(s) = &self.subscription {
                    m.insert("subscription_id".into(), json!(s));
                }
            }
            Provider::Gcp => {
                if let Some(p) = &self.project {
                    m.insert("project".into(), json!(p));
                }
                m.insert("zone".into(), json!(self.zone()));
            }
        }
        Value::Object(m)
    }
}

/// Where a cluster's files live: `<root>/<name>/{tf/, kubeconfig, cloud.json}`.
#[derive(Debug, Clone)]
pub struct Paths {
    pub dir: PathBuf,
    pub tf: PathBuf,
    pub kubeconfig: PathBuf,
    pub record: PathBuf,
}

impl Paths {
    pub fn new(root: &Path, name: &str) -> Self {
        let dir = root.join(name);
        Self {
            tf: dir.join("tf"),
            kubeconfig: dir.join("kubeconfig"),
            record: dir.join("cloud.json"),
            dir,
        }
    }
}

/// `$ZORVIA_HOME/clouds`, else `~/.zorvia/clouds`.
pub fn default_root() -> Result<PathBuf> {
    if let Some(h) = std::env::var_os("ZORVIA_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(h).join("clouds"));
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or_else(|| anyhow!("cannot find your home directory; set ZORVIA_HOME"))?;
    Ok(PathBuf::from(home).join(".zorvia").join("clouds"))
}

/// One external command.
#[derive(Debug, Clone, PartialEq)]
pub struct Cmd {
    pub title: String,
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub cwd: Option<PathBuf>,
    /// Fed to the command's standard input (manifests, never secrets in arguments).
    pub stdin: Option<String>,
    /// A failure here does not stop the plan (cleanup steps).
    pub allow_fail: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Run(Cmd),
    /// Create the `zorvia-auth` Secret with a random admin password unless it exists; print the
    /// password once.
    AuthSecret {
        kubeconfig: PathBuf,
    },
    /// Wait for the console's load balancer address and print how to sign in.
    PrintAccess {
        kubeconfig: PathBuf,
    },
    /// Remove the cluster's local directory (after a successful destroy).
    RemoveDir(PathBuf),
}

impl Step {
    pub fn title(&self) -> String {
        match self {
            Step::Run(c) => c.title.clone(),
            Step::AuthSecret { .. } => {
                "Create the admin credentials Secret (kept if it exists)".into()
            }
            Step::PrintAccess { .. } => {
                "Wait for the console address and print how to sign in".into()
            }
            Step::RemoveDir(p) => format!("Remove {}", p.display()),
        }
    }

    /// The command line, for `--dry-run` output.
    pub fn display(&self) -> String {
        match self {
            Step::Run(c) => {
                let mut s = String::new();
                for (k, v) in &c.env {
                    s.push_str(&format!("{k}={v} "));
                }
                s.push_str(&c.program);
                for a in &c.args {
                    s.push(' ');
                    s.push_str(&shell_word(a));
                }
                if c.stdin.is_some() {
                    s.push_str("   (manifest on stdin)");
                }
                s
            }
            _ => String::new(),
        }
    }
}

fn shell_word(a: &str) -> String {
    if !a.is_empty()
        && a.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'-' | b'_' | b'.' | b'/' | b':' | b'=' | b',' | b'@' | b'%' | b'+'
                )
        })
    {
        a.to_string()
    } else {
        format!("'{}'", a.replace('\'', "'\\''"))
    }
}

fn cmd(title: &str, program: &str, args: &[&str]) -> Cmd {
    Cmd {
        title: title.into(),
        program: program.into(),
        args: args.iter().map(|s| s.to_string()).collect(),
        env: Vec::new(),
        cwd: None,
        stdin: None,
        allow_fail: false,
    }
}

fn kubectl(title: &str, kubeconfig: &Path, args: &[&str]) -> Cmd {
    let mut c = cmd(title, "kubectl", args);
    c.env = vec![("KUBECONFIG".into(), kubeconfig.display().to_string())];
    c
}

fn kubectl_stdin(title: &str, kubeconfig: &Path, manifest: String) -> Cmd {
    let mut c = kubectl(title, kubeconfig, &["apply", "-f", "-"]);
    c.stdin = Some(manifest);
    c
}

/// Fetch the cluster's credentials into `kubeconfig` with the cloud's own CLI.
fn kubeconfig_cmd(spec: &CloudSpec, kubeconfig: &Path) -> Cmd {
    let kc = kubeconfig.display().to_string();
    let title = "Fetch the cluster's kubeconfig";
    match spec.provider {
        Provider::Aws => cmd(
            title,
            "aws",
            &[
                "eks",
                "update-kubeconfig",
                "--name",
                &spec.name,
                "--region",
                spec.region(),
                "--kubeconfig",
                &kc,
            ],
        ),
        Provider::Azure => cmd(
            title,
            "az",
            &[
                "aks",
                "get-credentials",
                "--resource-group",
                &format!("{}-rg", spec.name),
                "--name",
                &spec.name,
                "--subscription",
                spec.subscription.as_deref().unwrap_or(""),
                "--file",
                &kc,
                "--overwrite-existing",
            ],
        ),
        Provider::Gcp => {
            let mut c = cmd(
                title,
                "gcloud",
                &[
                    "container",
                    "clusters",
                    "get-credentials",
                    &spec.name,
                    "--zone",
                    &spec.zone(),
                    "--project",
                    spec.project.as_deref().unwrap_or(""),
                ],
            );
            c.env = vec![("KUBECONFIG".into(), kc)];
            c
        }
    }
}

const NAMESPACE_MANIFEST: &str =
    "apiVersion: v1\nkind: Namespace\nmetadata:\n  name: zorvia-system\n";

/// A default `gp3` class on AWS, whose built-in default (`gp2`) is the old in-tree driver.
const AWS_GP3: &str = "apiVersion: storage.k8s.io/v1\nkind: StorageClass\nmetadata:\n  name: gp3\n  annotations:\n    storageclass.kubernetes.io/is-default-class: \"true\"\nprovisioner: ebs.csi.aws.com\nparameters:\n  type: gp3\nvolumeBindingMode: WaitForFirstConsumer\nallowVolumeExpansion: true\n";

fn helm_cmd(spec: &CloudSpec, kubeconfig: &Path) -> Cmd {
    let mut args: Vec<String> = [
        "upgrade",
        "--install",
        "zorvia",
        &spec.chart,
        "-n",
        NAMESPACE,
        "--set",
        "auth.existingSecret=zorvia-auth",
        "--set",
        &format!("image.repository={ZORVIA_IMAGE_REPO}"),
        "--set",
        &format!("image.tag={}", spec.image_tag),
        "--set",
        "image.pullPolicy=IfNotPresent",
        "--set",
        "labMode=false",
        "--set",
        "service.type=LoadBalancer",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for (i, c) in spec.allow_cidrs.iter().enumerate() {
        args.push("--set".into());
        args.push(format!("service.loadBalancerSourceRanges[{i}]={c}"));
    }
    args.extend(["--wait".into(), "--timeout".into(), "10m".into()]);
    Cmd {
        title: "Install Zorvia with Helm".into(),
        program: "helm".into(),
        args,
        env: vec![("KUBECONFIG".into(), kubeconfig.display().to_string())],
        cwd: None,
        stdin: None,
        allow_fail: false,
    }
}

/// Name of the Terraform program to run (`terraform`, else `tofu`).
pub fn terraform_program(exists: impl Fn(&str) -> bool) -> &'static str {
    if exists("terraform") || !exists("tofu") {
        "terraform"
    } else {
        "tofu"
    }
}

/// Everything `create` does, in order. Safe to re-run: every step is idempotent.
pub fn create_plan(spec: &CloudSpec, paths: &Paths, tf: &str) -> Vec<Step> {
    let kc = &paths.kubeconfig;
    let in_tf = |mut c: Cmd| {
        c.cwd = Some(paths.tf.clone());
        c
    };
    let mut steps = vec![
        Step::Run(in_tf(cmd(
            "Initialise Terraform",
            tf,
            &["init", "-input=false"],
        ))),
        Step::Run(in_tf(cmd(
            "Create the cluster (billable cloud resources)",
            tf,
            &["apply", "-auto-approve", "-input=false"],
        ))),
        Step::Run(kubeconfig_cmd(spec, kc)),
    ];
    if spec.provider == Provider::Aws {
        steps.push(Step::Run(kubectl_stdin(
            "Make gp3 the default storage class",
            kc,
            AWS_GP3.into(),
        )));
        let mut c = kubectl(
            "Un-default the old gp2 class",
            kc,
            &[
                "patch",
                "storageclass",
                "gp2",
                "-p",
                r#"{"metadata":{"annotations":{"storageclass.kubernetes.io/is-default-class":"false"}}}"#,
            ],
        );
        c.allow_fail = true;
        steps.push(Step::Run(c));
    }
    let kv = format!("https://github.com/kubevirt/kubevirt/releases/download/{KUBEVIRT_VERSION}");
    let cdi = format!(
        "https://github.com/kubevirt/containerized-data-importer/releases/download/{CDI_VERSION}"
    );
    steps.extend([
        Step::Run(kubectl(
            "Install the KubeVirt operator",
            kc,
            &[
                "apply",
                "--server-side",
                "--force-conflicts",
                "-f",
                &format!("{kv}/kubevirt-operator.yaml"),
            ],
        )),
        Step::Run(kubectl(
            "Wait for the KubeVirt CRD",
            kc,
            &[
                "wait",
                "--for=condition=Established",
                "crd/kubevirts.kubevirt.io",
                "--timeout=120s",
            ],
        )),
        Step::Run(kubectl(
            "Create the KubeVirt resource",
            kc,
            &[
                "apply",
                "--server-side",
                "--force-conflicts",
                "-f",
                &format!("{kv}/kubevirt-cr.yaml"),
            ],
        )),
        Step::Run(kubectl(
            "Wait for KubeVirt to be available",
            kc,
            &[
                "-n",
                "kubevirt",
                "wait",
                "kv/kubevirt",
                "--for=condition=Available",
                "--timeout=15m",
            ],
        )),
        Step::Run(kubectl(
            "Install the CDI operator",
            kc,
            &[
                "apply",
                "--server-side",
                "--force-conflicts",
                "-f",
                &format!("{cdi}/cdi-operator.yaml"),
            ],
        )),
        Step::Run(kubectl(
            "Wait for the CDI CRD",
            kc,
            &[
                "wait",
                "--for=condition=Established",
                "crd/cdis.cdi.kubevirt.io",
                "--timeout=120s",
            ],
        )),
        Step::Run(kubectl(
            "Create the CDI resource",
            kc,
            &[
                "apply",
                "--server-side",
                "--force-conflicts",
                "-f",
                &format!("{cdi}/cdi-cr.yaml"),
            ],
        )),
        Step::Run(kubectl(
            "Wait for CDI to be available",
            kc,
            &[
                "wait",
                "cdi/cdi",
                "--for=condition=Available",
                "--timeout=10m",
            ],
        )),
        Step::Run(kubectl_stdin(
            "Create the zorvia-system namespace",
            kc,
            NAMESPACE_MANIFEST.into(),
        )),
        Step::AuthSecret {
            kubeconfig: kc.clone(),
        },
        Step::Run(helm_cmd(spec, kc)),
        Step::PrintAccess {
            kubeconfig: kc.clone(),
        },
    ]);
    steps
}

/// Everything `delete` does. Workloads and volumes go first: a load balancer or a disk made by
/// the cluster is not in Terraform's state and would be left behind (and billed) otherwise.
pub fn delete_plan(paths: &Paths, tf: &str) -> Vec<Step> {
    let kc = &paths.kubeconfig;
    let best_effort = |c: Cmd| {
        let mut c = c;
        c.allow_fail = true;
        Step::Run(c)
    };
    let mut destroy = cmd(
        "Destroy the cluster and network",
        tf,
        &["destroy", "-auto-approve", "-input=false"],
    );
    destroy.cwd = Some(paths.tf.clone());
    vec![
        best_effort(kubectl(
            "Remove Zorvia and its load balancer",
            kc,
            &[
                "-n",
                NAMESPACE,
                "delete",
                "svc,deploy",
                "--all",
                "--ignore-not-found",
                "--timeout=5m",
            ],
        )),
        best_effort(kubectl(
            "Delete every VM",
            kc,
            &[
                "delete",
                "vm,vmi",
                "--all",
                "--all-namespaces",
                "--ignore-not-found",
                "--timeout=10m",
            ],
        )),
        best_effort(kubectl(
            "Delete every volume the cluster created",
            kc,
            &[
                "delete",
                "dv,pvc",
                "--all",
                "--all-namespaces",
                "--ignore-not-found",
                "--timeout=10m",
            ],
        )),
        Step::Run(destroy),
        Step::RemoveDir(paths.dir.clone()),
    ]
}

/// Read-only look at the cluster.
pub fn status_plan(paths: &Paths) -> Vec<Step> {
    let kc = &paths.kubeconfig;
    vec![
        Step::Run(kubectl("Nodes", kc, &["get", "nodes", "-o", "wide"])),
        Step::Run(kubectl(
            "KubeVirt and CDI",
            kc,
            &["get", "kubevirt,cdi", "-A"],
        )),
        Step::Run(kubectl(
            "Zorvia",
            kc,
            &["-n", NAMESPACE, "get", "deploy,svc,pods"],
        )),
        Step::Run(kubectl("Virtual machines", kc, &["get", "vm", "-A"])),
    ]
}

/// Programs a plan needs that are not found (`exists` looks them up on PATH).
pub fn missing_tools(steps: &[Step], exists: impl Fn(&str) -> bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in steps {
        if let Step::Run(c) = s {
            if c.program == "true" {
                continue;
            }
            // For Terraform the plan already holds the program that exists, if either does.
            if !exists(&c.program) && !out.contains(&c.program) {
                out.push(c.program.clone());
            }
        }
    }
    // The secret and access steps call kubectl.
    let needs_kubectl = steps
        .iter()
        .any(|s| matches!(s, Step::AuthSecret { .. } | Step::PrintAccess { .. }));
    if needs_kubectl && !exists("kubectl") && !out.contains(&"kubectl".to_string()) {
        out.push("kubectl".into());
    }
    out
}

/// Write the embedded Terraform and variables for `spec` under `paths.tf`.
pub fn write_terraform(spec: &CloudSpec, paths: &Paths) -> Result<()> {
    std::fs::create_dir_all(&paths.tf).with_context(|| format!("create {}", paths.tf.display()))?;
    for (name, body) in spec.provider.terraform_files() {
        std::fs::write(paths.tf.join(name), body)?;
    }
    std::fs::write(
        paths.tf.join("zorvia.auto.tfvars.json"),
        serde_json::to_string_pretty(&spec.tfvars())?,
    )?;
    Ok(())
}

/// What is remembered about a cluster between commands.
pub fn record(spec: &CloudSpec) -> Value {
    json!({
        "name": spec.name,
        "provider": spec.provider.as_str(),
        "region": spec.region(),
        "zone": if spec.provider == Provider::Gcp { Some(spec.zone()) } else { None },
        "project": spec.project,
        "subscription": spec.subscription,
        "node_type": spec.node_type(),
        "nodes": spec.nodes,
        "created_with": env!("CARGO_PKG_VERSION"),
    })
}

/// Rebuild a spec from `cloud.json` (for `delete`, which needs the same variables).
pub fn spec_from_record(v: &Value) -> Result<CloudSpec> {
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(String::from);
    Ok(CloudSpec {
        name: s("name").ok_or_else(|| anyhow!("cloud.json has no name"))?,
        provider: Provider::parse(
            &s("provider").ok_or_else(|| anyhow!("cloud.json has no provider"))?,
        )?,
        region: s("region"),
        zone: s("zone"),
        project: s("project"),
        subscription: s("subscription"),
        node_type: s("node_type"),
        nodes: v.get("nodes").and_then(Value::as_u64).unwrap_or(1) as u32,
        kubernetes_version: None,
        chart: "-".into(),
        image_tag: env!("CARGO_PKG_VERSION").into(),
        allow_cidrs: Vec::new(),
    })
}

// ---- running a plan -------------------------------------------------------------------------

fn on_path(program: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths).any(|d| d.join(program).is_file())
}

fn random_alnum(len: usize) -> String {
    use rand::Rng;
    const SET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut out = String::with_capacity(len);
    let mut buf = [0u8; 64];
    while out.len() < len {
        rand::rng().fill_bytes(&mut buf);
        for b in buf {
            // Reject the top of the range so every character is equally likely.
            if b < 248 && out.len() < len {
                out.push(SET[(b % 62) as usize] as char);
            }
        }
    }
    out
}

fn random_hex(bytes: usize) -> String {
    use rand::Rng;
    let mut buf = vec![0u8; bytes];
    rand::rng().fill_bytes(&mut buf);
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

/// The `zorvia-auth` Secret as a manifest (stringData), built so the password never appears in
/// a process argument list.
pub fn auth_secret_manifest(password: &str, jwt: &str) -> String {
    format!(
        "apiVersion: v1\nkind: Secret\nmetadata:\n  name: {AUTH_SECRET}\n  namespace: {NAMESPACE}\ntype: Opaque\nstringData:\n  admin-user: admin\n  admin-password: \"{password}\"\n  jwt-secret: \"{jwt}\"\n"
    )
}

fn run_cmd(c: &Cmd) -> Result<bool> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut p = Command::new(&c.program);
    p.args(&c.args);
    for (k, v) in &c.env {
        p.env(k, v);
    }
    if let Some(d) = &c.cwd {
        p.current_dir(d);
    }
    if c.stdin.is_some() {
        p.stdin(Stdio::piped());
    }
    let mut child = p.spawn().with_context(|| {
        format!(
            "could not start '{}' (is it installed and on PATH?)",
            c.program
        )
    })?;
    if let (Some(body), Some(mut si)) = (&c.stdin, child.stdin.take()) {
        si.write_all(body.as_bytes())?;
    }
    Ok(child.wait()?.success())
}

fn capture(c: Cmd) -> Result<(bool, String)> {
    use std::process::Command;
    let mut p = Command::new(&c.program);
    p.args(&c.args);
    for (k, v) in &c.env {
        p.env(k, v);
    }
    let out = p
        .output()
        .with_context(|| format!("could not start '{}'", c.program))?;
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).trim().to_string(),
    ))
}

/// Run the steps in order. Stops at the first failing step unless it is marked `allow_fail`.
pub fn run_plan(steps: &[Step]) -> Result<()> {
    let total = steps.len();
    for (i, step) in steps.iter().enumerate() {
        println!("\n[{}/{}] {}", i + 1, total, step.title());
        match step {
            Step::Run(c) => {
                if !run_cmd(c)? {
                    if c.allow_fail {
                        println!("  (failed, continuing: this step is best effort)");
                    } else {
                        bail!("step failed: {}\n  command: {}", c.title, step.display());
                    }
                }
            }
            Step::AuthSecret { kubeconfig } => {
                let probe = kubectl(
                    "probe",
                    kubeconfig,
                    &["-n", NAMESPACE, "get", "secret", AUTH_SECRET, "-o", "name"],
                );
                let (exists, _) = capture(probe).unwrap_or((false, String::new()));
                if exists {
                    println!("  Secret {AUTH_SECRET} already exists: kept, nothing printed. Read the current password with:\n  kubectl -n {NAMESPACE} get secret {AUTH_SECRET} -o jsonpath='{{.data.admin-password}}' | base64 -d");
                } else {
                    let password = random_alnum(24);
                    let manifest = auth_secret_manifest(&password, &random_hex(32));
                    let mut c = kubectl_stdin("create secret", kubeconfig, manifest);
                    c.title = "create secret".into();
                    if !run_cmd(&c)? {
                        bail!("could not create the {AUTH_SECRET} Secret");
                    }
                    println!("  admin user:     admin\n  admin password: {password}\n  (shown once; store it now. It is also in the Secret {AUTH_SECRET}.)");
                }
            }
            Step::PrintAccess { kubeconfig } => {
                let mut addr = String::new();
                for _ in 0..60 {
                    let c = kubectl(
                        "address",
                        kubeconfig,
                        &["-n", NAMESPACE, "get", "svc", "zorvia", "-o", "jsonpath={.status.loadBalancer.ingress[0].hostname}{.status.loadBalancer.ingress[0].ip}"],
                    );
                    if let Ok((true, out)) = capture(c) {
                        if !out.is_empty() {
                            addr = out;
                            break;
                        }
                    }
                    std::thread::sleep(std::time::Duration::from_secs(10));
                }
                if addr.is_empty() {
                    println!("  The load balancer has no address yet. Check: kubectl -n {NAMESPACE} get svc zorvia");
                } else {
                    println!("\n  Console: https://{addr}\n  The certificate is self-signed, so the browser will warn once.");
                }
            }
            Step::RemoveDir(p) => {
                std::fs::remove_dir_all(p).with_context(|| format!("remove {}", p.display()))?;
            }
        }
    }
    Ok(())
}

/// The tools a plan needs that are not installed.
pub fn missing_on_path(steps: &[Step]) -> Vec<String> {
    missing_tools(steps, on_path)
}

/// The Terraform program to use on this machine.
pub fn terraform_on_path() -> &'static str {
    terraform_program(on_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(p: Provider) -> CloudSpec {
        CloudSpec {
            name: "demo".into(),
            provider: p,
            region: None,
            zone: None,
            project: Some("my-proj".into()),
            subscription: Some("sub-123".into()),
            node_type: None,
            nodes: 2,
            kubernetes_version: None,
            chart: "charts/zorvia".into(),
            image_tag: "0.10.0".into(),
            allow_cidrs: vec![],
        }
    }

    fn paths() -> Paths {
        Paths::new(Path::new("/h/.zorvia/clouds"), "demo")
    }

    fn runs(steps: &[Step]) -> Vec<&Cmd> {
        steps
            .iter()
            .filter_map(|s| if let Step::Run(c) = s { Some(c) } else { None })
            .collect()
    }

    #[test]
    fn providers_parse_with_friendly_aliases_and_refuse_others() {
        assert_eq!(Provider::parse("AWS").unwrap(), Provider::Aws);
        assert_eq!(Provider::parse("google").unwrap(), Provider::Gcp);
        assert_eq!(Provider::parse(" az ").unwrap(), Provider::Azure);
        assert!(Provider::parse("oracle").is_err());
    }

    #[test]
    fn defaults_are_a_virtualization_capable_node_in_a_common_region() {
        assert_eq!(spec(Provider::Aws).node_type(), "c5.metal");
        assert_eq!(spec(Provider::Azure).region(), "eastus");
        assert_eq!(spec(Provider::Gcp).zone(), "us-central1-a");
        let mut g = spec(Provider::Gcp);
        g.region = Some("europe-west1".into());
        assert_eq!(g.zone(), "europe-west1-a");
    }

    #[test]
    fn names_and_counts_are_validated_before_anything_is_created() {
        for bad in [
            "ab",
            "1abc",
            "Abc",
            "my_cluster",
            "ends-",
            "this-name-is-much-too-long-for-it",
        ] {
            let mut s = spec(Provider::Aws);
            s.name = bad.into();
            assert!(s.validate().is_err(), "{bad}");
        }
        let mut s = spec(Provider::Aws);
        s.nodes = 0;
        assert!(s.validate().is_err());
        s.nodes = 21;
        assert!(s.validate().is_err());
        assert!(spec(Provider::Aws).validate().is_ok());
    }

    #[test]
    fn each_cloud_demands_its_own_identifier() {
        let mut g = spec(Provider::Gcp);
        g.project = None;
        assert!(g.validate().unwrap_err().to_string().contains("--project"));
        let mut a = spec(Provider::Azure);
        a.subscription = None;
        assert!(a
            .validate()
            .unwrap_err()
            .to_string()
            .contains("--subscription"));
        let mut z = spec(Provider::Gcp);
        z.zone = Some("asia-east1-a".into());
        assert!(z
            .validate()
            .unwrap_err()
            .to_string()
            .contains("not inside region"));
    }

    #[test]
    fn values_that_reach_a_command_line_cannot_carry_shell_or_flag_tricks() {
        for bad in ["a b", "x;rm", "$(id)", "--flag", "a/b", ""] {
            let mut s = spec(Provider::Aws);
            s.region = Some(bad.into());
            assert!(s.validate().is_err(), "{bad:?}");
        }
        let mut s = spec(Provider::Aws);
        s.allow_cidrs = vec!["10.0.0.0/8".into(), "2001:db8::/32".into()];
        assert!(s.validate().is_ok());
        s.allow_cidrs = vec!["10.0.0.0".into()];
        assert!(s.validate().is_err());
        s.allow_cidrs = vec!["10.0.0.0/33".into()];
        assert!(s.validate().is_err());
    }

    #[test]
    fn tfvars_use_each_clouds_own_variable_names() {
        let a = spec(Provider::Aws).tfvars();
        assert_eq!(a["node_instance_type"], "c5.metal");
        assert_eq!(a["node_count"], 2);
        assert!(a.get("project").is_none() && a.get("subscription_id").is_none());
        let z = spec(Provider::Azure).tfvars();
        assert_eq!(z["node_vm_size"], "Standard_D8s_v5");
        assert_eq!(z["subscription_id"], "sub-123");
        let g = spec(Provider::Gcp).tfvars();
        assert_eq!(g["node_machine_type"], "n2-standard-8");
        assert_eq!(g["project"], "my-proj");
        assert_eq!(g["zone"], "us-central1-a");
        let mut k = spec(Provider::Aws);
        k.kubernetes_version = Some("1.33".into());
        assert_eq!(k.tfvars()["kubernetes_version"], "1.33");
    }

    #[test]
    fn the_embedded_terraform_declares_every_variable_that_tfvars_sets() {
        for p in [Provider::Aws, Provider::Azure, Provider::Gcp] {
            let vars: String = p
                .terraform_files()
                .iter()
                .find(|(n, _)| *n == "variables.tf")
                .unwrap()
                .1
                .to_string();
            let mut s = spec(p);
            s.kubernetes_version = Some("1.33".into());
            for key in s.tfvars().as_object().unwrap().keys() {
                assert!(
                    vars.contains(&format!("variable \"{key}\"")),
                    "{} does not declare {key}",
                    p.as_str()
                );
            }
        }
    }

    #[test]
    fn create_runs_terraform_then_kubeconfig_then_kubevirt_cdi_and_zorvia_in_order() {
        let plan = create_plan(&spec(Provider::Aws), &paths(), "terraform");
        let titles: Vec<String> = plan.iter().map(Step::title).collect();
        let pos = |needle: &str| {
            titles
                .iter()
                .position(|t| t.contains(needle))
                .unwrap_or_else(|| panic!("{needle}"))
        };
        assert!(pos("Initialise Terraform") < pos("Create the cluster"));
        assert!(pos("Create the cluster") < pos("kubeconfig"));
        assert!(pos("kubeconfig") < pos("KubeVirt operator"));
        assert!(pos("Wait for KubeVirt") < pos("CDI operator"));
        assert!(pos("Wait for CDI") < pos("Secret"));
        assert!(pos("Secret") < pos("Install Zorvia"));
        assert!(pos("Install Zorvia") < pos("print how to sign in"));
        // Terraform runs in the cluster's own directory.
        let tf = runs(&plan)
            .into_iter()
            .find(|c| c.title.contains("Initialise"))
            .unwrap();
        assert_eq!(
            tf.cwd.as_deref(),
            Some(Path::new("/h/.zorvia/clouds/demo/tf"))
        );
    }

    #[test]
    fn kubevirt_and_cdi_are_pinned_not_floating() {
        let plan = create_plan(&spec(Provider::Gcp), &paths(), "terraform");
        let text: String = plan
            .iter()
            .map(Step::display)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains(&format!(
            "kubevirt/releases/download/{KUBEVIRT_VERSION}/kubevirt-operator.yaml"
        )));
        assert!(text.contains(&format!("download/{CDI_VERSION}/cdi-operator.yaml")));
        assert!(!text.contains("latest") && !text.contains("stable.txt"));
    }

    /// The KubeVirt CRD is bigger than the 256 KiB a client-side `kubectl apply` may store in its
    /// last-applied annotation ("metadata.annotations: Too long"), so these manifests must be
    /// applied server-side. Found by running the install on a real cluster; a plain apply fails
    /// after the cloud cluster already exists and is billing.
    #[test]
    fn kubevirt_and_cdi_manifests_are_applied_server_side() {
        for p in [Provider::Aws, Provider::Azure, Provider::Gcp] {
            let plan = create_plan(&spec(p), &paths(), "terraform");
            let manifests: Vec<_> = runs(&plan)
                .into_iter()
                .filter(|c| {
                    c.args.iter().any(|a| {
                        a.ends_with("kubevirt-operator.yaml")
                            || a.ends_with("kubevirt-cr.yaml")
                            || a.ends_with("cdi-operator.yaml")
                            || a.ends_with("cdi-cr.yaml")
                    })
                })
                .collect();
            assert_eq!(manifests.len(), 4, "{p:?}");
            for c in manifests {
                assert!(
                    c.args.iter().any(|a| a == "--server-side"),
                    "{p:?}: {:?}",
                    c.args
                );
            }
        }
    }

    #[test]
    fn every_kubectl_step_is_pinned_to_the_new_clusters_kubeconfig() {
        for p in [Provider::Aws, Provider::Azure, Provider::Gcp] {
            let plan = create_plan(&spec(p), &paths(), "terraform");
            for c in runs(&plan)
                .into_iter()
                .filter(|c| c.program == "kubectl" || c.program == "helm")
            {
                assert!(
                    c.env.iter().any(|(k, v)| k == "KUBECONFIG" && v == "/h/.zorvia/clouds/demo/kubeconfig"),
                    "{} would use the wrong cluster",
                    c.title
                );
            }
        }
    }

    #[test]
    fn kubeconfig_comes_from_the_right_cloud_cli() {
        let find = |p| {
            let plan = create_plan(&spec(p), &paths(), "terraform");
            runs(&plan)
                .into_iter()
                .find(|c| c.title.contains("kubeconfig"))
                .unwrap()
                .clone()
        };
        let a = find(Provider::Aws);
        assert_eq!((a.program.as_str(), a.args[0].as_str()), ("aws", "eks"));
        assert!(a.args.contains(&"us-east-1".to_string()));
        let z = find(Provider::Azure);
        assert_eq!(z.program, "az");
        assert!(z.args.contains(&"demo-rg".to_string()) && z.args.contains(&"sub-123".to_string()));
        let g = find(Provider::Gcp);
        assert_eq!(g.program, "gcloud");
        assert!(
            g.args.contains(&"my-proj".to_string())
                && g.args.contains(&"us-central1-a".to_string())
        );
        assert!(g.env.iter().any(|(k, _)| k == "KUBECONFIG"));
    }

    #[test]
    fn only_aws_gets_the_storage_class_step() {
        let has = |p| {
            create_plan(&spec(p), &paths(), "terraform")
                .iter()
                .any(|s| s.title().contains("gp3"))
        };
        assert!(has(Provider::Aws));
        assert!(!has(Provider::Azure) && !has(Provider::Gcp));
    }

    #[test]
    fn helm_installs_the_published_image_with_lab_mode_off_behind_a_load_balancer() {
        let plan = create_plan(&spec(Provider::Azure), &paths(), "terraform");
        let h = runs(&plan)
            .into_iter()
            .find(|c| c.program == "helm")
            .unwrap()
            .clone();
        let a = h.args.join(" ");
        assert!(a.contains("labMode=false") && a.contains("service.type=LoadBalancer"));
        assert!(
            a.contains("image.repository=ghcr.io/zyvorai/zorvia") && a.contains("image.tag=0.10.0")
        );
        assert!(a.contains("auth.existingSecret=zorvia-auth") && a.contains("--wait"));
        assert!(
            !a.contains("loadBalancerSourceRanges"),
            "no ranges unless asked"
        );
    }

    #[test]
    fn allowed_ranges_become_load_balancer_source_ranges() {
        let mut s = spec(Provider::Aws);
        s.allow_cidrs = vec!["203.0.113.0/24".into(), "198.51.100.7/32".into()];
        let plan = create_plan(&s, &paths(), "terraform");
        let h = runs(&plan)
            .into_iter()
            .find(|c| c.program == "helm")
            .unwrap()
            .clone();
        let a = h.args.join(" ");
        assert!(a.contains("service.loadBalancerSourceRanges[0]=203.0.113.0/24"));
        assert!(a.contains("service.loadBalancerSourceRanges[1]=198.51.100.7/32"));
    }

    #[test]
    fn delete_removes_vms_volumes_and_the_load_balancer_before_terraform_destroys() {
        let plan = delete_plan(&paths(), "terraform");
        let titles: Vec<String> = plan.iter().map(Step::title).collect();
        let pos = |n: &str| titles.iter().position(|t| t.contains(n)).unwrap();
        assert!(pos("load balancer") < pos("Destroy the cluster"));
        assert!(pos("Delete every VM") < pos("Destroy the cluster"));
        assert!(pos("every volume") < pos("Destroy the cluster"));
        assert!(matches!(plan.last().unwrap(), Step::RemoveDir(_)));
        // The cleanup is best effort (the cluster may already be gone); the destroy is not.
        for s in &plan {
            if let Step::Run(c) = s {
                assert_eq!(c.allow_fail, c.program == "kubectl", "{}", c.title);
            }
        }
    }

    #[test]
    fn the_secret_is_a_manifest_never_a_command_line() {
        let m = auth_secret_manifest("pw123", "abcdef");
        assert!(m.contains("admin-password: \"pw123\"") && m.contains("kind: Secret"));
        let plan = create_plan(&spec(Provider::Aws), &paths(), "terraform");
        for c in runs(&plan) {
            assert!(
                !c.args.iter().any(|a| a.contains("admin-password")),
                "{}",
                c.title
            );
        }
    }

    #[test]
    fn generated_credentials_have_the_right_shape() {
        let p = random_alnum(24);
        assert_eq!(p.len(), 24);
        assert!(p.bytes().all(|b| b.is_ascii_alphanumeric()));
        assert_ne!(p, random_alnum(24));
        let j = random_hex(32);
        assert_eq!(j.len(), 64);
        assert!(j.bytes().all(|b| b.is_ascii_hexdigit()));
    }

    #[test]
    fn missing_tools_names_what_to_install() {
        let plan = create_plan(&spec(Provider::Gcp), &paths(), "terraform");
        let have = |t: &str| t == "kubectl";
        let missing = missing_tools(&plan, have);
        assert!(missing.contains(&"terraform".to_string()));
        assert!(missing.contains(&"gcloud".to_string()));
        assert!(missing.contains(&"helm".to_string()));
        assert!(!missing.contains(&"kubectl".to_string()));
        assert!(missing_tools(&plan, |_| true).is_empty());
    }

    #[test]
    fn terraform_falls_back_to_opentofu() {
        assert_eq!(terraform_program(|t| t == "terraform"), "terraform");
        assert_eq!(terraform_program(|t| t == "tofu"), "tofu");
        assert_eq!(terraform_program(|_| false), "terraform");
        assert_eq!(terraform_program(|_| true), "terraform");
    }

    #[test]
    fn display_quotes_awkward_arguments() {
        let s = Step::Run(cmd("t", "kubectl", &["patch", "-p", "{\"a\":\"b c\"}"]));
        assert!(s.display().contains("'{\"a\":\"b c\"}'"));
    }

    #[test]
    fn terraform_and_variables_are_written_to_the_cluster_directory() {
        let dir = std::env::temp_dir().join(format!("zorvia-cloud-test-{}", std::process::id()));
        let p = Paths::new(&dir, "demo");
        write_terraform(&spec(Provider::Gcp), &p).unwrap();
        for f in [
            "versions.tf",
            "variables.tf",
            "main.tf",
            "outputs.tf",
            "zorvia.auto.tfvars.json",
        ] {
            assert!(p.tf.join(f).is_file(), "{f}");
        }
        let v: Value = serde_json::from_str(
            &std::fs::read_to_string(p.tf.join("zorvia.auto.tfvars.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(v["project"], "my-proj");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_record_round_trips_what_delete_needs() {
        let s = spec(Provider::Gcp);
        let r = spec_from_record(&record(&s)).unwrap();
        assert_eq!((r.provider, r.name.as_str()), (Provider::Gcp, "demo"));
        assert_eq!(r.project.as_deref(), Some("my-proj"));
        assert_eq!(r.zone(), "us-central1-a");
        assert_eq!(r.tfvars()["node_count"], 2);
    }

    #[cfg(unix)]
    #[test]
    fn the_runner_stops_on_a_failing_step_but_continues_past_best_effort_ones() {
        let ok = |t: &str| Step::Run(cmd(t, "true", &[]));
        let bad = |t: &str, allow: bool| {
            let mut c = cmd(t, "false", &[]);
            c.allow_fail = allow;
            Step::Run(c)
        };
        assert!(run_plan(&[ok("a"), bad("b", true), ok("c")]).is_ok());
        let err = run_plan(&[ok("a"), bad("boom", false), ok("c")])
            .unwrap_err()
            .to_string();
        assert!(err.contains("boom"), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn a_missing_program_is_reported_with_its_name() {
        let err = run_plan(&[Step::Run(cmd("x", "zorvia-no-such-tool", &[]))]).unwrap_err();
        assert!(format!("{err:#}").contains("zorvia-no-such-tool"));
    }

    #[cfg(unix)]
    #[test]
    fn manifests_reach_the_command_on_standard_input() {
        let dir = std::env::temp_dir().join(format!("zorvia-cloud-stdin-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("got");
        let mut c = cmd("cat", "sh", &["-c", &format!("cat > {}", out.display())]);
        c.stdin = Some("hello: manifest\n".into());
        run_plan(&[Step::Run(c)]).unwrap();
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "hello: manifest\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn remove_dir_deletes_the_clusters_files() {
        let dir = std::env::temp_dir().join(format!("zorvia-cloud-rm-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("tf")).unwrap();
        run_plan(&[Step::RemoveDir(dir.clone())]).unwrap();
        assert!(!dir.exists());
    }
}
