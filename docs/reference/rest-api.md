---
title: REST API reference
sidebar_position: 2
---

# REST API reference

All routes are served under `/api` on the same address as the console. This table is generated from the server's router (`build_router` in `src/api/http_server.rs`) for **449 route registrations** in 61 groups, so it lists what exists; it does not describe request or response bodies. Regenerate it with `scripts/gen-reference-docs.py rest`; CI fails when it is stale. Bodies are JSON. `GET /api/openapi.json` serves an OpenAPI document built by `src/api/openapi.rs`; it describes VMs, templates, profiles, blueprints, snapshots, events, health and RDP, not every route in the table below.

## Authentication

Send one credential on every request except the public routes:

```bash
# sign in, then use the token
TOKEN=$(curl -sk -X POST https://<host>:<port>/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"username":"admin","password":"<password>"}' | jq -r .token)
curl -sk https://<host>:<port>/api/vms -H "Authorization: Bearer $TOKEN"
```

- `Authorization: Bearer <token>` (a session token from login or an API token), or the header `X-API-Key: <token>`.
- **API tokens** are created by an admin with `POST /api/v1/api-tokens`.
- `-k` is only needed while the server uses its self-signed certificate.

| Status | Meaning |
|---|---|
| 401 `UNAUTHORIZED` | Missing or invalid credential |
| 403 `FORBIDDEN` | The role lacks the permission; the message names it (`Missing permission: ...`) |
| 403 `PASSWORD_CHANGE_REQUIRED` | A generated bootstrap password must be changed first: `POST /api/v1/auth/password` |
| 503 `AUTH_STORE_UNAVAILABLE` | The user database is unreachable; retry after the `Retry-After` seconds. Do not sign the user out |

Responses are rate limited (default 1200 requests per minute). Request bodies are capped at 10 MiB; image upload has its own streaming route.

**Public routes (no credential):** `/api/v1/health`, `/api/health`, `/api/readyz`, `/api/metrics`, `/api/v1/auth/login`, `/api/v1/auth/providers`, `/api/v1/features`, `/api/v1/commercial/catalog`, `/api/v1/instance`, `/api/instance`, and the OIDC/SAML sign-in paths. Marked *public* below.

Marked *admin* below: restricted to the admin role.

## Permissions

Each request needs a permission, taken from the caller's role (or, for an API token, from its scopes, never more than the role allows):

| Role | Permissions |
|---|---|
| viewer | `vm.read` |
| user | `vm.read`, `vm.power`, `vm.create` |
| admin | all of the above plus `vm.delete`, `storage.admin`, `cluster.admin`, `users.admin` |

The server maps method and path to one permission (`required_permission` in `src/api/auth/permissions.rs`); a missing permission returns 403 `FORBIDDEN` naming it.

| Request | Needs |
|---|---|
| Most `GET` requests | any signed-in role |
| `GET` of the audit log, webhooks, `/operations`, `/vm-imports`, `/certificates`, `/volume-encryption`, off-cluster backups, `/v1/pods`, `/v1/namespaces`, `/v1/apps`, `/v1/devices`, resource pools, the maintenance plan, VM rescue, and the enterprise fleet, DR and autoscaler routes | `cluster.admin` |
| `GET` of a VM's logs, guest-agent data (`/guest/`) and AI diagnosis | `vm.power` |
| `/v1/users`, `/v1/api-tokens` and the `admin` sub-routes of commercial, support, services, managed and billing | `users.admin` |
| Start, stop, restart, pause, resume | `vm.power` |
| Create, update, clone, hotplug, snapshot create or revert, backup create, migrate, images, templates, data volumes | `vm.create` |
| Delete a VM, a snapshot or a backup | `vm.delete` |
| Storage and Atlas routes (`/storage/`, `/v1/atlas/`) | `storage.admin` |
| Webhooks, alerts, schedules, warm pools, network policies, backup policies, quotas, compliance, enterprise routes, and any other write not listed | `cluster.admin` |


WebSocket routes (outside `/api`, same authentication): `/ws/console/{name}`, `/ws/vnc/{name}`, `/ws/ssh/{name}`, `/ws/pods/{ns}/{name}/logs`, `/ws/pods/{ns}/{name}/exec`.

## Routes


### addons

| Method | Path | Access |
|---|---|---|
| GET | `/api/v1/addons` |  |
| DELETE | `/api/v1/addons/{id}` |  |
| POST | `/api/v1/addons/{id}/install` |  |

### adopt

| Method | Path | Access |
|---|---|---|
| GET | `/api/v1/adopt/report` |  |

### alerts

