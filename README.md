<div align="center">

# Zorvia

[![CI](https://img.shields.io/github/actions/workflow/status/zyvorai/zyvor-zorvia/ci.yml?branch=main&style=flat-square&labelColor=1d1d1f&label=CI)](https://github.com/zyvorai/zyvor-zorvia/actions)
[![License: Zyvor Production](https://img.shields.io/badge/License-Zyvor%20Production-0071e3?style=flat-square&labelColor=1d1d1f)](LICENSE)
[![Version](https://img.shields.io/github/v/release/zyvorai/zyvor-zorvia?label=version&style=flat-square&color=0071e3&labelColor=1d1d1f)](CHANGELOG.md)
[![KubeVirt-native](https://img.shields.io/badge/KubeVirt-native-0071e3?style=flat-square&labelColor=1d1d1f)](https://kubevirt.io/)
[![Rust 1.89+](https://img.shields.io/badge/rust-1.89%2B-0071e3?style=flat-square&labelColor=1d1d1f&logo=rust&logoColor=white)](https://www.rust-lang.org/)

[![Book a demo](https://img.shields.io/badge/Book_a_demo-0071e3?style=for-the-badge)](https://zyvor.dev/schedule?utm_source=github&utm_medium=zorvia&utm_campaign=readme_hero)
[![30-day PoC](https://img.shields.io/badge/30--day_PoC-000000?style=for-the-badge)](https://zyvor.dev/poc?utm_source=github&utm_medium=zorvia&utm_campaign=readme_hero)
[![Deploy](https://img.shields.io/badge/Deploy_with_one_Helm_chart-0a84ff?style=for-the-badge)](#quickstart)

[**Quickstart**](#quickstart) · [**Console**](#see-it-live) · [**Docs**](docs/README.md) · [**Star on GitHub**](https://github.com/zyvorai/zyvor-zorvia)

<img src="docs/social/zorvia-hero-dark.jpg" alt="Zorvia - Kubernetes VMs, run like a platform, not YAML." width="100%">

### Kubernetes VMs, run like a platform — not a pile of YAML.

**KubeVirt gives you `VirtualMachine` objects. Zorvia gives you the control plane around them.** CLI, interactive TUI and a signed-in web console — one API, live cluster objects, not a parallel mock store (some CLI groups are still [model only](#maturity)).

**38 OS templates** · **8 profiles, 5 blueprints** · **CLI · TUI · web, one API** · **Any KubeVirt cluster** · **Zyvor Production Licence v2.0**

</div>

---

## What's new

**Published image: 0.7.4 (checked 2026-12-03).** `ghcr.io/zyvorai/zorvia:latest` is the 0.7.4 image; no 0.8.0 or later image is published yet. Everything below about 0.8.0 and `main` needs a build from source (the `cargo install` under [Install](#install) for the CLI, `remote-deploy.sh` without `--image` for a server).

**On `main` since 0.8.0** ([changelog](CHANGELOG.md)): an offline VM manifest lint (`zorvia change lint`, [docs/VM_LINT.md](docs/VM_LINT.md)); console filtering, sorting and paging, typed-name confirmation for irreversible deletes and keyboard shortcuts; Setura instead of Envoy Gateway as the Gateway API front door; CLI commands that only exercise internal models now say so on stderr; and `remote-deploy.sh --uninstall` also removes the Kubernetes deployment.

**v0.8.0, the experimental-features release**: nine groups of Experimental features, all opt-in. Each needs `ZORVIA_EXPERIMENTAL=1`
and most also their own switch (named in [docs/FEATURE_MATURITY.md](docs/FEATURE_MATURITY.md)); an install that sets neither is unchanged.
They are verified by unit tests, mock servers and fake stores only: none has been run against a live cluster, a real IdP or a real cloud KMS.

- [Disk image upload](docs/IMAGE_UPLOAD.md) through the CDI upload proxy (CLI and web).
- [Autoscaler loop](docs/AUTOSCALER_LOOP.md): recommendation-only by default, with a read-only decisions log, telemetry from the metrics API or Prometheus, `zorvia autoscaler`, and an `/app/autoscaler` page.
- [SAML SSO](docs/SAML.md): signature verification exists only in a build with the `saml` cargo feature (off by default, not in the published image); otherwise login returns 501. Not tested against a real IdP.
- [Rescue mode](docs/RESCUE.md) extras: reset-password, install-packages, inspect (with `zorvia rescue`).
- Golden-image [scan and sign gates](docs/GOLDEN_IMAGES.md), including private registries and HTTP(S) sources.
- [Volume envelope encryption](docs/VOLUME_ENCRYPTION.md): local key, Vault Transit, AWS KMS and Google Cloud KMS wrappers (cloud KMS never tried against a real endpoint), plus guest LUKS with one-time-token key delivery (its unauthenticated redeem route needs a security review). The CSI driver does not consume the key.
- [DR replication pairs](docs/DR_REPLICATION.md) with failover and failback (`zorvia dr`).
- [Resource pools](docs/RESOURCE_POOLS.md): label-based VM groups with advisory limits (`zorvia inventory pool`).
- [Certificate lifecycle](docs/CERTIFICATE_LIFECYCLE.md): inventory, expiry alerts, cert-manager renew (`zorvia certs`).

Also new: scheduled per-VM snapshots with retention ([docs/SNAPSHOTS.md](docs/SNAPSHOTS.md)), and the CLI for these features ([docs/CLI_REMOTE.md](docs/CLI_REMOTE.md)).
Upgrade notes: [docs/UPGRADE.md](docs/UPGRADE.md).

**v0.7.0, the MCP release**: AI assistants (Claude Desktop/Code and other MCP clients) can list, create, power-cycle and snapshot VMs
through an opt-in `/api/mcp` endpoint or the `zorvia mcp` bridge, acting with their own scoped token ([docs/MCP.md](docs/MCP.md)).

**v0.6.0, the easy-deploy release**: Envoy Gateway replaces nginx, `remote-deploy.sh --bootstrap --image` takes a bare host to a running console
with no on-host build, and the published image now ships the web console ([changelog](CHANGELOG.md)).

**v0.5.0, the hardening release** ([changelog](CHANGELOG.md)): found by deploying a clean host and driving every page and the
VM, snapshot, backup and revert flows end to end. Small VMs (512 MB) create, a VM can be reverted more than once, rejected
snapshots and running-VM reverts say why instead of returning an opaque 500, the Create wizard no longer submits on Next, logins no
longer stall the API, and the Golden Images page adds Windows golden builds through Kryton.

**v0.4.0, the production-platform release:**

| Area | What shipped |
|---|---|
| Data protection you can prove | Encrypted off-cluster S3 backups with read-back verification, restore (including Block volumes), recovery drills, durable operations that survive restarts |
| Identity and tenancy | Namespace allow-lists for users and API tokens, TOTP secrets sealed at rest (local key or Vault Transit), OIDC group-to-role mapping, certificate hot reload |
| High availability (Beta) | PostgreSQL store (users, operations, audit, schedules, shared lockout) and a two-replica Helm profile (`values-ha.yaml`) |
| Guests | Zyvor guest agent (GuestKit v1.2.5) with application-consistent snapshots, read-only guest views, a Guest agent tab |
| Hardware (Experimental) | GPU/vGPU/SR-IOV passthrough, NUMA/hugepages/dedicated CPUs, permit/remove devices from the console |
| Upgrade note | The CLI is restructured into nested subcommands (breaking): `zorvia create` is now `zorvia vm create` |

## Why Zorvia

**Create** from a template or blueprint instead of hand-writing CRDs. **Operate** day-2 — hotplug, live migrate, snapshot — without downtime. **Reach** the guest over an authenticated console, VNC or SSH. **Govern** with real RBAC and quotas. **Prove** it afterward with an exportable audit trail. Full docs: [zyvorai.github.io/zyvor-zorvia](https://zyvorai.github.io/zyvor-zorvia/).

| When this happens… | Zorvia gives you… |
|---|---|
| Every new VM means hand-writing a `VirtualMachine` CRD | 38 named OS templates, 8 resource profiles and 5 multi-VM blueprints |
| Day-2 changes mean downtime or a careful `virtctl` session | CPU/memory/disk/NIC hotplug, live migration and disk resize, with `zorvia change drift` and `zorvia change plan` to catch problems first |
| Reaching the guest means handing out cluster credentials | Serial, VNC and in-browser SSH over authenticated, permission-checked WebSockets |
| Access control lives only in the UI | Server-side roles, per-user [namespace allow-lists](docs/TENANCY.md), `ResourceQuota` and `NetworkPolicy` — not client-only checks |
| The auditor asks who did what | A persistent audit DB and `GET /api/audit/export` (JSONL) for SIEM shippers |

| Step | Surface | What it does |
|------|---------|--------------|
| **1 · Create** | Templates · profiles · blueprints | 38 OS templates, workload profiles, multi-VM stacks — no hand-written VM CRDs |
| **2 · Day-2** | Hotplug · migrate · snapshot | CPU/memory/disk/NIC hotplug, live migration, snapshots, disk resize |
| **3 · Access** | Console · VNC · SSH | Authenticated WebSockets into the guest from the signed-in console |
| **4 · Guard** | RBAC · namespaces · quotas · NetworkPolicy | Server-side roles, per-user [namespace allow-lists](docs/TENANCY.md), `ResourceQuota`, `NetworkPolicy` — not client-only checks |
| **5 · Audit** | Trail · JSONL export | Persistent audit DB + `GET /api/audit/export` for SIEM shippers |

![Capabilities at a glance: Create, Day-2, Govern, Protect](docs/ux/readme-capabilities.jpg)

### What is in the box

<table>
<tr>
<td valign="top" width="33%">
<b>Ship it</b><br>
38 named OS templates, 8 resource profiles and 5 multi-VM blueprints (LAMP, 3-tier, k8s-cluster, CI/CD, dev-stack). No hand-written VM CRDs.<br>
<a href="docs/profiles-blueprints-templates.md">Profiles, blueprints, templates</a>
</td>
<td valign="top" width="33%">
<b>Run day-2 without downtime</b><br>
Hotplug CPU, memory, disk and NIC; live migration; disk resize. <code>zorvia change drift</code> and <code>zorvia change plan</code> catch problems before they ship.<br>
<a href="docs/day-2-ops.md">Day-2 commands</a>
</td>
<td valign="top" width="33%">
<b>Reach the guest</b><br>
Serial, VNC and in-browser SSH with a real pty, all over authenticated WebSockets, from the same signed-in console.<br>
<a href="docs/console-and-api.md">Web console and API</a>
</td>
</tr>
<tr>
<td valign="top" width="33%">
<b>Govern who can</b><br>
Admin, user and viewer accounts; server-side <code>ResourceQuota</code> and <code>NetworkPolicy</code> CRUD; opt-in OIDC SSO (Beta); opt-in MCP endpoint so AI assistants act with their own scoped token.<br>
<a href="docs/OIDC.md">OIDC SSO</a> · <a href="docs/MCP.md">MCP</a>
</td>
<td valign="top" width="33%">
<b>Prove it, protect it</b><br>
Persistent audit trail with JSONL export, compliance posture against actual VM specs (PCI-DSS, HIPAA, SOC2), VolumeSnapshots and scheduled backups.<br>
<a href="docs/whats-inside.md">What is inside</a>
</td>
<td valign="top" width="33%">
<b>Fit more VMs, spend less</b><br>
Placement Advisor and Capacity Planning against real Node capacity, a Resource Optimizer, and Warm Pools for burst capacity.<br>
<a href="docs/platform-surface.md">Platform surface</a>
</td>
</tr>
</table>

---

## Adopting Zorvia

Zorvia is opinionated about one thing: VMs on KubeVirt, run like a platform. It works with any KubeVirt cluster, so your VMs stay ordinary `VirtualMachine` objects.

- **Existing KubeVirt cluster** — point Zorvia at it, read-only first: [adoption runbook](docs/adopt-existing-kubevirt-cluster.md). A 30-day trial is available on request from sales@zyvor.dev (a paid evaluation Order at no charge); production and any other use needs a paid Order under the Zyvor Production Licence v2.0.
- **Coming from VMware** — Zorvia has no production importer of its own. Use the Zyvor suite: [Transiva](https://github.com/zyvorai/zyvor-transiva) (export) → [h2kvm](https://github.com/zyvorai/zyvor-h2kvm) (convert, deploy) → [GuestKit](https://github.com/zyvorai/zyvor-guestkit) (assure) → Zorvia (operate).
- **Commercial support** — production support and SLAs by contract. Scope and terms are agreed with sales: [talk to sales](https://zyvor.dev/contact?intent=sales&utm_source=github&utm_medium=zorvia&utm_campaign=readme_edition), or [book a demo](https://zyvor.dev/schedule?utm_source=github&utm_medium=zorvia&utm_campaign=readme_edition).

> **Running this for a business?** Commercial support gives you support and SLAs you can put in a contract. [Book a demo](https://zyvor.dev/schedule?utm_source=github&utm_medium=zorvia&utm_campaign=readme_edition) or start a [30-day PoC](https://zyvor.dev/poc?utm_source=github&utm_medium=zorvia&utm_campaign=readme_edition) on a real cluster, then follow the [adoption runbook](docs/adopt-existing-kubevirt-cluster.md).

---

<a id="console-gallery"></a>

## See it live

One continuous session on a real lab cluster (HTTPS NodePort **30152**) — dashboard → VM list → in-browser console → live metrics. Not mockups.

<div align="center">

<img src="docs/screenshots/readme-demo.gif" alt="Zorvia demo" width="860">

**Dashboard → VM list → open a VM's console → watch a real guest boot.** ~15–20s, no audio.

</div>

| Dashboard | VM list | VM console |
|---|---|---|
| ![Dashboard](docs/screenshots/readme-dashboard.png) | ![VM list](docs/screenshots/readme-vms-list.png) | ![VM console](docs/screenshots/readme-vm-console.png) |
| Cluster and VM overview from live objects | Every `VirtualMachine`, with power and status | In-browser console into a running guest |

| VM metrics | Templates | Pods: exec |
|---|---|---|
| ![VM metrics](docs/screenshots/readme-vm-metrics.png) | ![Templates](docs/screenshots/readme-templates.png) | ![Pods exec](docs/screenshots/readme-pods-exec.png) |
| Live metrics for one VM | Named OS templates to create from | An `exec -it` shell into a platform pod (admin-only, audited) |

---

## How it fits together

![One Fabric API, three front ends, real objects every time](docs/ux/readme-how-it-works.jpg)

One Fabric API sits behind the CLI, the interactive TUI and the web console, and every call ends in real Kubernetes objects: `VirtualMachine`, `VirtualMachineSnapshot`, `NetworkPolicy`, `ResourceQuota`, PVCs and DataVolumes. If a page shows a number, it came from the cluster. Diagram: [docs/whats-inside.md](docs/whats-inside.md).

---

## Install

One binary, one Helm chart — bring your own KubeVirt cluster. Requires Rust **1.89+**, a kubeconfig, and a cluster with **KubeVirt** (CDI optional for golden images / CDI clone).

```bash
git clone https://github.com/zyvorai/zyvor-zorvia.git && cd zyvor-zorvia
cargo install --path . --features web   # `web` is the default feature

# cluster install (needs openssl and kubectl): create the credentials, then install the published image (`latest` = 0.7.4)
./scripts/create-auth-secret.sh                       # prints the admin password
helm upgrade --install zorvia charts/zorvia -n zorvia-system --create-namespace \
  -f charts/zorvia/values-lab.yaml --set auth.existingSecret=zorvia-auth \
  --set image.repository=ghcr.io/zyvorai/zorvia --set image.tag=latest --set image.pullPolicy=IfNotPresent
```

Production values: `charts/zorvia/values-production.yaml`. Lab remote deploy: [docs/LAB.md](docs/LAB.md).

### One command to a running console

From a checkout, with SSH access (and passwordless `sudo`) to a fresh Linux host:

```bash
# brand-new host: installs k3s + Cilium + KubeVirt + CDI + Setura, then runs Zorvia
./deploy/remote-deploy.sh <host> <user> --bootstrap --image

# host that already has a KubeVirt cluster: just (re)deploy the published image, ~1 minute
./deploy/remote-deploy.sh <host> <user> --image          # ghcr.io/zyvorai/zorvia:latest
./deploy/remote-deploy.sh <host> <user> --image=ghcr.io/zyvorai/zorvia:0.8.1   # pin a version (there is no 0.8.0 image)
```

Without `--image`, the machine running the script needs Node.js 24 (it builds the web console), and the host needs `apt-get` or `dnf` so the script can install the compiler and podman. With `--image`, nothing is compiled on the host and no `zorvia` CLI is installed there (use the `cargo install` above, or run the script without `--image`, which builds on the host and installs `/usr/local/bin/zorvia`). The script prints the console URL (`https://<host>:30152`) and the generated
admin password once, and exits non-zero unless `/api/v1/health` returns 200. Images are public on GHCR
(`ghcr.io/zyvorai/zorvia`), so no registry login is needed.

The password the script prints is stored in the `zorvia-auth` Secret and handed to the server as `ZORVIA_ADMIN_PASSWORD`, so it is a password you
provide and the console does not force a change; rotate it after first sign-in. Only when `ZORVIA_ADMIN_PASSWORD` is unset on a fresh database does the
server generate one (written to `bootstrap-admin-password` next to the auth database); that account must change its password at first sign-in, and
the console shows a change-password page until it does. Details: [SECURITY.md](SECURITY.md).

<a id="quick-start"></a>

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

<a id="whats-inside"></a><a id="why-teams-pick-zorvia"></a><a id="platform-surface"></a><a id="day-2-commands"></a><a id="web-console--api"></a><a id="profiles--blueprints--templates"></a><a id="operator-toolkit"></a><a id="config--library"></a><a id="develop"></a><a id="roadmap"></a>

## Project security

No `unsafe` on the product path. CORS off unless configured. TLS verification enforced. Console, VNC and SSH sockets are permission-checked, origin-checked and audited; users can be confined to namespaces; sign-in is throttled, MFA re-enrolment needs proof, and sessions can be revoked (`POST /api/v1/auth/logout`). Lab mode is off by default. Profile/blueprint storage blocks path traversal. API errors are sanitized; auth inputs bounded. Report privately via [GitHub Security Advisories](https://github.com/zyvorai/zyvor-zorvia/security/advisories) or `info@zyvor.dev` — [SECURITY.md](SECURITY.md).

---

## Maturity

**Roadmap:** a feature-maturity registry, not a marketing slide. Only **GA** and documented **Beta** paths are production promises: [docs/roadmap.md](docs/roadmap.md), or `GET /api/v1/features` on a running API. Full list: [docs/FEATURE_MATURITY.md](docs/FEATURE_MATURITY.md); validated versions and measured results: [docs/SUPPORT_MATRIX.md](docs/SUPPORT_MATRIX.md).

| Level | Meaning | Examples |
|---|---|---|
| **GA** | Real backend, persistence, RBAC, tests, upgrade path | VM lifecycle, snapshots and restore, live migration, web console and auth, audit trail |
| **Beta** | Operational with documented limitations | Helm chart, OIDC, PostgreSQL store and two replicas, off-cluster S3 backups, guest agent integration, pod ops, schedulers, Rook-Ceph and Atlas storage |
| **Experimental** | Behind `ZORVIA_EXPERIMENTAL=1`; no production promise | GPU/SR-IOV/NUMA, VMware import via h2kvm Jobs, fleet multi-cluster, golden-image pipeline, cross-cluster DR, DR replication pairs, resource pools, certificate lifecycle, volume encryption, disk image upload, autoscaler, SAML |
| **Model only** | Internal types / demos — not marketed as working | AI troubleshooting, incremental backup fields, and CLI commands that print sample or locally stored data without reading or changing a cluster or server: most of `automation`, `tenancy`, `cost` and `observability`, and some `security`, `backup`, `api`, `network` and `ha` subcommands ([exact list](src/cli/model_only.rs)) |

---

## Part of the Zyvor stack

| Product | Role next to Zorvia |
|---|---|
| **Zorvia** | KubeVirt VM platform: CLI, TUI and web console over one API |
| **[GuestKit](https://github.com/zyvorai/zyvor-guestkit)** | Offline VM assurance; Zorvia pins the GuestKit-based Zyvor guest agent (v1.2.5) for guest views and snapshot hooks |
| **[h2kvm](https://github.com/zyvorai/zyvor-h2kvm)** | VMware → KubeVirt conversion; Zorvia can run h2kvm import Jobs (Experimental, needs `ZORVIA_H2KVM_IMAGE`) |
| **[Atlas](https://github.com/zyvorai/zyvor-atlas)** | Storage control plane; optional integration gated on `ATLAS_URL` (Beta) |
| **[Kryton](https://github.com/zyvorai/zyvor-kryton)** | Windows workload control plane; backs the Create VM Windows wizard when `KRYTON_URL` is set |

→ [zyvor.dev](https://zyvor.dev)

---

## Get involved

- **Running this in production?** Production support and SLAs are available by contract; other Zyvor products are licensed separately. [Book a demo](https://zyvor.dev/schedule?utm_source=github&utm_medium=zorvia&utm_campaign=readme_footer) or start a [30-day PoC](https://zyvor.dev/poc?utm_source=github&utm_medium=zorvia&utm_campaign=readme_footer). Tell us your cluster size and what's on your [roadmap](docs/roadmap.md) list, and we'll tell you what's already possible today. Fallback: sales@zyvor.dev.
- **Evaluating it?** Clone it and run the [quickstart](#quickstart); every claim in this README maps to a route or command you can hit right now. Questions, bug reports and feature requests are welcome as [GitHub issues](https://github.com/zyvorai/zyvor-zorvia/issues); a [star on the repo](https://github.com/zyvorai/zyvor-zorvia) helps others find it.
- **Contributing code?** PRs welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).

## Support

A 30-day trial is available on request from sales@zyvor.dev (a paid evaluation Order at no charge); production and any other use needs a paid Order under the Zyvor Production Licence v2.0. If it helps you, you can donate any amount you like: <https://rzp.io/rzp/utwdYh3>. A donation is voluntary and supports development and maintenance. It is not a purchase: it buys no support, SLA, features, priority or license, and it is not tax-deductible (Zyvor AI Labs Private Limited is a company, not a charity). Zyvor Enterprise (supported releases, SLAs, a named contact and enterprise features) is separate: sales@zyvor.dev.

## License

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
