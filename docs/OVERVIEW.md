# Zorvia overview

What Zorvia does, AI assistants, the console, how it fits together, support services and every guide.

[Back to the README](https://github.com/zyvorai/zyvor-zorvia/blob/main/README.md)

## What you can do

| | |
|---|---|
| **Create** | Start from 38 named OS templates, 8 resource profiles or 5 multi-VM blueprints (LAMP, 3-tier, k8s-cluster, CI/CD, dev-stack) instead of hand-writing CRDs. [Details](profiles-blueprints-templates.md) |
| **Operate** | Hotplug CPU, memory, disk and NIC, live migrate, snapshot and resize without downtime. `zorvia change lint`, `drift` and `plan` catch problems before they ship. [Day-2 commands](day-2-ops.md) |
| **Reach** | Serial console, VNC and in-browser SSH with a real pty, over authenticated, permission-checked WebSockets. [Console and API](console-and-api.md) |
| **Govern** | Admin, user and viewer roles, per-user [namespace allow-lists](TENANCY.md), `ResourceQuota` and `NetworkPolicy`, opt-in OIDC SSO (Beta). Enforced on the server, not just in the UI. |
| **Prove** | A persistent audit trail with JSONL export for SIEM shippers, compliance posture against real VM specs, scheduled snapshots and verified off-cluster backups. [Backups](OFFCLUSTER_BACKUP.md) |
| **Plan capacity** | Placement Advisor and Capacity Planning against real node capacity, a Resource Optimizer and Warm Pools. [Platform surface](platform-surface.md) |

## What's new

**On `main`, not yet released** (not in the 0.9.0 image; see the [changelog](https://github.com/zyvorai/zyvor-zorvia/blob/main/CHANGELOG.md) for the full list): an admin **Apps** page with undo, an expiry option and one-click Netra and Setura Gateway add-ons (add-ons are off by default and grant what amounts to cluster administrator, see the [chart README](https://github.com/zyvorai/zyvor-zorvia/blob/main/charts/zorvia/README.md)), `zorvia cloud` to build a cluster on AWS, Azure or Google Cloud ([guide](guides/cloud-install.md)), and Azure Blob off-cluster backups.

**0.9.0 (2026-12-12), the console and agents release.** Images `ghcr.io/zyvorai/zorvia:0.9.0` and `:latest`, and a `zorvia-linux-amd64` binary, are on the [release page](https://github.com/zyvorai/zyvor-zorvia/releases). It is the first published image since 0.7.4, so it also carries everything from 0.8.0 and 0.8.1 ([changelog](https://github.com/zyvorai/zyvor-zorvia/blob/main/CHANGELOG.md), [upgrade notes](UPGRADE.md)).

- **A redesigned console**: new Zorvia mark, single-screen sign-in, a fleet-overview dashboard, a pill top bar with a command palette, a rebuilt VM list, one state palette across every page and a phone layout. Design rules: [docs/DESIGN_SYSTEM.md](DESIGN_SYSTEM.md).
- **A stronger MCP endpoint**: role-filtered tool lists, more read-only tools, `plan_change` previews, signed single-use approval tokens for destructive tools, resources and prompts, and an audit marker. [docs/MCP.md](MCP.md)
- **An in-console AI assistant** (off by default, your own API key, server-side only): it can read freely, but every change waits for your explicit confirmation. [docs/ASSISTANT.md](ASSISTANT.md)
- **Audit and operations**: adding or removing a VM port forward is now in the audit trail; the Helm chart can serve a stable certificate (`tls.existingSecret`, [docs/LAB.md](LAB.md)) so browsers stop warning after every restart.
- An offline VM manifest lint (`zorvia change lint`, [docs/VM_LINT.md](VM_LINT.md)), typed-name confirmation for irreversible deletes, Setura instead of Envoy Gateway as the Gateway API front door, and `remote-deploy.sh --uninstall` removing the Kubernetes deployment.

**0.8.0, the experimental-features release**: nine groups of opt-in Experimental features, each needing `ZORVIA_EXPERIMENTAL=1` and usually its own switch ([docs/FEATURE_MATURITY.md](FEATURE_MATURITY.md)): disk image upload, an autoscaler loop (recommendation-only by default), SAML SSO (needs the `saml` cargo feature, not in the published image), rescue-mode extras, golden-image scan and sign gates, volume envelope encryption, DR replication pairs, resource pools and certificate lifecycle. They are verified by unit tests, mock servers and fake stores only; none has run against a live cluster, a real IdP or a real cloud KMS.

Older releases (0.4 to 0.7: backups and tenancy, HA, MCP, easy deploy): see the [changelog](https://github.com/zyvorai/zyvor-zorvia/blob/main/CHANGELOG.md).

## Built for AI assistants

Zorvia speaks the [Model Context Protocol](https://modelcontextprotocol.io). Claude Desktop, Claude Code or your own agent can list, inspect, create, power-cycle and snapshot VMs through the opt-in `/api/mcp` endpoint or the `zorvia mcp` bridge.

- **No extra permissions.** Every tool call is replayed through the normal REST API with the caller's own token, so roles, namespaces, rate limits and audit are unchanged.
- **Off by default.** Set `ZORVIA_MCP_ENABLED=1`; withhold individual tools with `ZORVIA_MCP_DISABLE_TOOLS`.
- **Plan, then approve.** `plan_change` previews a change and issues a five-minute, single-use approval token for destructive tools.
- **Resources and prompts** for provisioning, diagnosing and right-sizing.

```bash
claude mcp add --transport http zorvia https://HOST:30152/api/mcp --header "x-api-key: $ZORVIA_TOKEN"
```

The in-console assistant uses the same tools and the same approval flow. Guide: [docs/MCP.md](MCP.md) · [docs/ASSISTANT.md](ASSISTANT.md).

---

## Adopting Zorvia

Zorvia is opinionated about one thing: VMs on KubeVirt, run like a platform. It works with any KubeVirt cluster, so your VMs stay ordinary `VirtualMachine` objects.

- **Existing KubeVirt cluster** — point Zorvia at it, read-only first: [adoption runbook](adopt-existing-kubevirt-cluster.md). Under the [Free Use Addendum](https://github.com/zyvorai/zyvor-zorvia/blob/main/FREE-USE-ADDENDUM.md), evaluation is free for 60 days on any number of nodes (no production use), and use on up to 3 nodes for your own internal operations, production included, is free; beyond that a paid Order is needed.
- **Coming from VMware** — Zorvia has no production importer of its own. Use the Zyvor suite: [Transiva](https://github.com/zyvorai/zyvor-transiva) (export) → [h2kvm](https://github.com/zyvorai/zyvor-h2kvm) (convert, deploy) → [GuestKit](https://github.com/zyvorai/zyvor-guestkit) (assure) → Zorvia (operate).
- **Commercial support** — production support and SLAs by contract. Scope and terms are agreed with sales: [talk to sales](https://zyvor.dev/contact?intent=sales&utm_source=github&utm_medium=zorvia&utm_campaign=readme_edition).

---

<a id="console-gallery"></a>

## The console

The web console is served by the same API on HTTPS NodePort **30152** (self-signed by default): `https://<HOST>:30152/app`. A fleet overview, a VM list with state filters, an in-browser console, live metrics, templates, pods, backups, the audit trail and about 60 more pages share one design system and work down to phone width.

<div align="center">

<img src="../website/static/img/console-dashboard.jpg" alt="The Zorvia fleet overview" width="860">

</div>

| Dashboard | VM list | VM console |
|---|---|---|
| ![Dashboard](screenshots/readme-dashboard.png) | ![VM list](screenshots/readme-vms-list.png) | ![VM console](screenshots/readme-vm-console.png) |

| VM metrics | Templates | Pods: exec |
|---|---|---|
| ![VM metrics](screenshots/readme-vm-metrics.png) | ![Templates](screenshots/readme-templates.png) | ![Pods exec](screenshots/readme-pods-exec.png) |

*Screenshots use demo data (made-up names, documentation IP addresses), captured with `web/dev/screenshots.mjs` from the console running against its mock API. They show `main`, which can be ahead of the latest release.*

## How it fits together

![One Fabric API, three front ends, real objects every time](ux/readme-how-it-works.jpg)

One Fabric API sits behind the CLI, the interactive TUI, the web console and the MCP endpoint, and every call ends in real Kubernetes objects: `VirtualMachine`, `VirtualMachineSnapshot`, `NetworkPolicy`, `ResourceQuota`, PVCs and DataVolumes. If a page shows a number, it came from the cluster. Diagram: [docs/whats-inside.md](whats-inside.md).

What runs where, in your cluster:

![Zorvia architecture: clients reach one Zorvia pod; Zorvia talks to the Kubernetes API, KubeVirt and CDI in your cluster, keeps state on a volume or in PostgreSQL, and can send backups to an S3 or Azure store](diagrams/architecture.svg)

The other two diagrams (what a click does, VM states) are on [How Zorvia works](guides/how-zorvia-works.md).

---

## Production support and services

Everything in this repository is under the Zyvor Production Licence v2.0, and it works without a subscription. Paid service contracts add support coverage and services (deployment, migration, training, managed operations) around it. They are not a software licence. A contract records what was purchased. It never stops VMs, disables APIs or blocks access to your data.

| Topic | Doc |
|---|---|
| Pricing (INR incl. GST in India, USD elsewhere), billing rules, examples | [docs/PRICING.md](PRICING.md) · [docs/COMMERCIAL_FAQ.md](COMMERCIAL_FAQ.md) · Buy / get a quote: [zyvor.dev/buy](https://zyvor.dev/buy) · sales@zyvor.dev |
| Offerings, quote → contract flow, API and maturity | [docs/COMMERCIAL_OFFERINGS.md](COMMERCIAL_OFFERINGS.md) |
| What support covers, response targets and timers | [docs/SUPPORT_SCOPE.md](SUPPORT_SCOPE.md) |
| Managed operations, access and remediation rules | [docs/MANAGED_OPERATIONS.md](MANAGED_OPERATIONS.md) |
| What a diagnostic bundle contains and excludes | [docs/DIAGNOSTIC_PRIVACY.md](DIAGNOSTIC_PRIVACY.md) |
| Billing unit and capacity records | [docs/BILLING_UNITS.md](BILLING_UNITS.md) |

Delivery is phased. Catalog, quote requests, contracts and coverage are implemented (Beta). The other areas are documented as design and labelled as not yet available in each doc.

## Documentation

| Topic | Doc |
|---|---|
| Every guide, by area | [docs/README.md](README.md) |
| Install, Helm, first VM, ports and API examples | [docs/getting-started.md](getting-started.md) |
| Diagrams: what runs where, what a click does, VM states | [docs/guides/how-zorvia-works.md](guides/how-zorvia-works.md) |
| The Dashboard: tiles, capacity by node, CPU trend | [docs/guides/dashboard.md](guides/dashboard.md) |
| Why Zorvia, and every capability | [docs/whats-inside.md](whats-inside.md) |
| Web console routes and the Fabric HTTP API | [docs/console-and-api.md](console-and-api.md) · [docs/WEB_CONSOLE.md](WEB_CONSOLE.md) |
| Profiles, blueprints, templates | [docs/profiles-blueprints-templates.md](profiles-blueprints-templates.md) · [docs/OS_TEMPLATES.md](OS_TEMPLATES.md) |
| Day-2 commands and the operator toolkit | [docs/day-2-ops.md](day-2-ops.md) · [docs/operator-toolkit.md](operator-toolkit.md) |
| Security, cost, tenancy, DR, HA, automation | [docs/platform-surface.md](platform-surface.md) |
| Validated versions, measured results, what is not validated | [docs/SUPPORT_MATRIX.md](SUPPORT_MATRIX.md) |
| Per-user namespace restriction | [docs/TENANCY.md](TENANCY.md) |
| Control-plane HA, PostgreSQL store, two replicas | [docs/HA.md](HA.md) · [docs/POSTGRES.md](POSTGRES.md) |
| In-guest agent: install, guest views, snapshot hooks | [docs/GUEST_AGENT.md](GUEST_AGENT.md) |
| Verified off-cluster backup, restore, recovery drills | [docs/OFFCLUSTER_BACKUP.md](OFFCLUSTER_BACKUP.md) |
| VMware import (h2kvm) and Atlas storage | [docs/VM_IMPORT.md](VM_IMPORT.md) · [docs/ATLAS_INTEGRATION.md](ATLAS_INTEGRATION.md) |
| Config file and the Rust library | [docs/config-and-library.md](config-and-library.md) |
| Adopting an existing KubeVirt cluster | [docs/adopt-existing-kubevirt-cluster.md](adopt-existing-kubevirt-cluster.md) |
| Feature maturity and roadmap | [docs/roadmap.md](roadmap.md) · [docs/FEATURE_MATURITY.md](FEATURE_MATURITY.md) |
| Lab deploy, pods, OIDC | [docs/LAB.md](LAB.md) · [docs/PODS.md](PODS.md) · [docs/OIDC_LAB.md](OIDC_LAB.md) |
| Development | [docs/develop.md](develop.md) · [DEVELOPMENT.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/DEVELOPMENT.md) · [QUICK_REFERENCE.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/QUICK_REFERENCE.md) |

## Project security

No `unsafe` on the product path. CORS off unless configured. TLS verification enforced. Console, VNC and SSH sockets are permission-checked, origin-checked and audited; users can be confined to namespaces; sign-in is throttled, MFA re-enrolment needs proof, and sessions can be revoked (`POST /api/v1/auth/logout`). Lab mode is off unless set (the Helm chart's `values.yaml` sets `labMode: true`; set it to `false` outside a lab). Profile/blueprint storage blocks path traversal. API errors are sanitized; auth inputs bounded. Report privately via [GitHub Security Advisories](https://github.com/zyvorai/zyvor-zorvia/security/advisories) or `info@zyvor.dev` — [SECURITY.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/SECURITY.md).

## Part of the Zyvor stack

| Product | Role next to Zorvia |
|---|---|
| **Zorvia** | KubeVirt VM platform: CLI, TUI and web console over one API |
| **[GuestKit](https://github.com/zyvorai/zyvor-guestkit)** | Offline VM assurance; Zorvia pins the GuestKit-based Zyvor guest agent (v1.4.1) for guest views and snapshot hooks |
| **[h2kvm](https://github.com/zyvorai/zyvor-h2kvm)** | VMware → KubeVirt conversion; Zorvia can run h2kvm import Jobs (Experimental, needs `ZORVIA_H2KVM_IMAGE`) |
| **[Atlas](https://github.com/zyvorai/zyvor-atlas)** | Storage control plane; optional integration gated on `ATLAS_URL` (Beta) |
| **[Kryton](https://github.com/zyvorai/zyvor-kryton)** | Windows workload control plane; backs the Create VM Windows wizard when `KRYTON_URL` is set |

→ [zyvor.dev](https://zyvor.dev)