| Method | Path | Access |
|---|---|---|
| GET | `/api/alerts` |  |
| GET, POST | `/api/alerts/rules` |  |
| DELETE | `/api/alerts/rules/{id}` |  |
| POST | `/api/alerts/{id}/ai/explain` |  |
| POST | `/api/alerts/{id}/resolve` |  |
| POST | `/api/alerts/{id}/silence` |  |

### analytics

| Method | Path | Access |
|---|---|---|
| GET | `/api/analytics/top-vms` |  |

### api-tokens

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/v1/api-tokens` | admin |
| DELETE, POST | `/api/v1/api-tokens/{id}` | admin |

### apps

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/v1/apps` |  |
| GET | `/api/v1/apps/capabilities` |  |
| DELETE, PUT | `/api/v1/apps/{ns}/{name}` |  |
| GET | `/api/v1/apps/{ns}/{name}/events` |  |
| POST | `/api/v1/apps/{ns}/{name}/expiry` |  |
| POST | `/api/v1/apps/{ns}/{name}/expose` |  |
| GET | `/api/v1/apps/{ns}/{name}/pods` |  |
| POST | `/api/v1/apps/{ns}/{name}/restart` |  |
| POST | `/api/v1/apps/{ns}/{name}/scale` |  |
| POST | `/api/v1/apps/{ns}/{name}/start` |  |
| POST | `/api/v1/apps/{ns}/{name}/stop` |  |
| POST | `/api/v1/apps/{ns}/{name}/undo` |  |

### assistant

| Method | Path | Access |
|---|---|---|
| POST | `/api/v1/assistant/approve` |  |
| POST | `/api/v1/assistant/chat` |  |
| GET | `/api/v1/assistant/status` |  |

### atlas

