<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="brand/wordmark-dark.svg">
  <img src="brand/wordmark.svg" alt="Zorvia" height="56">
</picture>

**The control plane for KubeVirt VMs.** CLI, terminal UI, web console and AI assistants on one API.

[![CI](https://img.shields.io/github/actions/workflow/status/zyvorai/zyvor-zorvia/ci.yml?branch=main&style=flat-square&labelColor=0b0d14&label=CI)](https://github.com/zyvorai/zyvor-zorvia/actions)
[![License: Zyvor Production](https://img.shields.io/badge/License-Zyvor%20Production-3b49df?style=flat-square&labelColor=0b0d14)](LICENSE)
[![Version](https://img.shields.io/github/v/release/zyvorai/zyvor-zorvia?label=version&style=flat-square&color=3b49df&labelColor=0b0d14)](CHANGELOG.md)
[![KubeVirt-native](https://img.shields.io/badge/KubeVirt-native-3b49df?style=flat-square&labelColor=0b0d14)](https://kubevirt.io/)
[![Rust 1.89+](https://img.shields.io/badge/rust-1.89%2B-3b49df?style=flat-square&labelColor=0b0d14&logo=rust&logoColor=white)](https://www.rust-lang.org/)

[**Quickstart**](#quickstart) · [**Console**](#the-console) · [**AI assistants**](#built-for-ai-assistants) · [**Docs**](docs/README.md) · [**Site**](https://zyvorai.github.io/zyvor-zorvia/)

<img src="docs/social/zorvia-share-card-dark.png" alt="Zorvia: the control plane for KubeVirt VMs" width="100%">

</div>

KubeVirt gives you `VirtualMachine` objects. Zorvia gives you the platform around them: templates to create from, day-2 operations without downtime, authenticated access to the guest, real RBAC and quotas, and an audit trail. Every action reads and writes live cluster objects, never a parallel store that can drift (a few CLI groups are still [model only](#maturity)).

**38 OS templates** · **8 profiles, 5 blueprints** · **CLI · TUI · web · MCP on one API** · **Any KubeVirt cluster**

[![Book a demo](https://img.shields.io/badge/Book_a_demo-3b49df?style=for-the-badge)](https://zyvor.dev/schedule?utm_source=github&utm_medium=zorvia&utm_campaign=readme_hero)
[![30-day PoC](https://img.shields.io/badge/30--day_PoC-0b0d14?style=for-the-badge)](https://zyvor.dev/poc?utm_source=github&utm_medium=zorvia&utm_campaign=readme_hero)

---

## What you can do

| | |
|---|---|
| **Create** | Start from 38 named OS templates, 8 resource profiles or 5 multi-VM blueprints (LAMP, 3-tier, k8s-cluster, CI/CD, dev-stack) instead of hand-writing CRDs. [Details](docs/profiles-blueprints-templates.md) |
| **Operate** | Hotplug CPU, memory, disk and NIC, live migrate, snapshot and resize without downtime. `zorvia change lint`, `drift` and `plan` catch problems before they ship. [Day-2 commands](docs/day-2-ops.md) |
| **Reach** | Serial console, VNC and in-browser SSH with a real pty, over authenticated, permission-checked WebSockets. [Console and API](docs/console-and-api.md) |
| **Govern** | Admin, user and viewer roles, per-user [namespace allow-lists](docs/TENANCY.md), `ResourceQuota` and `NetworkPolicy`, opt-in OIDC SSO (Beta). Enforced on the server, not just in the UI. |
| **Prove** | A persistent audit trail with JSONL export for SIEM shippers, compliance posture against real VM specs, scheduled snapshots and verified off-cluster backups. [Backups](docs/OFFCLUSTER_BACKUP.md) |
| **Plan capacity** | Placement Advisor and Capacity Planning against real node capacity, a Resource Optimizer and Warm Pools. [Platform surface](docs/platform-surface.md) |

## What's new

**0.9.0 (2026-12-12), the console and agents release.** Images `ghcr.io/zyvorai/zorvia:0.9.0` and `:latest`, and a `zorvia-linux-amd64` binary, are on the [release page](https://github.com/zyvorai/zyvor-zorvia/releases). It is the first published image since 0.7.4, so it also carries everything from 0.8.0 and 0.8.1 ([changelog](CHANGELOG.md), [upgrade notes](docs/UPGRADE.md)).

- **A redesigned console**: new Zorvia mark, single-screen sign-in, a fleet-overview dashboard, a pill top bar with a command palette, a rebuilt VM list, one state palette across every page and a phone layout. Design rules: [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md).
- **A stronger MCP endpoint**: role-filtered tool lists, more read-only tools, `plan_change` previews, signed single-use approval tokens for destructive tools, resources and prompts, and an audit marker. [docs/MCP.md](docs/MCP.md)
- **An in-console AI assistant** (off by default, your own API key, server-side only): it can read freely, but every change waits for your explicit confirmation. [docs/ASSISTANT.md](docs/ASSISTANT.md)
- **Audit and operations**: adding or removing a VM port forward is now in the audit trail; the Helm chart can serve a stable certificate (`tls.existingSecret`, [docs/LAB.md](docs/LAB.md)) so browsers stop warning after every restart.
- An offline VM manifest lint (`zorvia change lint`, [docs/VM_LINT.md](docs/VM_LINT.md)), typed-name confirmation for irreversible deletes, Setura instead of Envoy Gateway as the Gateway API front door, and `remote-deploy.sh --uninstall` removing the Kubernetes deployment.

**0.8.0, the experimental-features release**: nine groups of opt-in Experimental features, each needing `ZORVIA_EXPERIMENTAL=1` and usually its own switch ([docs/FEATURE_MATURITY.md](docs/FEATURE_MATURITY.md)): disk image upload, an autoscaler loop (recommendation-only by default), SAML SSO (needs the `saml` cargo feature, not in the published image), rescue-mode extras, golden-image scan and sign gates, volume envelope encryption, DR replication pairs, resource pools and certificate lifecycle. They are verified by unit tests, mock servers and fake stores only; none has run against a live cluster, a real IdP or a real cloud KMS.

Older releases (0.4 to 0.7: backups and tenancy, HA, MCP, easy deploy): see the [changelog](CHANGELOG.md).

## Built for AI assistants

Zorvia speaks the [Model Context Protocol](https://modelcontextprotocol.io). Claude Desktop, Claude Code or your own agent can list, inspect, create, power-cycle and snapshot VMs through the opt-in `/api/mcp` endpoint or the `zorvia mcp` bridge.

- **No extra permissions.** Every tool call is replayed through the normal REST API with the caller's own token, so roles, namespaces, rate limits and audit are unchanged.
- **Off by default.** Set `ZORVIA_MCP_ENABLED=1`; withhold individual tools with `ZORVIA_MCP_DISABLE_TOOLS`.
- **Plan, then approve.** `plan_change` previews a change and issues a five-minute, single-use approval token for destructive tools.
- **Resources and prompts** for provisioning, diagnosing and right-sizing.

```bash
claude mcp add --transport http zorvia https://HOST:30152/api/mcp --header "x-api-key: $ZORVIA_TOKEN"
```

The in-console assistant uses the same tools and the same approval flow. Guide: [docs/MCP.md](docs/MCP.md) · [docs/ASSISTANT.md](docs/ASSISTANT.md).

---

## Adopting Zorvia

Zorvia is opinionated about one thing: VMs on KubeVirt, run like a platform. It works with any KubeVirt cluster, so your VMs stay ordinary `VirtualMachine` objects.

- **Existing KubeVirt cluster** — point Zorvia at it, read-only first: [adoption runbook](docs/adopt-existing-kubevirt-cluster.md). A 30-day trial is available on request from sales@zyvor.dev (a paid evaluation Order at no charge); production and any other use needs a paid Order under the Zyvor Production Licence v2.0.
- **Coming from VMware** — Zorvia has no production importer of its own. Use the Zyvor suite: [Transiva](https://github.com/zyvorai/zyvor-transiva) (export) → [h2kvm](https://github.com/zyvorai/zyvor-h2kvm) (convert, deploy) → [GuestKit](https://github.com/zyvorai/zyvor-guestkit) (assure) → Zorvia (operate).
- **Commercial support** — production support and SLAs by contract. Scope and terms are agreed with sales: [talk to sales](https://zyvor.dev/contact?intent=sales&utm_source=github&utm_medium=zorvia&utm_campaign=readme_edition), or [book a demo](https://zyvor.dev/schedule?utm_source=github&utm_medium=zorvia&utm_campaign=readme_edition).

> **Running this for a business?** Commercial support gives you support and SLAs you can put in a contract. [Book a demo](https://zyvor.dev/schedule?utm_source=github&utm_medium=zorvia&utm_campaign=readme_edition) or start a [30-day PoC](https://zyvor.dev/poc?utm_source=github&utm_medium=zorvia&utm_campaign=readme_edition) on a real cluster, then follow the [adoption runbook](docs/adopt-existing-kubevirt-cluster.md).

---

<a id="console-gallery"></a>

## The console

The web console is served by the same API on HTTPS NodePort **30152** (self-signed by default): `https://<HOST>:30152/app`. A fleet overview, a VM list with state filters, an in-browser console, live metrics, templates, pods, backups, the audit trail and about 60 more pages share one design system and work down to phone width.

<div align="center">

<img src="website/static/img/console-dashboard.jpg" alt="The Zorvia fleet overview" width="860">

</div>

| Dashboard | VM list | VM console |
|---|---|---|
| ![Dashboard](docs/screenshots/readme-dashboard.png) | ![VM list](docs/screenshots/readme-vms-list.png) | ![VM console](docs/screenshots/readme-vm-console.png) |

| VM metrics | Templates | Pods: exec |
|---|---|---|
| ![VM metrics](docs/screenshots/readme-vm-metrics.png) | ![Templates](docs/screenshots/readme-templates.png) | ![Pods exec](docs/screenshots/readme-pods-exec.png) |

*Screenshots use demo data (made-up VM and pod names), captured from the console running against its mock API.*

## How it fits together

![One Fabric API, three front ends, real objects every time](docs/ux/readme-how-it-works.jpg)

One Fabric API sits behind the CLI, the interactive TUI, the web console and the MCP endpoint, and every call ends in real Kubernetes objects: `VirtualMachine`, `VirtualMachineSnapshot`, `NetworkPolicy`, `ResourceQuota`, PVCs and DataVolumes. If a page shows a number, it came from the cluster. Diagram: [docs/whats-inside.md](docs/whats-inside.md).

What runs where, in your cluster:

![Zorvia architecture: clients reach one Zorvia pod; Zorvia talks to the Kubernetes API, KubeVirt and CDI in your cluster, keeps state on a volume or in PostgreSQL, and can send backups to an S3 or Azure store](docs/diagrams/architecture.svg)

The other two diagrams (what a click does, VM states) are on [How Zorvia works](docs/guides/how-zorvia-works.md).

---

## Install

One binary, one Helm chart — bring your own KubeVirt cluster. Requires Rust **1.89+**, a kubeconfig, and a cluster with **KubeVirt** (CDI optional for golden images / CDI clone).

```bash
git clone https://github.com/zyvorai/zyvor-zorvia.git && cd zyvor-zorvia
cargo install --path . --features web   # `web` is the default feature

# cluster install (needs openssl and kubectl): create the credentials, then install the published image
./scripts/create-auth-secret.sh                       # prints the admin password
helm upgrade --install zorvia charts/zorvia -n zorvia-system --create-namespace \
  -f charts/zorvia/values-lab.yaml --set auth.existingSecret=zorvia-auth \
  --set image.repository=ghcr.io/zyvorai/zorvia --set image.tag=0.9.0 --set image.pullPolicy=IfNotPresent
```

Production values: `charts/zorvia/values-production.yaml`. Lab remote deploy: [docs/LAB.md](docs/LAB.md). The in-pod certificate is self-signed and new at every pod start; for one that survives restarts use `tls.existingSecret` (same page).

### One command to a running console

From a checkout, with SSH access (and passwordless `sudo`) to a fresh Linux host:

```bash
# brand-new host: installs k3s + Cilium + KubeVirt + CDI + Setura, then runs Zorvia
./deploy/remote-deploy.sh <host> <user> --bootstrap --image

# host that already has a KubeVirt cluster: just (re)deploy the published image, ~1 minute
./deploy/remote-deploy.sh <host> <user> --image          # ghcr.io/zyvorai/zorvia:latest
./deploy/remote-deploy.sh <host> <user> --image=ghcr.io/zyvorai/zorvia:0.9.0   # pin a version (0.9.0 is the first image since 0.7.4)
```

Without `--image`, the machine running the script needs Node.js 24 (it builds the web console), and the host needs `apt-get` or `dnf` so the script can install the compiler and podman. With `--image`, nothing is compiled on the host and no `zorvia` CLI is installed there (use the `cargo install` above, or run the script without `--image`, which builds on the host and installs `/usr/local/bin/zorvia`). The script prints the console URL (`https://<host>:30152`) and the generated
admin password once, and exits non-zero unless `/api/v1/health` returns 200. Images are public on GHCR
(`ghcr.io/zyvorai/zorvia`), so no registry login is needed.

The password the script prints is stored in the `zorvia-auth` Secret and handed to the server as `ZORVIA_ADMIN_PASSWORD`, so it is a password you
provide and the console does not force a change; rotate it after first sign-in. Only when `ZORVIA_ADMIN_PASSWORD` is unset on a fresh database does the
server generate one (written to `bootstrap-admin-password` next to the auth database); that account must change its password at first sign-in, and
the console shows a change-password page until it does. Details: [SECURITY.md](SECURITY.md).

**Signing in later.** The password is not shown again after the first deploy, but it is always in the Secret. Copy it straight to the clipboard, so it never
lands in your terminal scrollback or shell history, then paste it into the sign-in page (user `admin`):

```bash
# macOS
kubectl -n zorvia-system get secret zorvia-auth -o jsonpath='{.data.admin-password}' | base64 -d | pbcopy
# Linux (X11: xclip; Wayland: wl-copy)
kubectl -n zorvia-system get secret zorvia-auth -o jsonpath='{.data.admin-password}' | base64 -d | xclip -selection clipboard
# the cluster is on another machine: run the same command there over ssh, and copy locally
ssh <user>@<host> "sudo k3s kubectl -n zorvia-system get secret zorvia-auth -o jsonpath='{.data.admin-password}' | base64 -d" | pbcopy
```

If you installed with a Secret of your own, use its name and keys (`auth.existingSecret`). Do not paste the password into chat tools, tickets or scripts you share;
for automation create a scoped API token instead (see [docs/MCP.md](docs/MCP.md)).

## Quickstart

Install as above, including the CLI (`cargo install`) and a kubeconfig, then profile → create → start → reach the guest. One real VM.

```bash
zorvia profile show database
zorvia vm create prod-db --template ubuntu-22.04 --cpus 6 --memory 16Gi --disk-size 200Gi
zorvia vm start prod-db
zorvia guest wait-ready prod-db --timeout 120
zorvia vm status prod-db --watch
zorvia blueprint deploy lamp --prefix myapp --start     # or a whole multi-VM stack
```

With a container-disk template like this one, the root disk is the image's own size and `--disk-size` sizes the blank data disk; neither survives a stop or restart. For data that must persist, boot from an existing PVC or DataVolume.

The web console is served on HTTPS NodePort **30152** (self-signed): `open https://<HOST>:30152/app`. Ports, the health/login/audit `curl` examples and the lab password Secret are in [Install and quick start](docs/getting-started.md#quick-start).

## Production support and services

Everything in this repository is under the Zyvor Production Licence v2.0, and it works without a subscription. Paid service contracts add support coverage and services (deployment, migration, training, managed operations) around it. They are not a software licence. A contract records what was purchased. It never stops VMs, disables APIs or blocks access to your data.

| Topic | Doc |
|---|---|
| Pricing (INR incl. GST in India, USD elsewhere), billing rules, examples | [docs/PRICING.md](docs/PRICING.md) · [docs/COMMERCIAL_FAQ.md](docs/COMMERCIAL_FAQ.md) · Buy / get a quote: [zyvor.dev/buy](https://zyvor.dev/buy) · sales@zyvor.dev |
| Offerings, quote → contract flow, API and maturity | [docs/COMMERCIAL_OFFERINGS.md](docs/COMMERCIAL_OFFERINGS.md) |
| What support covers, response targets and timers | [docs/SUPPORT_SCOPE.md](docs/SUPPORT_SCOPE.md) |
| Managed operations, access and remediation rules | [docs/MANAGED_OPERATIONS.md](docs/MANAGED_OPERATIONS.md) |
| What a diagnostic bundle contains and excludes | [docs/DIAGNOSTIC_PRIVACY.md](docs/DIAGNOSTIC_PRIVACY.md) |
| Billing unit and capacity records | [docs/BILLING_UNITS.md](docs/BILLING_UNITS.md) |

Delivery is phased. Catalog, quote requests, contracts and coverage are implemented (Beta). The other areas are documented as design and labelled as not yet available in each doc.

## Documentation

| Topic | Doc |
|---|---|
| Every guide, by area | [docs/README.md](docs/README.md) |
| Install, Helm, first VM, ports and API examples | [docs/getting-started.md](docs/getting-started.md) |
| Diagrams: what runs where, what a click does, VM states | [docs/guides/how-zorvia-works.md](docs/guides/how-zorvia-works.md) |
| The Dashboard: fleet donut, node capacity, CPU trend | [docs/guides/dashboard.md](docs/guides/dashboard.md) |
| Why Zorvia, and every capability | [docs/whats-inside.md](docs/whats-inside.md) |
| Web console routes and the Fabric HTTP API | [docs/console-and-api.md](docs/console-and-api.md) · [docs/WEB_CONSOLE.md](docs/WEB_CONSOLE.md) |
| Profiles, blueprints, templates | [docs/profiles-blueprints-templates.md](docs/profiles-blueprints-templates.md) · [docs/OS_TEMPLATES.md](docs/OS_TEMPLATES.md) |
| Day-2 commands and the operator toolkit | [docs/day-2-ops.md](docs/day-2-ops.md) · [docs/operator-toolkit.md](docs/operator-toolkit.md) |
| Security, cost, tenancy, DR, HA, automation | [docs/platform-surface.md](docs/platform-surface.md) |
| Validated versions, measured results, what is not validated | [docs/SUPPORT_MATRIX.md](docs/SUPPORT_MATRIX.md) |
| Per-user namespace restriction | [docs/TENANCY.md](docs/TENANCY.md) |
| Control-plane HA, PostgreSQL store, two replicas | [docs/HA.md](docs/HA.md) · [docs/POSTGRES.md](docs/POSTGRES.md) |
| In-guest agent: install, guest views, snapshot hooks | [docs/GUEST_AGENT.md](docs/GUEST_AGENT.md) |
| Verified off-cluster backup, restore, recovery drills | [docs/OFFCLUSTER_BACKUP.md](docs/OFFCLUSTER_BACKUP.md) |
| VMware import (h2kvm) and Atlas storage | [docs/VM_IMPORT.md](docs/VM_IMPORT.md) · [docs/ATLAS_INTEGRATION.md](docs/ATLAS_INTEGRATION.md) |
| Config file and the Rust library | [docs/config-and-library.md](docs/config-and-library.md) |
| Adopting an existing KubeVirt cluster | [docs/adopt-existing-kubevirt-cluster.md](docs/adopt-existing-kubevirt-cluster.md) |
| Feature maturity and roadmap | [docs/roadmap.md](docs/roadmap.md) · [docs/FEATURE_MATURITY.md](docs/FEATURE_MATURITY.md) |
| Lab deploy, pods, OIDC | [docs/LAB.md](docs/LAB.md) · [docs/PODS.md](docs/PODS.md) · [docs/OIDC_LAB.md](docs/OIDC_LAB.md) |
| Development | [docs/develop.md](docs/develop.md) · [DEVELOPMENT.md](DEVELOPMENT.md) · [QUICK_REFERENCE.md](QUICK_REFERENCE.md) |

## Project security

No `unsafe` on the product path. CORS off unless configured. TLS verification enforced. Console, VNC and SSH sockets are permission-checked, origin-checked and audited; users can be confined to namespaces; sign-in is throttled, MFA re-enrolment needs proof, and sessions can be revoked (`POST /api/v1/auth/logout`). Lab mode is off by default. Profile/blueprint storage blocks path traversal. API errors are sanitized; auth inputs bounded. Report privately via [GitHub Security Advisories](https://github.com/zyvorai/zyvor-zorvia/security/advisories) or `info@zyvor.dev` — [SECURITY.md](SECURITY.md).

## Maturity

**Roadmap:** a feature-maturity registry, not a marketing slide. Only **GA** and documented **Beta** paths are production promises: [docs/roadmap.md](docs/roadmap.md), or `GET /api/v1/features` on a running API. Full list: [docs/FEATURE_MATURITY.md](docs/FEATURE_MATURITY.md); validated versions and measured results: [docs/SUPPORT_MATRIX.md](docs/SUPPORT_MATRIX.md).

| Level | Meaning | Examples |
|---|---|---|
| **GA** | Real backend, persistence, RBAC, tests, upgrade path | VM lifecycle, snapshots and restore, live migration, web console and auth, audit trail |
| **Beta** | Operational with documented limitations | Helm chart, OIDC, PostgreSQL store and two replicas, off-cluster S3 backups, guest agent integration, pod ops, schedulers, Rook-Ceph and Atlas storage |
| **Experimental** | Behind `ZORVIA_EXPERIMENTAL=1`; no production promise | GPU/SR-IOV/NUMA, VMware import via h2kvm Jobs, fleet multi-cluster, golden-image pipeline, cross-cluster DR, DR replication pairs, resource pools, certificate lifecycle, volume encryption, disk image upload, autoscaler, SAML |
| **Model only** | Internal types / demos — not marketed as working | AI troubleshooting, incremental backup fields, and CLI commands that print sample or locally stored data without reading or changing a cluster or server: most of `automation`, `tenancy`, `cost` and `observability`, and some `security`, `backup`, `api`, `network` and `ha` subcommands ([exact list](src/cli/model_only.rs)) |

## Part of the Zyvor stack

| Product | Role next to Zorvia |
|---|---|
| **Zorvia** | KubeVirt VM platform: CLI, TUI and web console over one API |
| **[GuestKit](https://github.com/zyvorai/zyvor-guestkit)** | Offline VM assurance; Zorvia pins the GuestKit-based Zyvor guest agent (v1.3.4) for guest views and snapshot hooks |
| **[h2kvm](https://github.com/zyvorai/zyvor-h2kvm)** | VMware → KubeVirt conversion; Zorvia can run h2kvm import Jobs (Experimental, needs `ZORVIA_H2KVM_IMAGE`) |
| **[Atlas](https://github.com/zyvorai/zyvor-atlas)** | Storage control plane; optional integration gated on `ATLAS_URL` (Beta) |
| **[Kryton](https://github.com/zyvorai/zyvor-kryton)** | Windows workload control plane; backs the Create VM Windows wizard when `KRYTON_URL` is set |

→ [zyvor.dev](https://zyvor.dev)

## Get involved

- **Running this in production?** Production support and SLAs are available by contract; other Zyvor products are licensed separately. [Book a demo](https://zyvor.dev/schedule?utm_source=github&utm_medium=zorvia&utm_campaign=readme_footer) or start a [30-day PoC](https://zyvor.dev/poc?utm_source=github&utm_medium=zorvia&utm_campaign=readme_footer). Tell us your cluster size and what's on your [roadmap](docs/roadmap.md) list, and we'll tell you what's already possible today. Fallback: sales@zyvor.dev.
- **Evaluating it?** Clone it and run the [quickstart](#quickstart); every claim in this README maps to a route or command you can hit right now. Questions, bug reports and feature requests are welcome as [GitHub issues](https://github.com/zyvorai/zyvor-zorvia/issues); a [star on the repo](https://github.com/zyvorai/zyvor-zorvia) helps others find it.
- **Contributing code?** PRs welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).

## Support

A 30-day trial is available on request from sales@zyvor.dev (a paid evaluation Order at no charge); production and any other use needs a paid Order under the Zyvor Production Licence v2.0. If it helps you, you can donate any amount you like: <https://rzp.io/rzp/utwdYh3>. A donation is voluntary and supports development and maintenance. It is not a purchase: it buys no support, SLA, features, priority or license, and it is not tax-deductible (Zyvor AI Labs Private Limited is a company, not a charity). Zyvor Enterprise (supported releases, SLAs, a named contact and enterprise features) is separate: sales@zyvor.dev.

## License

**Free, with no order** ([Zorvia Free Use Addendum](FREE-USE-ADDENDUM.md)): evaluate on any number of nodes for 60 days (no production use), or run up to 3 nodes, production included. This applies where other text here says a paid order is needed.

Zorvia is source-available under the [Zyvor Production Licence v2.0](LICENSE). A 30-day trial is available on request from [sales@zyvor.dev](mailto:sales@zyvor.dev) (a paid evaluation Order at no charge); production and any other use needs a paid Order ([zyvor.dev/buy](https://zyvor.dev/buy)). See [NOTICE](NOTICE).

**Price:** INR 67,999 per node per year incl. 18% GST in India; US$686 per node per year excl. tax elsewhere. Buy: [zyvor.dev/buy](https://zyvor.dev/buy). Orders of USD 5,000 or more and quotes are invoiced in USD through Skydo.

**Zyvor Enterprise** adds what production teams ask for: supported releases, deployment and upgrade guidance, priority incident triage, a named technical contact and 24x7 critical intake. Plans and terms: [docs/SUBSCRIPTION-MODEL.md](docs/SUBSCRIPTION-MODEL.md) · [Pricing](https://zyvor.dev/pricing?utm_source=github&utm_medium=zorvia&utm_campaign=readme_license) · [sales@zyvor.dev](mailto:sales@zyvor.dev).

Built on [KubeVirt](https://kubevirt.io/) and [kube-rs](https://github.com/kube-rs/kube).

---

<div align="center">

### Run your KubeVirt VMs like a platform

[![Book a demo](https://img.shields.io/badge/Book_a_demo-0071e3?style=for-the-badge)](https://zyvor.dev/schedule?utm_source=github&utm_medium=zorvia&utm_campaign=readme_footer)
[![30-day PoC](https://img.shields.io/badge/Start_a_30--day_PoC-000000?style=for-the-badge)](https://zyvor.dev/poc?utm_source=github&utm_medium=zorvia&utm_campaign=readme_footer)
[![Pricing](https://img.shields.io/badge/Pricing-1d1d1f?style=for-the-badge)](https://zyvor.dev/pricing?utm_source=github&utm_medium=zorvia&utm_campaign=readme_footer)
[![Contact sales](https://img.shields.io/badge/Contact_sales-2997ff?style=for-the-badge)](mailto:sales@zyvor.dev?subject=Zorvia)
[![Star on GitHub](https://img.shields.io/github/stars/zyvorai/zyvor-zorvia?style=for-the-badge&logo=github&label=Star&color=2997ff)](https://github.com/zyvorai/zyvor-zorvia)

</div>
