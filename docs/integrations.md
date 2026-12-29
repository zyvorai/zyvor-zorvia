---
title: Integration guide
sidebar_position: 1
---

# Integration guide

Zorvia is one API with several front doors. This page says what you can connect to it, how mature each piece is according to its own page, and where to read more. Status labels are copied from the linked pages; "not run live" means that page says so itself.

## Automate and script

| What | How | Status and notes |
|---|---|---|
| **REST API** | Everything the console does is an HTTP call under `/api`. See [REST API reference](reference/rest-api.md). | Core. `GET /api/openapi.json` (login required, on `main`, not in 0.9.0) covers part of the API, not every route. |
| **CLI** | `zorvia` talks to your kubeconfig, or to a Zorvia server for the "via the REST API" groups. See [CLI reference](reference/cli/index.md). | Core. Several groups are marked Experimental. |
| **Terraform** | `zorvia dev terraform-scaffold` generates a module that calls the same HTTP API. There is no published provider. See [Terraform](TERRAFORM.md). | Scaffold only. |
| **Webhooks** | Register URLs with `POST /api/webhooks`, remove with `DELETE /api/webhooks/{id}`, test with `POST /api/webhooks/{id}/test`. CLI: `zorvia api webhook-list` and `webhook-create`. Alert rules live under `/api/alerts/rules`. | Core API routes. |

## AI assistants

| What | How | Status |
|---|---|---|
| **MCP server** | `zorvia mcp` is a stdio bridge that lets an MCP-capable assistant drive a Zorvia API with the caller's own credential. See [MCP](MCP.md). | Documented in its page. |
| **Console assistant** | A chat panel in the web console, off by default. See [Assistant](ASSISTANT.md). | Optional. |
| **VM diagnosis** | `POST /api/vms/{name}/ai/diagnose`. See [AI](AI.md). | Preview, off by default. |

## Monitoring

- `GET /api/metrics` returns Prometheus text format for Zorvia itself (for example `zorvia_up`, `zorvia_build_info`). It is a public route, so scrape it without a token.
- `deploy/servicemonitor.yaml` is an **optional** Prometheus Operator `ServiceMonitor` that scrapes KubeVirt's `kubevirt_vmi_*` metrics from the virt-launcher pods. It is for VM metrics, not Zorvia's own, and needs the Prometheus Operator installed.

## Identity and secrets

| What | Notes |
|---|---|
| [OIDC](OIDC.md) | Opt-in sign-in through an OpenID Connect provider. |
| [SAML](SAML.md) | Opt-in with `ZORVIA_SAML_ENABLED=1`; works only in a build that includes the `saml` feature. Experimental. |
| [Key provider](KEY_PROVIDER.md) | Where TOTP secrets and similar keys are protected. |
| [Certificates](CERTIFICATE_LIFECYCLE.md) | Inventory and cert-manager renewal. Experimental; the page states it was not run against a live cluster. |

## Data and platform

| What | Notes |
|---|---|
| [PostgreSQL](POSTGRES.md) | Replaces the local SQLite stores; Beta, two active replicas supported with caveats. |
| [Off-cluster backup](OFFCLUSTER_BACKUP.md) | Sends backups to S3-compatible storage instead of leaving them as cluster-local snapshots. |
| [Atlas](ATLAS_INTEGRATION.md) | Optional separate storage control plane Zorvia can read from. |
| [Kryton](KRYTON_INTEGRATION.md) | Windows virtualization control plane that Zorvia fronts. |
| [Guest agent](GUEST_AGENT.md) | In-guest agent that gives Zorvia more than KubeVirt's own view of the guest. |