| Method | Path | Access |
|---|---|---|
| POST | `/api/v1/atlas/ai/advisor` |  |
| GET | `/api/v1/atlas/ai/anomalies` |  |
| GET | `/api/v1/atlas/ai/incidents` |  |
| POST | `/api/v1/atlas/ai/what-if` |  |
| GET | `/api/v1/atlas/alerts` |  |
| POST | `/api/v1/atlas/alerts/evaluate` |  |
| POST | `/api/v1/atlas/alerts/{id}/ack` |  |
| POST | `/api/v1/atlas/alerts/{id}/resolve` |  |
| POST | `/api/v1/atlas/alerts/{id}/silence` |  |
| GET | `/api/v1/atlas/audit` |  |
| GET | `/api/v1/atlas/audit.csv` |  |
| GET, POST | `/api/v1/atlas/backends` |  |
| GET | `/api/v1/atlas/backends/summary` |  |
| DELETE | `/api/v1/atlas/backends/{id}` |  |
| POST | `/api/v1/atlas/backends/{id}/cordon` |  |
| POST | `/api/v1/atlas/backends/{id}/discover` |  |
| POST | `/api/v1/atlas/backends/{id}/uncordon` |  |
| POST | `/api/v1/atlas/backup-jobs` |  |
| GET | `/api/v1/atlas/backups` |  |
| DELETE, GET | `/api/v1/atlas/backups/{id}` |  |
| GET | `/api/v1/atlas/backups/{id}/download` |  |
| GET, POST | `/api/v1/atlas/buckets` |  |
| DELETE, GET | `/api/v1/atlas/buckets/{id}` |  |
| DELETE, GET | `/api/v1/atlas/buckets/{id}/objects` |  |
| GET | `/api/v1/atlas/buckets/{id}/objects/download-url` |  |
| POST | `/api/v1/atlas/buckets/{id}/objects/prune` |  |
| POST | `/api/v1/atlas/buckets/{id}/objects/upload-url` |  |
| GET | `/api/v1/atlas/buckets/{id}/stats` |  |
| GET | `/api/v1/atlas/ceph/df` |  |
| GET | `/api/v1/atlas/ceph/status` |  |
| GET | `/api/v1/atlas/chargeback` |  |
| GET | `/api/v1/atlas/clusters` |  |
| GET | `/api/v1/atlas/clusters/{id}/health` |  |
| GET | `/api/v1/atlas/databridge/cdc-streams` |  |
| GET | `/api/v1/atlas/databridge/cdc-streams/{id}` |  |
| GET | `/api/v1/atlas/databridge/cutovers` |  |
| GET | `/api/v1/atlas/databridge/edge-clusters` |  |
| DELETE, GET | `/api/v1/atlas/databridge/edge-clusters/{id}` |  |
| GET, POST | `/api/v1/atlas/databridge/object` |  |
| DELETE, GET | `/api/v1/atlas/databridge/object/{id}` |  |
| POST | `/api/v1/atlas/databridge/object/{id}/start` |  |
| GET, POST | `/api/v1/atlas/databridge/plans` |  |
| DELETE, GET | `/api/v1/atlas/databridge/plans/{id}` |  |
| POST | `/api/v1/atlas/databridge/plans/{id}/assess` |  |
| POST | `/api/v1/atlas/databridge/plans/{id}/cdc/restart` |  |
| POST | `/api/v1/atlas/databridge/plans/{id}/cdc/start` |  |
| POST | `/api/v1/atlas/databridge/plans/{id}/cdc/stop` |  |
| POST | `/api/v1/atlas/databridge/plans/{id}/cutover` |  |
| POST | `/api/v1/atlas/databridge/plans/{id}/full-load` |  |
| POST | `/api/v1/atlas/databridge/plans/{id}/provision` |  |
| POST | `/api/v1/atlas/databridge/plans/{id}/rollback` |  |
| POST | `/api/v1/atlas/databridge/plans/{id}/validate` |  |
| GET, POST | `/api/v1/atlas/databridge/sources` |  |
| DELETE, GET | `/api/v1/atlas/databridge/sources/{id}` |  |
| POST | `/api/v1/atlas/databridge/sources/{id}/discover` |  |
| GET | `/api/v1/atlas/databridge/validations` |  |
| POST | `/api/v1/atlas/dr/failover` |  |
| GET | `/api/v1/atlas/dr/mirrors` |  |
| POST | `/api/v1/atlas/dr/mirrors/{id}/demote` |  |
| POST | `/api/v1/atlas/dr/mirrors/{id}/promote` |  |
| POST | `/api/v1/atlas/dr/mirrors/{id}/rpo` |  |
| GET, POST | `/api/v1/atlas/dr/peers` |  |
| DELETE | `/api/v1/atlas/dr/peers/{id}` |  |
| GET | `/api/v1/atlas/dr/preflight` |  |
| GET | `/api/v1/atlas/dr/status` |  |
| GET | `/api/v1/atlas/events` |  |
| GET | `/api/v1/atlas/jobs` |  |
| GET | `/api/v1/atlas/jobs/{id}` |  |
| POST | `/api/v1/atlas/jobs/{id}/cancel` |  |
| GET, POST | `/api/v1/atlas/maintenance` |  |
| GET | `/api/v1/atlas/maintenance/orphans` |  |
| GET | `/api/v1/atlas/metrics/ceph` |  |
| GET | `/api/v1/atlas/metrics/forecast` |  |
| GET | `/api/v1/atlas/metrics/history` |  |
| GET | `/api/v1/atlas/metrics/summary` |  |
| GET | `/api/v1/atlas/osds` |  |
| POST | `/api/v1/atlas/osds/{id}/in` |  |
| POST | `/api/v1/atlas/osds/{id}/out` |  |
| POST | `/api/v1/atlas/osds/{id}/reweight` |  |
| GET | `/api/v1/atlas/policies` |  |
| GET | `/api/v1/atlas/policy-drift` |  |
| GET | `/api/v1/atlas/pools` |  |
| GET, POST | `/api/v1/atlas/rbd-images` |  |
| DELETE | `/api/v1/atlas/rbd-images/{pool}/{image}` |  |
| POST | `/api/v1/atlas/rbd-images/{pool}/{image}/clone` |  |
| POST | `/api/v1/atlas/rbd-images/{pool}/{image}/flatten` |  |
| POST | `/api/v1/atlas/rbd-images/{pool}/{image}/migrate` |  |
| POST | `/api/v1/atlas/rbd-images/{pool}/{image}/qos` |  |
| POST | `/api/v1/atlas/rbd-images/{pool}/{image}/resize` |  |
| POST | `/api/v1/atlas/rbd-images/{pool}/{image}/rollback` |  |
| GET, POST | `/api/v1/atlas/rbd-images/{pool}/{image}/snapshots` |  |
| DELETE | `/api/v1/atlas/rbd-images/{pool}/{image}/snapshots/{snap}` |  |
| POST | `/api/v1/atlas/rbd-usage/refresh` |  |
| POST | `/api/v1/atlas/restore-jobs` |  |
| GET | `/api/v1/atlas/schedules` |  |
| DELETE | `/api/v1/atlas/schedules/{id}` |  |
| GET | `/api/v1/atlas/status` |  |
| GET | `/api/v1/atlas/storage-classes` |  |
| GET | `/api/v1/atlas/tenants` |  |
| GET | `/api/v1/atlas/tenants/{id}/policies` |  |
| DELETE, PUT | `/api/v1/atlas/tenants/{id}/policies/{intent}` |  |
| GET, PUT | `/api/v1/atlas/tenants/{id}/quota` |  |
| GET | `/api/v1/atlas/upgrade/preflight` |  |
| GET, POST | `/api/v1/atlas/volumes` |  |
| GET | `/api/v1/atlas/volumes/pvc-status` |  |
| DELETE | `/api/v1/atlas/volumes/{id}` |  |
| GET | `/api/v1/atlas/volumes/{id}/bindings` |  |
| POST | `/api/v1/atlas/volumes/{id}/expand` |  |
| GET, PUT | `/api/v1/atlas/volumes/{id}/labels` |  |
| DELETE, POST | `/api/v1/atlas/volumes/{id}/mirror` |  |
| POST | `/api/v1/atlas/volumes/{id}/repair-pvc` |  |
| POST | `/api/v1/atlas/volumes/{id}/schedule` |  |

