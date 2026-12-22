---
title: Security hardening
sidebar_position: 7
---

# Security hardening

This page lists what to change before Zorvia faces real users, and what it does and does not protect on its own. It is written from the chart, the manifests and the server source. Where a safeguard is missing or off by default, it says so.

Zorvia is powerful by design: it can create VMs, open shells in pods and change cluster storage. Treat access to it like access to the cluster it manages.

## Checklist

| Do | Why | Where |
|---|---|---|
| Install with `labMode: false` and your own credentials | The chart default is `labMode: true`, which allows known passwords and a shared API key. | [Credentials](#credentials-and-lab-mode) |
| Keep the console off the public internet | Sign-in, the health probes and `/api/metrics` are reachable by anyone who reaches the port. | [Network exposure](#network-exposure) |
| Serve your own certificate | The built-in certificate is self-signed, and the Helm chart makes a new one at every pod start. | [TLS](#tls) |
| Turn on single sign-on or two-factor, and set a key provider | Two-factor secrets are stored in the clear without one. | [Identity](#identity-and-secrets-at-rest) |
| Give each tool its own API token with an expiry | Tokens without `expires_at` never expire. | [Administering Zorvia](administer.md#api-tokens) |
| Leave MCP, the assistant and experimental features off unless you need them | Each widens what a signed-in caller can do. | [Features that are off](#features-that-are-off-by-default) |
| Ship the audit trail to your log system | The default trail lives on the data volume. | [Audit](#audit) |

## Credentials and lab mode

`ZORVIA_LAB_MODE=1` is for a laptop or a lab. It allows a fixed admin password and a shared `ZORVIA_API_KEY` that carries full admin rights. Outside lab mode the server refuses to start with the known lab password or the known lab JWT secret, and it ignores `ZORVIA_API_KEY`.

For anything else:

- Set `labMode: false`, or install with `charts/zorvia/values-production.yaml`, which does.
- Supply credentials from a Secret: `auth.existingSecret`, holding `admin-user`, `admin-password` and `jwt-secret`. Never put them in chart values.
- Use a `jwt-secret` of at least 32 bytes. Outside lab mode a shorter one is rejected. `openssl rand -hex 32` gives a good one. If the secret is unset the server uses a random one that changes at every restart, which signs everyone out.
- `scripts/create-auth-secret.sh` makes the Secret with random values. **Running it again replaces them with new random ones**, which changes the admin password and ends every session. Run it once.
- Change the admin password after the first sign-in, and create named accounts for people instead of sharing it. See [Administering Zorvia](administer.md#user-accounts).

## Network exposure

The chart's default Service is a `NodePort` (30152) for lab use. For production:

- Use `service.type: ClusterIP` and reach Zorvia through an Ingress, a Gateway API route or an OpenShift Route. `values-production.yaml` does this with a Gateway API route and cert-manager.
- With a `LoadBalancer`, set `service.loadBalancerSourceRanges` to the networks that should reach it. Empty means any address.
- Three paths answer without a sign-in: `/api/readyz`, `/api/health` and `/api/v1/health`, and `/api/metrics`. The metrics are Prometheus text for the API process. Restrict who can reach the port rather than relying on sign-in.
- Enable the chart's `networkPolicy` (`values-production.yaml` does). **Know what it does:** ingress is limited to the API port, optionally from the sources in `networkPolicy.ingressFrom`. Egress is open to everything, because Zorvia must reach the Kubernetes API, DNS and your webhook targets. It narrows who can connect in; it does not limit where Zorvia can connect out.

## TLS

By default the Helm chart's init container makes a self-signed certificate **every time the pod starts**, so browsers show a warning and a saved exception stops working after a restart. (The raw manifests used by the deploy script keep their certificate on the data volume instead, but it is still self-signed.) Two fixes:

- Terminate TLS in front of Zorvia (Ingress, Gateway or Route) and set `tls.inPod: false`, as `values-production.yaml` does.
- Or serve your own certificate: create a `kubernetes.io/tls` Secret and set `tls.existingSecret`. The chart values show the `openssl` and `kubectl` commands. Rotation is in [TLS rotation](../TLS_ROTATION.md).

Turn on HSTS once the console is only ever served over HTTPS: set `ZORVIA_HSTS_MAX_AGE` (in seconds). It is off by default because browsers pin the host for that long.

## Identity and secrets at rest

- Prefer [single sign-on](../OIDC.md) ([SAML](../SAML.md) also works), and give people the lowest role that does the job: `viewer` to look, `user` to run VMs, `admin` only for administrators. Keep at least two admins, since the server will not remove the last one.
- Failed sign-ins are limited: 8 failures for a username in 15 minutes locks it for the rest of that window. See [Administering Zorvia](administer.md#sign-in-protection).
- Two-factor secrets cannot be hashed, so without a key provider they are stored in plain base32 in the user database. A copy of the database or a backup of the data volume then exposes them. Configure a [key provider](../KEY_PROVIDER.md), either a local key kept in a Kubernetes Secret or HashiCorp Vault Transit. Values are then sealed with AES-256-GCM and bound to their user.
- Back up the data volume and treat the backup like the secrets it contains: it holds users, password hashes, API-token hashes and the audit trail.
- For more than one replica use PostgreSQL ([HA](../HA.md), [PostgreSQL](../POSTGRES.md)); give the connection URL through `database.existingSecret`, not as a value.

## What Zorvia can do in your cluster

The chart creates a `ClusterRole`. In short it can create, change and delete KubeVirt VMs, snapshots and migrations, data volumes and PVCs, namespaces, pods' exec sessions, network and storage resources, and read most of the rest. Specifically:

- It can open a shell in pods (`pods/exec`). In the console that needs the `cluster.admin` permission and is audited.
- It can **write but not read** Secrets (`create`, `delete`, `patch`). That is for rescue-mode password resets, which are experimental.
- Two grants are off until you ask: `devices.managePermitted` (patch the KubeVirt resource to permit passthrough devices) and `rbac.rookBootstrap` (a near-cluster-admin account for installing Rook). Leave both off unless you use them.
- `rbac.scope` can restrict the grant to the release namespace. Features that act on other namespaces then stop working, so use it only if Zorvia manages just its own namespace.

Because of this, a stolen admin token or a compromised Zorvia pod is a serious event for the cluster, not just for Zorvia. The pod itself runs as a non-root user (10001), drops all Linux capabilities, blocks privilege escalation and uses the runtime default seccomp profile. The one exception is the certificate-making init container, which runs as root; `tls.inPod: false` removes it.

## Features that are off by default

| Feature | Setting | Note |
|---|---|---|
| MCP endpoint (`POST /api/mcp`) for AI assistants | `mcp.enabled` | Calls run with the caller's own token, so roles and audit still apply. Withhold risky tools with `mcp.disableTools`, for example `delete_vm`, `delete_snapshot`, `revert_snapshot`. |
| In-console AI assistant | `assistant.enabled` | The server calls an Anthropic-compatible API with a key from a Secret; the key never reaches the browser. Tools run with the signed-in user's permissions, and changes need the user's confirmation. |
| Experimental features | `ZORVIA_EXPERIMENTAL=1` (not set by the chart; it only exists if you add it through `extraEnv`) | No production promise. See [Feature maturity](../FEATURE_MATURITY.md). |

## Browser side

Every response carries `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Cache-Control: no-store`, a strict `Referrer-Policy` and a `Permissions-Policy` that turns off camera, microphone, geolocation and payment. Cross-origin requests are refused unless you list origins in `ZORVIA_CORS_ORIGINS`.

Two things to know:

- The console keeps its sign-in token in the browser's local storage, which is how it survives a reload. Script running in the page could read it, so keep browsers that sign in to Zorvia free of untrusted extensions.
- The server does not set a `Content-Security-Policy` header. If your gateway can add one, it is a useful extra layer.

## Webhooks

A webhook URL must be HTTPS and must not point to localhost, a private or internal address or the cloud metadata name, and the host name is checked when you save. Set `ZORVIA_WEBHOOK_ALLOWLIST` to limit deliveries to named hosts. The optional secret is a shared value in the `X-Zorvia-Webhook-Secret` header, not a signature, so verify it on the receiver and do not reuse it elsewhere. Details are in [Administering Zorvia](administer.md#alerts-and-webhooks).

## Audit

Every state-changing action is recorded with who did it. Read it with the `cluster.admin` permission, or export it as JSON lines. To keep a copy outside Zorvia, set `api.auditJsonlPath` for an append-only file a log shipper can read, and see the [audit export](../WEB_CONSOLE.md#audit-export). With more than one replica the JSON-lines file stays per replica, which is one reason the chart asks you to confirm `ha.acceptLocalState`.

## What this page does not cover

- Your cluster's own security: node access, the Kubernetes API, KubeVirt and the network between nodes.
- The guest operating systems inside your VMs.
- Anything not stated here: Zorvia has not had an independent security audit that this repository records.
