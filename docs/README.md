# Zorvia documentation

Start here: root [README.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/README.md) (hero, gallery, quick start) · live site [zyvorai.github.io/zyvor-zorvia](https://zyvorai.github.io/zyvor-zorvia/).

## Guides (moved from the root README)

| Doc | Topic |
|-----|--------|
| [guides/cloud-install.md](guides/cloud-install.md) | `zorvia cloud create`: a cluster with VMs and Zorvia on AWS, Azure or Google Cloud |
| [guides/how-zorvia-works.md](guides/how-zorvia-works.md) | Diagrams: what runs where, what a click does, VM states |
| [guides/dashboard.md](guides/dashboard.md) | The Dashboard donut, node capacity chart and VM list CPU trend |
| [getting-started.md](getting-started.md) | Install, Helm, first VM, ports, health/login/audit examples |
| [whats-inside.md](whats-inside.md) | Why Zorvia and every capability, grouped by job |
| [console-and-api.md](console-and-api.md) | Web console routes, WebSocket endpoints, Fabric HTTP API |
| [profiles-blueprints-templates.md](profiles-blueprints-templates.md) | 8 profiles, 5 blueprints, 38 templates |
| [day-2-ops.md](day-2-ops.md) | The everyday CLI loop |
| [operator-toolkit.md](operator-toolkit.md) | Drift, change plans, guest insight, golden images, Terraform, placement |
| [platform-surface.md](platform-surface.md) | Security, cost, tenancy, backup/DR, HA, automation, observability |
| [config-and-library.md](config-and-library.md) | VM config files and the Rust library |
| [develop.md](develop.md) | The make-first dev loop |
| [roadmap.md](roadmap.md) | Feature maturity and what is not shipped yet |
| [adopt-existing-kubevirt-cluster.md](adopt-existing-kubevirt-cluster.md) | Point Zorvia at an existing KubeVirt cluster, read-only first |
| [PRICING.md](PRICING.md) | Launch pricing, billing rules and examples |
| [SUPPORT_SCOPE.md](SUPPORT_SCOPE.md) | What paid support covers and excludes |
| [COMMERCIAL_FAQ.md](COMMERCIAL_FAQ.md) | Licensing, contracts and expiry questions |
| [COMMERCIAL_OFFERINGS.md](COMMERCIAL_OFFERINGS.md) | Offerings, quote → contract flow and API |

## Core

| Doc | Topic |
|-----|--------|
| [LAB.md](LAB.md) | Remote deploy, auth Secret, NodePort **30152**, `lab-smoke.sh` |
| [WEB_CONSOLE.md](WEB_CONSOLE.md) | SPA, Fabric HTTP API, console/VNC/SSH/pod WebSockets, Disk Images, hotplug, migration, Rook, RBAC, audit export |
| [IMAGE_UPLOAD.md](IMAGE_UPLOAD.md) | Disk image upload through the CDI upload proxy (Experimental) |
| [AUTOSCALER_LOOP.md](AUTOSCALER_LOOP.md) | Autoscaler reconcile loop, recommendation-only by default, decisions log and telemetry (Experimental) |
| [SAML.md](SAML.md) | SAML 2.0 SSO: metadata, login request, assertion validator; signature verification and login only in a build with the `saml` cargo feature (Experimental, no real IdP tested) |
| [VOLUME_ENCRYPTION.md](VOLUME_ENCRYPTION.md) | Envelope data keys for volumes wrapped by a local key, Vault Transit, AWS KMS or GCP KMS; guest LUKS with one-time tokens (Experimental) |
| [CERTIFICATE_LIFECYCLE.md](CERTIFICATE_LIFECYCLE.md) | Certificate inventory, expiry alerts and cert-manager renew (Experimental) |
| [DR_REPLICATION.md](DR_REPLICATION.md) | Durable DR replication pairs, RPO/RTO status, dry-run-first failover and failback (Experimental) |
| [CLI_REMOTE.md](CLI_REMOTE.md) | CLI for the API-backed experimental features: `zorvia dr / volume / rescue / certs / autoscaler / inventory pool` |
| [PODS.md](PODS.md) | Pods page: all-namespace inventory, Terminal.app logs + exec, WebSocket protocol, RBAC, audit |
| [RESOURCE_POOLS.md](RESOURCE_POOLS.md) | Resource pools: label-based VM groups, advisory limits, usage report, pool hierarchy (Experimental) |
| [RESCUE.md](RESCUE.md) | Rescue mode: offline hostname/SSH-key/enable-SSH via a Job-mounted disk (Beta); reset-password, install-packages, inspect (Experimental); GuestKit, RBAC, audit |
| [SUPPORT_MATRIX.md](SUPPORT_MATRIX.md) | Validated versions and measured E2E results; what is not validated |
| [DEVICES.md](DEVICES.md) | GPU / SR-IOV / host-device passthrough: create, preflight, inventory (Experimental) |
| [KEY_PROVIDER.md](KEY_PROVIDER.md) | Encrypting TOTP secrets at rest (local key, Vault Transit), rotation, 2FA reset |
| [TLS_ROTATION.md](TLS_ROTATION.md) | Certificate hot reload (cert-manager, rotated Secrets) |
| [GUEST_AGENT.md](GUEST_AGENT.md) | In-guest agent (GuestKit / qemu-guest-agent): install at creation, freeze fix, read-only guest views, snapshot hooks, drill probe |
| [MAINTENANCE.md](MAINTENANCE.md) | Pre-drain plan: what a node drain would do to each VM |
| [HA.md](HA.md) | Supported control-plane topology (one replica, or two on PostgreSQL), failover behaviour, node-loss test |
| [POSTGRES.md](POSTGRES.md) | PostgreSQL store: what moves (users, operations, audit, JSON documents), import from SQLite, limits (Beta) |
| [TENANCY.md](TENANCY.md) | Per-user namespace allow-lists |
| [OFFCLUSTER_BACKUP.md](OFFCLUSTER_BACKUP.md) | Encrypted, verified S3 backups, restore, recovery drills, retention (Atlas bucket target) |
| [VM_IMPORT.md](VM_IMPORT.md) | VMware import with h2kvm: waves, preflight, rollback |
| [ATLAS_INTEGRATION.md](ATLAS_INTEGRATION.md) | Atlas storage control plane integration |
| [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) | Console and site design rules: colour, state palette, layout, accessibility |
| [MCP.md](MCP.md) | MCP server: let AI assistants manage VMs with their own scoped token (opt-in) |
| [ASSISTANT.md](ASSISTANT.md) | In-console AI assistant: env vars, approval flow, limits (opt-in, off by default) |
| [AI.md](AI.md) | AI-assisted diagnosis |
| [FLEET.md](FLEET.md) | Live multi-cluster fleet inventory (Experimental) |
| [SCHEDULER_LEADERSHIP.md](SCHEDULER_LEADERSHIP.md) | Scheduler leadership safety (lease election) |
| [MANAGED_OPERATIONS.md](MANAGED_OPERATIONS.md) | Managed operations records |
| [DIAGNOSTIC_PRIVACY.md](DIAGNOSTIC_PRIVACY.md) | What diagnostic bundles redact and share |
| [BILLING_UNITS.md](BILLING_UNITS.md) | Billing units |
| [SUBSCRIPTION-MODEL.md](SUBSCRIPTION-MODEL.md) | Support subscriptions |
| [OIDC.md](OIDC.md) | Opt-in OIDC SSO (PKCE + token exchange + JWKS) |
| [OIDC_LAB.md](OIDC_LAB.md) | Lab IdP bake-off (Dex/Keycloak) |
| [FEATURE_MATURITY.md](FEATURE_MATURITY.md) | GA / Beta / Experimental / Model-only (`GET /api/v1/features`) |
| [PHASE5_ENTERPRISE.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/docs/PHASE5_ENTERPRISE.md) | Enterprise plan APIs (S3, Transiva, DR, GPU, fleet) |
| [UPGRADE.md](UPGRADE.md) | Backup and rollback, compatibility policy, 0.7.4 → 0.8.0 and 0.3.2 → 0.3.3+ operator notes |
| [OS_TEMPLATES.md](OS_TEMPLATES.md) | 38 OS templates |
| [INNOVATIVE_FEATURES.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/docs/INNOVATIVE_FEATURES.md) | Profiles, blueprints, health, recommendations |
| [THEME.md](THEME.md) | CLI/TUI theme |

## Day-2 ops

| Doc | Topic |
|-----|--------|
| [SNAPSHOTS.md](SNAPSHOTS.md) | Snapshot create/restore/retention, scheduled snapshots |
| [DISK_MANAGEMENT.md](DISK_MANAGEMENT.md) | Disks and volumes |
| [NETWORK_MANAGEMENT.md](NETWORK_MANAGEMENT.md) | Networking |
| [ADVANCED_FEATURES.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/docs/ADVANCED_FEATURES.md) | Platform `zorvia vm status` + advanced CLI |
| [GUEST_INSIGHT.md](GUEST_INSIGHT.md) | QEMU Guest Agent readiness |
| [GOLDEN_IMAGES.md](GOLDEN_IMAGES.md) | Golden images: Linux imports (containerdisks, CDI `image-bundle`), VM captures, Windows builds via Kryton; scan/sign gates (Experimental) |

## Drift, plan & inventory

| Doc | Topic |
|-----|--------|
| [VM_LINT.md](VM_LINT.md) | Offline VM manifest lint: live-migration blockers, ephemeral disks, secrets in cloud-init (`zorvia change lint`) |
| [RESEARCH-VM-PLATFORM-2026.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/docs/RESEARCH-VM-PLATFORM-2026.md) | Competitive research and ranked idea table (late 2026) |
| [DRIFT_GUARD.md](DRIFT_GUARD.md) | Semantic desired-vs-live drift (`zorvia change drift`) |
| [CHANGE_PLANNER.md](CHANGE_PLANNER.md) | Operational change plan (`zorvia change plan`) |
| [VCENTER_FEATURE_MATRIX.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/docs/VCENTER_FEATURE_MATRIX.md) | Inventory, activity, maintenance, placement |

## Integrations

| Doc | Topic |
|-----|--------|
| [KRYTON_INTEGRATION.md](KRYTON_INTEGRATION.md) | Windows via Kryton — Create VM wizard + `/app/windows` |
| [ATLAS_INTEGRATION.md](ATLAS_INTEGRATION.md) | Storage via Atlas — backend/RBD/object-store, DR, AI insights, governance, DataBridge |
| [TERRAFORM.md](TERRAFORM.md) | Terraform scaffold + Fabric API module |

## TUI

| Doc | Topic |
|-----|--------|
| [INTERACTIVE_TUI.md](INTERACTIVE_TUI.md) | Canonical interactive TUI guide |
| [INTERACTIVE_TUI_README.md](INTERACTIVE_TUI_README.md) | Pointer → interactive TUI |
| [TUI_FEATURES_DEMO.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/docs/TUI_FEATURES_DEMO.md) | Demo walkthrough notes |

## Presentations & social

| Doc | Topic |
|-----|--------|
| [client-presentations/](https://github.com/zyvorai/zyvor-zorvia/tree/main/docs/client-presentations) | HTML decks for client demos |
| [social/](https://github.com/zyvorai/zyvor-zorvia/blob/main/docs/social/README.md) | Share / OG card (1200×630) and LinkedIn/X card (1600×900) |

Also: [QUICK_REFERENCE.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/QUICK_REFERENCE.md), [DEVELOPMENT.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/DEVELOPMENT.md), [CHANGELOG.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/CHANGELOG.md), [CONTRIBUTING.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/CONTRIBUTING.md), [SECURITY.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/SECURITY.md).

## Lab at a glance

```text
https://<HOST>:30152/                 # UI (NodePort)
https://<HOST>:30152/api/v1/health
https://<HOST>:30152/api/v1/features
./scripts/deploy-remote.sh <host> sus --quick
ZORVIA_E2E_PASSWORD=… ./scripts/lab-smoke.sh
```

Full steps: [LAB.md](LAB.md).