### audit

| Method | Path | Access |
|---|---|---|
| GET | `/api/audit/export` |  |
| GET | `/api/audit/logs` |  |
| GET | `/api/audit/logs/export` |  |
| GET | `/api/audit/stats` |  |

### auth

| Method | Path | Access |
|---|---|---|
| POST | `/api/v1/auth/login` | public |
| POST | `/api/v1/auth/logout` |  |
| GET | `/api/v1/auth/me` |  |
| GET | `/api/v1/auth/oidc/callback` | public |
| GET | `/api/v1/auth/oidc/{id}` | public |
| POST | `/api/v1/auth/password` |  |
| GET | `/api/v1/auth/providers` | public |
| POST | `/api/v1/auth/refresh` |  |
| POST | `/api/v1/auth/saml/acs` | public |
| GET | `/api/v1/auth/saml/login` | public |
| GET | `/api/v1/auth/saml/metadata` | public |
| POST | `/api/v1/auth/totp/disable` |  |
| POST | `/api/v1/auth/totp/setup` |  |
| POST | `/api/v1/auth/totp/verify` |  |

### autoscaler

| Method | Path | Access |
|---|---|---|
| GET | `/api/v1/autoscaler/decisions` |  |
| GET | `/api/v1/autoscaler/status` |  |

### backups

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/backups` |  |
| GET | `/api/backups/jobs` |  |
| GET | `/api/backups/jobs/{id}` |  |
| GET, POST | `/api/backups/offcluster` |  |
| POST | `/api/backups/offcluster/{op_id}/drill` |  |
| POST | `/api/backups/offcluster/{op_id}/restore` |  |
| POST | `/api/backups/offcluster/{op_id}/verify-key` |  |
| GET, POST | `/api/backups/policies` |  |
| DELETE | `/api/backups/policies/{name}` |  |
| POST | `/api/backups/policies/{name}/disable` |  |
| POST | `/api/backups/policies/{name}/enable` |  |
| POST | `/api/backups/restore` |  |
| DELETE | `/api/backups/{id}` |  |

### billing

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/v1/billing/admin/capacity/observations` |  |
| POST | `/api/v1/billing/admin/invoices` |  |
| POST | `/api/v1/billing/admin/invoices/{id}/issue` |  |
| POST | `/api/v1/billing/admin/invoices/{id}/mark-paid` |  |
| POST | `/api/v1/billing/admin/invoices/{id}/void` |  |
| POST | `/api/v1/billing/capacity/observe` |  |
| GET | `/api/v1/billing/capacity/reconcile` |  |
| GET | `/api/v1/billing/invoices` |  |
| GET | `/api/v1/billing/invoices/{id}` |  |
| GET | `/api/v1/billing/invoices/{id}/document` |  |

### capabilities

| Method | Path | Access |
|---|---|---|
| GET | `/api/capabilities` |  |

### capacity

| Method | Path | Access |
|---|---|---|
| GET | `/api/capacity/fit` |  |
| GET | `/api/capacity/overview` |  |

### certificates

| Method | Path | Access |
|---|---|---|
| GET | `/api/certificates/alerts` |  |
| GET | `/api/certificates/cert-manager` |  |
| POST | `/api/certificates/cert-manager/renew` |  |
| GET | `/api/certificates/inventory` |  |
| GET | `/api/certificates/status` |  |

### commercial

