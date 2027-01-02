<div align="center">

<img src="docs/assets/hero.svg" width="100%" alt="Zorvia: the control plane for KubeVirt VMs. CLI, terminal UI, web console and AI assistants.">

[![CI](https://github.com/zyvorai/zyvor-zorvia/actions/workflows/ci.yml/badge.svg)](https://github.com/zyvorai/zyvor-zorvia/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zyvorai/zyvor-zorvia?label=release&color=0071e3)](https://github.com/zyvorai/zyvor-zorvia/releases)
[![License: Zyvor Production Licence v2.0](https://img.shields.io/badge/license-Zyvor_Production_Licence_v2.0-0071e3)](LICENSE)

[Quickstart](#quickstart) &nbsp;·&nbsp; [Documentation](docs/README.md) &nbsp;·&nbsp; [Overview](docs/OVERVIEW.md) &nbsp;·&nbsp; [Website](https://zyvorai.github.io/zyvor-zorvia/)

</div>

**KubeVirt runs the VM. Zorvia gives your team everything around it.**

<a id="console-gallery"></a><a id="the-console"></a>

![The Zorvia fleet overview](website/static/img/console-dashboard.jpg)

KubeVirt gives you `VirtualMachine` objects. Zorvia gives you the platform around them: templates, day-2 operations, authenticated access to the guest, RBAC, quotas and an audit trail, on the live cluster objects (a few CLI groups are still [model only](#maturity)). The screenshot uses demo data against the console's mock API.

<a id="install"></a>

## Quickstart

Needs Rust 1.89+, a kubeconfig, `openssl`, `kubectl`, Helm and a cluster with **KubeVirt** (CDI optional).

```bash
git clone https://github.com/zyvorai/zyvor-zorvia.git && cd zyvor-zorvia
./scripts/create-auth-secret.sh                       # prints the admin password
helm upgrade --install zorvia charts/zorvia -n zorvia-system --create-namespace \
  -f charts/zorvia/values-lab.yaml --set auth.existingSecret=zorvia-auth \
  --set image.repository=ghcr.io/zyvorai/zorvia --set image.tag=0.10.0 --set image.pullPolicy=IfNotPresent
```

The console is at `https://<HOST>:30152/app` (self-signed certificate); sign in as `admin`. The CLI, a fresh-host deploy script and a first VM: [Install](docs/INSTALL.md).

## What you get

<table>
<tr>
<td width="33%" valign="top">

**Create**

Named OS templates, resource profiles and multi-VM blueprints. [Details](docs/profiles-blueprints-templates.md)

</td>
<td width="33%" valign="top">

**Operate**

Hotplug, live migration, snapshots and resize; lint, drift and plan checks. [Day-2](docs/day-2-ops.md)

</td>
<td width="33%" valign="top">

**Reach**

Serial console, VNC and in-browser SSH over permission-checked WebSockets.

</td>
</tr>
<tr>
<td width="33%" valign="top">

**Govern**

Roles, namespace allow-lists, quotas, network policy and opt-in OIDC (Beta). [Tenancy](docs/TENANCY.md)

</td>
<td width="33%" valign="top">

**Prove**

A persistent audit trail with JSONL export, scheduled snapshots and verified off-cluster backups. [Backups](docs/OFFCLUSTER_BACKUP.md)

</td>
<td width="33%" valign="top">

**AI assistants**

An opt-in MCP endpoint with the caller's own permissions; destructive tools need an approval token. [MCP](docs/MCP.md)

</td>
</tr>
</table>

## How it works

![Clients reach one Zorvia pod, which talks to the Kubernetes API, KubeVirt and CDI, keeps state on a volume or PostgreSQL, and can send backups to S3 or Azure](docs/diagrams/architecture.svg)

## Documentation

<a id="get-involved"></a>

| Topic | Pages |
|---|---|
| Start | [Install](docs/INSTALL.md) · [Overview](docs/OVERVIEW.md) · [All guides](docs/README.md) |
| Operate | [Day-2](docs/day-2-ops.md) · [HA](docs/HA.md) · [Support matrix](docs/SUPPORT_MATRIX.md) |
| Security | [Security policy](SECURITY.md) · [Tenancy](docs/TENANCY.md) |
| Project | [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Issues](https://github.com/zyvorai/zyvor-zorvia/issues) |

## Maturity

**Roadmap:** a feature-maturity registry, not a marketing slide. Only **GA** and documented **Beta** paths are production promises: [docs/roadmap.md](docs/roadmap.md), or `GET /api/v1/features` on a running API. Full list: [docs/FEATURE_MATURITY.md](docs/FEATURE_MATURITY.md); validated versions and measured results: [docs/SUPPORT_MATRIX.md](docs/SUPPORT_MATRIX.md).

| Level | Meaning | Examples |
|---|---|---|
| **GA** | Real backend, persistence, RBAC, tests, upgrade path | VM lifecycle, snapshots and restore, live migration, web console and auth, audit trail |
| **Beta** | Operational with documented limitations | Helm chart, OIDC, PostgreSQL store and two replicas, off-cluster S3 backups, guest agent integration, pod ops, schedulers, Rook-Ceph and Atlas storage |
| **Experimental** | Behind `ZORVIA_EXPERIMENTAL=1`; no production promise | GPU/SR-IOV/NUMA, VMware import via h2kvm Jobs, fleet multi-cluster, golden-image pipeline, cross-cluster DR, DR replication pairs, resource pools, certificate lifecycle, volume encryption, disk image upload, autoscaler, SAML |
| **Model only** | Internal types / demos — not marketed as working | AI troubleshooting, incremental backup fields, and CLI commands that print sample or locally stored data without reading or changing a cluster or server: most of `automation`, `tenancy`, `cost` and `observability`, and some `security`, `backup`, `api`, `network` and `ha` subcommands ([exact list](src/cli/model_only.rs)) |

## Licence

**Free** on up to 3 nodes for your own use, production included.\
**Free to evaluate** for 60 days on any number of nodes (not for production).\
**Anything else** needs a paid order: [pricing](https://zyvor.dev/pricing) · sales@zyvor.dev

Source-available under the [Zyvor Production Licence v2.0](LICENSE) with the
[Free Use Addendum](FREE-USE-ADDENDUM.md). Those files are the terms; this is a summary.
Earlier releases keep the licence they shipped with.

Built on [KubeVirt](https://kubevirt.io/) and [kube-rs](https://github.com/kube-rs/kube).