| Method | Path | Access |
|---|---|---|
| POST | `/api/v1/commercial/admin/contracts/import` |  |
| PUT | `/api/v1/commercial/admin/contracts/{id}/entitlement` |  |
| POST | `/api/v1/commercial/admin/contracts/{id}/payment-status` |  |
| POST | `/api/v1/commercial/admin/contracts/{id}/transition` |  |
| GET, POST | `/api/v1/commercial/admin/orgs` |  |
| POST | `/api/v1/commercial/admin/orgs/{id}/members` |  |
| DELETE | `/api/v1/commercial/admin/orgs/{id}/members/{username}` |  |
| POST | `/api/v1/commercial/admin/quote-requests/{id}/quote` |  |
| GET | `/api/v1/commercial/catalog` | public |
| GET | `/api/v1/commercial/contracts` |  |
| GET | `/api/v1/commercial/contracts/{id}` |  |
| POST | `/api/v1/commercial/contracts/{id}/accept` |  |
| GET | `/api/v1/commercial/contracts/{id}/history` |  |
| GET | `/api/v1/commercial/coverage` |  |
| GET, POST | `/api/v1/commercial/quote-requests` |  |

### dashboard

| Method | Path | Access |
|---|---|---|
| GET | `/api/v1/dashboard/overview` |  |

### datavolumes

| Method | Path | Access |
|---|---|---|
| POST | `/api/datavolumes/{name}/wait` |  |

### devices

| Method | Path | Access |
|---|---|---|
| GET | `/api/v1/devices` |  |
| DELETE, POST | `/api/v1/devices/permitted` |  |
| POST | `/api/v1/devices/preflight` |  |

### enterprise

| Method | Path | Access |
|---|---|---|
| POST | `/api/v1/enterprise/cross-cluster-dr/plan` |  |
| POST | `/api/v1/enterprise/cross-cluster-dr/run` |  |
| GET | `/api/v1/enterprise/dr/alerts` |  |
| GET, POST | `/api/v1/enterprise/dr/pairs` |  |
| DELETE, GET | `/api/v1/enterprise/dr/pairs/{name}` |  |
| POST | `/api/v1/enterprise/dr/pairs/{name}/failback` |  |
| POST | `/api/v1/enterprise/dr/pairs/{name}/failback/cancel` |  |
| GET | `/api/v1/enterprise/dr/pairs/{name}/failback/plan` |  |
| POST | `/api/v1/enterprise/dr/pairs/{name}/failover` |  |
| GET | `/api/v1/enterprise/dr/pairs/{name}/failover/plan` |  |
| POST | `/api/v1/enterprise/dr/pairs/{name}/resume` |  |
| GET | `/api/v1/enterprise/dr/pairs/{name}/status` |  |
| GET | `/api/v1/enterprise/fleet` |  |
| POST | `/api/v1/enterprise/golden-pipeline/plan` |  |
| POST | `/api/v1/enterprise/golden-pipeline/run` |  |
| POST | `/api/v1/enterprise/placement/gpu-numa` |  |
| POST | `/api/v1/enterprise/s3-backup/plan` |  |
| POST | `/api/v1/enterprise/transiva/plan` |  |

### events

| Method | Path | Access |
|---|---|---|
| GET | `/api/events` |  |
| GET | `/api/events/stream` |  |
| GET | `/api/v1/events` |  |
| GET | `/api/v1/events/recent` |  |

### features

| Method | Path | Access |
|---|---|---|
| GET | `/api/v1/features` | public |

### health

| Method | Path | Access |
|---|---|---|
| GET | `/api/health` | public |
| GET | `/api/v1/health` | public |

### hosts

| Method | Path | Access |
|---|---|---|
| GET | `/api/hosts` |  |

### images

| Method | Path | Access |
|---|---|---|
| GET | `/api/images` |  |
| GET | `/api/images/cloud` |  |
| POST | `/api/images/cloud/download` |  |
| GET | `/api/images/convert/{id}` |  |
| GET | `/api/images/downloads` |  |
| POST | `/api/images/from-vm/{vm_name}` |  |
| GET | `/api/images/upload-config` |  |
| GET, POST | `/api/images/uploads/{name}` |  |
| POST | `/api/images/validate` |  |

### instance

| Method | Path | Access |
|---|---|---|
| GET | `/api/instance` | public |
| GET | `/api/v1/instance` | public |

### inventory

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/v1/inventory/pools` |  |
| GET | `/api/v1/inventory/pools/hierarchy` |  |
| DELETE, GET | `/api/v1/inventory/pools/{name}` |  |
| POST | `/api/v1/inventory/pools/{name}/assign` |  |
| GET | `/api/v1/inventory/pools/{name}/report` |  |

### kryton

| Method | Path | Access |
|---|---|---|
| GET | `/api/v1/kryton/capabilities` |  |
| GET | `/api/v1/kryton/doctor` |  |
| GET, POST | `/api/v1/kryton/golden` |  |
| GET | `/api/v1/kryton/golden/{id}` |  |
| POST | `/api/v1/kryton/golden/{id}/bootstrap` |  |
| GET | `/api/v1/kryton/golden/{id}/passport` |  |
| GET | `/api/v1/kryton/images` |  |
| GET, POST | `/api/v1/kryton/machines` |  |
| DELETE, GET | `/api/v1/kryton/machines/{id}` |  |
| POST | `/api/v1/kryton/machines/{id}/snapshot` |  |
| GET | `/api/v1/kryton/machines/{id}/snapshots` |  |
| DELETE | `/api/v1/kryton/machines/{id}/snapshots/{sid}` |  |
| POST | `/api/v1/kryton/machines/{id}/snapshots/{sid}/restore` |  |
| POST | `/api/v1/kryton/machines/{id}/start` |  |
| POST | `/api/v1/kryton/machines/{id}/stop` |  |
| GET | `/api/v1/kryton/status` |  |
| GET | `/api/v1/kryton/summary` |  |

### maintenance

| Method | Path | Access |
|---|---|---|
| GET | `/api/v1/maintenance/plan` |  |

### managed

| Method | Path | Access |
|---|---|---|
| POST | `/api/v1/managed/admin/enrollments/{id}/incidents` |  |
| POST | `/api/v1/managed/admin/enrollments/{id}/incidents/{iid}` |  |
| POST | `/api/v1/managed/admin/enrollments/{id}/owner` |  |
| POST | `/api/v1/managed/admin/enrollments/{id}/policies` |  |
| POST | `/api/v1/managed/admin/enrollments/{id}/reports` |  |
| POST | `/api/v1/managed/admin/enrollments/{id}/tasks` |  |
| POST | `/api/v1/managed/admin/enrollments/{id}/tasks/{tid}/status` |  |
| GET, POST | `/api/v1/managed/enrollments` |  |
| GET | `/api/v1/managed/enrollments/{id}` |  |
| POST | `/api/v1/managed/enrollments/{id}/evidence` |  |
| POST | `/api/v1/managed/enrollments/{id}/policies/{pid}/authorize` |  |
| POST | `/api/v1/managed/enrollments/{id}/policies/{pid}/revoke` |  |
| POST | `/api/v1/managed/enrollments/{id}/remote-operation` |  |
| POST | `/api/v1/managed/enrollments/{id}/tasks/{tid}/approve` |  |
| POST | `/api/v1/managed/enrollments/{id}/withdraw` |  |

### mcp

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/mcp` |  |

### metrics

| Method | Path | Access |
|---|---|---|
| GET | `/api/metrics` | public |

### migrations

| Method | Path | Access |
|---|---|---|
| GET | `/api/migrations/readiness` |  |
| GET | `/api/migrations/{id}` |  |
| POST | `/api/migrations/{id}/cancel` |  |

### namespaces

| Method | Path | Access |
|---|---|---|
| GET | `/api/v1/namespaces` |  |

### network

| Method | Path | Access |
|---|---|---|
| GET | `/api/v1/network/hotplug-readiness` |  |
| POST | `/api/v1/network/hotplug-readiness/enable-gate` |  |

### network-policies

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/network-policies` |  |
| DELETE | `/api/network-policies/{name}` |  |

### openapi.json

| Method | Path | Access |
|---|---|---|
| GET | `/api/openapi.json` |  |

### operations

| Method | Path | Access |
|---|---|---|
| GET | `/api/operations` |  |
| GET | `/api/operations/{id}` |  |
| POST | `/api/operations/{id}/ai/explain` |  |
| POST | `/api/operations/{id}/cancel` |  |

### optimization

| Method | Path | Access |
|---|---|---|
| POST | `/api/optimization/ai/explain` |  |
| GET | `/api/optimization/recommendations` |  |

### placement

| Method | Path | Access |
|---|---|---|
| GET | `/api/placement/rebalance` |  |
| GET | `/api/placement/{vm}` |  |

### pods

| Method | Path | Access |
|---|---|---|
| GET | `/api/v1/pods` |  |
| GET | `/api/v1/pods/capabilities` |  |
| DELETE | `/api/v1/pods/{ns}/{name}` |  |
| GET | `/api/v1/pods/{ns}/{name}/events` |  |
| POST | `/api/v1/pods/{ns}/{name}/restart` |  |
| GET | `/api/v1/pods/{ns}/{name}/yaml` |  |

### quotas

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/v1/quotas` |  |
| DELETE | `/api/v1/quotas/{ns}/{name}` |  |

### readyz

| Method | Path | Access |
|---|---|---|
| GET | `/api/readyz` | public |

### schedules

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/schedules/power` |  |
| DELETE | `/api/schedules/power/{name}` |  |
| POST | `/api/schedules/power/{name}/disable` |  |
| POST | `/api/schedules/power/{name}/enable` |  |

### services

| Method | Path | Access |
|---|---|---|
| GET | `/api/services/map` |  |
| POST | `/api/v1/services/admin/engagements` |  |
| POST | `/api/v1/services/admin/engagements/{id}/cancel` |  |
| POST | `/api/v1/services/admin/engagements/{id}/milestones/{key}` |  |
| POST | `/api/v1/services/admin/engagements/{id}/request-acceptance` |  |
| GET | `/api/v1/services/engagements` |  |
| GET | `/api/v1/services/engagements/{id}` |  |
| POST | `/api/v1/services/engagements/{id}/accept` |  |
| POST | `/api/v1/services/engagements/{id}/milestones/{key}/evidence` |  |

### snapshot-schedules

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/snapshot-schedules` |  |
| DELETE | `/api/snapshot-schedules/{name}` |  |
| POST | `/api/snapshot-schedules/{name}/disable` |  |
| POST | `/api/snapshot-schedules/{name}/enable` |  |

### snapshots

| Method | Path | Access |
|---|---|---|
| GET | `/api/snapshots` |  |
| GET | `/api/v1/snapshots` |  |
| POST | `/api/v1/snapshots/{ns}/{name}/delete` |  |
| GET | `/api/v1/snapshots/{ns}/{vm}` |  |

### storage

| Method | Path | Access |
|---|---|---|
| POST | `/api/storage/rook/bootstrap` |  |
| DELETE, GET, POST | `/api/storage/rook/cluster` |  |
| GET, POST | `/api/storage/rook/filesystems` |  |
| DELETE | `/api/storage/rook/filesystems/{name}` |  |
| GET, POST | `/api/storage/rook/objectstores` |  |
| DELETE | `/api/storage/rook/objectstores/{name}` |  |
| GET, POST | `/api/storage/rook/pools` |  |
| DELETE | `/api/storage/rook/pools/{name}` |  |
| POST | `/api/storage/rook/storage-classes` |  |
| POST | `/api/storage/rook/volume-snapshot-classes` |  |
| GET | `/api/storage/volumes` |  |

### support

| Method | Path | Access |
|---|---|---|
| POST | `/api/v1/support/admin/cases/{id}/assign` |  |
| GET, POST | `/api/v1/support/cases` |  |
| GET | `/api/v1/support/cases/{id}` |  |
| GET | `/api/v1/support/cases/{id}/attachments/{aid}` |  |
| POST | `/api/v1/support/cases/{id}/diagnostics/upload` |  |
| POST | `/api/v1/support/cases/{id}/escalate` |  |
| POST | `/api/v1/support/cases/{id}/messages` |  |
| POST | `/api/v1/support/cases/{id}/status` |  |
| POST | `/api/v1/support/diagnostics` |  |

### system

| Method | Path | Access |
|---|---|---|
| GET | `/api/system/compliance` |  |
| POST | `/api/system/compliance/scan` |  |
| GET | `/api/system/cpu-models` |  |
| GET | `/api/system/firmware/capabilities` |  |
| GET | `/api/system/security` |  |

### templates

| Method | Path | Access |
|---|---|---|
| GET | `/api/templates` |  |
| GET | `/api/templates/{name}` |  |
| POST | `/api/templates/{name}/deploy` |  |

### users

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/v1/users` | admin |
| DELETE | `/api/v1/users/{id}` | admin |
| PUT | `/api/v1/users/{id}/enabled` | admin |
| GET, PUT | `/api/v1/users/{id}/namespaces` | admin |
| PUT | `/api/v1/users/{id}/role` | admin |
| DELETE | `/api/v1/users/{id}/totp` | admin |

### vm-imports

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/vm-imports` |  |
| POST | `/api/vm-imports/preflight` |  |
| GET | `/api/vm-imports/waves/{wave_id}` |  |

### vm-lint

| Method | Path | Access |
|---|---|---|
| POST | `/api/v1/vm-lint` |  |
| GET | `/api/v1/vm-lint/rules` |  |

### vms

| Method | Path | Access |
|---|---|---|
| GET | `/api/v1/vms` |  |
| DELETE | `/api/v1/vms/{ns}/{name}` |  |
| GET | `/api/v1/vms/{ns}/{name}` |  |
| POST | `/api/v1/vms/{ns}/{name}/restart` |  |
| POST | `/api/v1/vms/{ns}/{name}/start` |  |
| POST | `/api/v1/vms/{ns}/{name}/stop` |  |
| GET, POST | `/api/vms` |  |
| DELETE, GET | `/api/vms/{name}` |  |
| POST | `/api/vms/{name}/ai/diagnose` |  |
| GET, POST | `/api/vms/{name}/boot` |  |
| POST | `/api/vms/{name}/clone` |  |
| POST | `/api/vms/{name}/cloud-init` |  |
| GET, POST | `/api/vms/{name}/cpu-model` |  |
| GET | `/api/vms/{name}/cpu/affinity` |  |
| GET | `/api/vms/{name}/disks` |  |
| POST | `/api/vms/{name}/disks/{disk_name}/resize` |  |
| GET, POST | `/api/vms/{name}/display` |  |
| POST | `/api/vms/{name}/drift` |  |
| POST | `/api/vms/{name}/firmware/reset` |  |
| DELETE, POST | `/api/vms/{name}/firmware/secureboot` |  |
| GET | `/api/vms/{name}/firmware/status` |  |
| POST | `/api/vms/{name}/firmware/uefi` |  |
| GET | `/api/vms/{name}/guest-insight` |  |
| GET | `/api/vms/{name}/guest/agent` |  |
| GET | `/api/vms/{name}/guest/inventory/{kind}` |  |
| GET, PUT | `/api/vms/{name}/ha` |  |
| POST | `/api/vms/{name}/hotplug/cpu` |  |
| POST | `/api/vms/{name}/hotplug/disk` |  |
| DELETE | `/api/vms/{name}/hotplug/disk/{device_id}` |  |
| POST | `/api/vms/{name}/hotplug/memory` |  |
| POST | `/api/vms/{name}/hotplug/nic` |  |
| DELETE | `/api/vms/{name}/hotplug/nic/{device_id}` |  |
| GET | `/api/vms/{name}/interfaces` |  |
| GET | `/api/vms/{name}/logs` |  |
| GET | `/api/vms/{name}/metrics` |  |
| POST | `/api/vms/{name}/migrate` |  |
| GET | `/api/vms/{name}/migrations` |  |
| POST | `/api/vms/{name}/pause` |  |
| POST | `/api/vms/{name}/plan` |  |
| POST | `/api/vms/{name}/port-forwards` |  |
| DELETE | `/api/vms/{name}/port-forwards/{host_port}` |  |
| POST | `/api/vms/{name}/rescue` |  |
| DELETE, GET | `/api/vms/{name}/rescue/{job_name}` |  |
| POST | `/api/vms/{name}/resize` |  |
| POST | `/api/vms/{name}/restart` |  |
| POST | `/api/vms/{name}/resume` |  |
| GET, POST | `/api/vms/{name}/serials` |  |
| GET | `/api/vms/{name}/snapshot-schedules` |  |
| GET, POST | `/api/vms/{name}/snapshots` |  |
| DELETE | `/api/vms/{name}/snapshots/{id}` |  |
| POST | `/api/vms/{name}/snapshots/{id}/revert` |  |
| POST | `/api/vms/{name}/start` |  |
| POST | `/api/vms/{name}/stop` |  |
| POST, PUT | `/api/vms/{name}/tags` |  |
| DELETE | `/api/vms/{name}/tags/{tag}` |  |
| POST | `/api/vms/{name}/wait-ready` |  |
| GET, POST | `/api/vms/{name}/watchdog` |  |

### volume-encryption

| Method | Path | Access |
|---|---|---|
| POST | `/api/volume-encryption/apply` |  |
| POST | `/api/volume-encryption/guest-luks/redeem/{namespace}/{vm}/{volume}` | public |
| POST | `/api/volume-encryption/guest-luks/token` |  |
| POST | `/api/volume-encryption/plan` |  |
| POST | `/api/volume-encryption/rotate` |  |
| GET | `/api/volume-encryption/status` |  |

### warm-pools

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/warm-pools` |  |
| DELETE | `/api/warm-pools/{name}` |  |
| POST | `/api/warm-pools/{name}/claim` |  |

### webhooks

| Method | Path | Access |
|---|---|---|
| GET, POST | `/api/webhooks` |  |
| DELETE | `/api/webhooks/{id}` |  |
| POST | `/api/webhooks/{id}/test` |  |

### ws

| Method | Path | Access |
|---|---|---|
| GET | `/api/ws/console/{name}` |  |
| GET | `/api/ws/pods/{ns}/{name}/exec` |  |
| GET | `/api/ws/pods/{ns}/{name}/logs` |  |
| GET | `/api/ws/ssh/{name}` |  |
| GET | `/api/ws/vnc/{name}` |  |

### zones

| Method | Path | Access |
|---|---|---|
| GET | `/api/zones` |  |
