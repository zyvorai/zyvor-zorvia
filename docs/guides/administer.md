---
title: Administering Zorvia
sidebar_position: 6
---

# Administering Zorvia

This page is for the person who runs Zorvia day to day: who can do what, how to manage accounts and API tokens, how to read the audit trail, and how to watch the service. For the production checklist and upgrades, start with [Administrator basics](admin-basics.md).

Everything below is taken from the server's source and tests. Where a task has no console page, the guide says so and gives the REST call. Commands use `$B` for the base URL (for example `https://HOST:30152`) and `$TOKEN` for an admin token, as in [Connect to a VM and control its power](connect-and-power.md).

## Roles and permissions

Every account and every API token has one of three roles.

| Role | Permissions |
|---|---|
| `viewer` | `vm.read` |
| `user` | `vm.read`, `vm.power`, `vm.create` |
| `admin` | all of the above, plus `vm.delete`, `storage.admin`, `cluster.admin`, `users.admin` |

What the admin-only permissions guard:

| Permission | Guards |
|---|---|
| `vm.delete` | Deleting VMs. |
| `storage.admin` | Writes on the Storage page, including Atlas volumes and Repair. |
| `cluster.admin` | Pod shells and other exec sessions, background operations, VMware imports, certificates, volume encryption keys, off-cluster backups, fleet, DR pairs, the autoscaler, webhooks, and the audit trail. |
| `users.admin` | User accounts and API tokens. Those routes need the `admin` role. |

A viewer cannot read the audit trail or the webhook list, even though both are reads. A VM's launcher logs and AI diagnosis need `vm.power`.

Namespace limits come on top of roles: an account or token can be confined to some namespaces. That is covered in [Tenancy](../TENANCY.md).

## User accounts

Open **Access Control** (`/app/access-control`). The page is for admins only. It lists accounts and lets you create one, enable or disable one, and delete one.

When you create an account:

- The username is 3 to 32 characters: letters, digits, `_` and `-`.
- The password is 8 to 72 characters.
- The role is `admin`, `user` or `viewer`.

Two safeguards apply to every route, not only the console:

- **The last enabled admin cannot be deleted, disabled or demoted.** The server answers `409` with "This is the last enabled admin account". Create a second admin first.
- **Usernames are unique.** Creating a duplicate answers `409`.

Some account tasks have no button in the console and are REST only:

```bash
# change a role
curl -sk -X PUT $B/api/v1/users/$ID/role -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{"role":"viewer"}'

# disable or enable
curl -sk -X PUT $B/api/v1/users/$ID/enabled -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{"enabled":false}'

# remove a user's two-factor setup (they set it up again at next sign-in)
curl -sk -X DELETE $B/api/v1/users/$ID/totp -H "Authorization: Bearer $TOKEN"
```

Get `$ID` from `GET $B/api/v1/users`. To restrict an account to namespaces, use `PUT /api/v1/users/{id}/namespaces`.

### Sign-in protection

After 8 failed sign-ins for one username within 15 minutes, further attempts get `429 Too Many Requests` until the window ends. Every extra failure extends it. A wrong two-factor code counts as a failure, so this also limits code guessing. Unknown usernames are counted too, so the answer does not reveal whether an account exists. With PostgreSQL ([HA](../HA.md)) the count is shared between replicas.

Users change their own password and set up their own two-factor code through the `/api/v1/auth/password` and `/api/v1/auth/totp/*` routes. A password change or disabling an account ends all of that account's sessions at once. How long a sign-in lasts is explained in [Administrator basics](admin-basics.md#how-long-a-sign-in-lasts).

## API tokens

API tokens are for scripts, Terraform and other tools. **There is no console page for them; create and manage them over REST** with an admin token.

```bash
curl -sk -X POST $B/api/v1/api-tokens -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' \
  -d '{"name":"ci-readonly","role":"viewer","expires_at":"2027-06-30T00:00:00Z"}'
```

The response is HTTP 201 and includes the token in the `token` field, starting with `zrv_`. **It is shown once.** Only a hash is stored, so a lost token cannot be recovered; create a new one.

Use it like any bearer token:

```bash
curl -sk $B/api/v1/auth/me -H "Authorization: Bearer zrv_..."
```

| Field | Meaning |
|---|---|
| `name` | Required. A label for the list. |
| `role` | Required: `admin`, `user` or `viewer`. This is the ceiling for the token. |
| `scopes` | Optional list from `vm.read`, `vm.power`, `vm.create`, `vm.delete`, `storage.admin`, `cluster.admin`, `users.admin`. Leave it empty for everything the role allows. A scope the role does not have is ignored, so scopes can only narrow a token, never widen it. |
| `expires_at` | Optional RFC 3339 time, such as `2027-06-30T00:00:00Z`. Without it the token never expires, so set one. |
| `namespaces` | Optional list of up to 64 namespaces the token is confined to. |

Give each tool its own token with the smallest role and scopes that work, and an expiry.

Manage them with:

| Task | Call |
|---|---|
| List (shows `last_used` and `revoked`) | `GET /api/v1/api-tokens` |
| Revoke (keeps the record, stops working) | `POST /api/v1/api-tokens/{id}` |
| Delete (removes the record) | `DELETE /api/v1/api-tokens/{id}` |

Revoke first when you are unsure; the record then still shows who made the token and when it was last used. API tokens are not affected by the console session limits; they stop only at their own expiry or when revoked.

## Audit trail

Zorvia records who did what. Reading it needs `cluster.admin`.

```bash
curl -sk "$B/api/audit/logs?user=alice&action=create&status=success" -H "Authorization: Bearer $TOKEN"
curl -sk "$B/api/audit/stats" -H "Authorization: Bearer $TOKEN"
```

`/api/audit/logs` can be filtered by `user`, `action` (lower case, such as `create`, `delete`, `start`, `snapshot` or `restore`), `resource_type`, `resource_name` and `status` (`success` keeps the successful events; any other value keeps the failed ones). `/api/audit/stats` counts events by action. To ship events to a SIEM, `GET /api/audit/export?format=jsonl&limit=100` returns JSON lines; see [the audit export section](../WEB_CONSOLE.md#audit-export) of the web console reference. Atlas actions taken through Zorvia, such as creating a volume or Repair, are recorded here too, and Atlas keeps its own audit on its side.

The trail is stored in SQLite by default (`ZORVIA_AUDIT_DB`), or in PostgreSQL when `ZORVIA_DATABASE_URL` is set. Back it up with the data volume.

## Health and metrics

These paths answer without a sign-in, so probes and scrapers need no credentials:

| Path | Use |
|---|---|
| `/api/readyz` | Readiness probe. |
| `/api/health`, `/api/v1/health` | Liveness and a quick health summary. |
| `/api/metrics` | Prometheus text for the API process. |

Because they skip sign-in, anyone who can reach the service can read them. Keep the service on a private network, or restrict the port at the firewall or the Ingress, if the metrics should not be public.

Per-VM samples are separate and need a sign-in: `GET /api/vms/{name}/metrics`.

## Alerts and webhooks

Open **Alerts** (`/app/alerts`) for current alerts, and **Webhooks** (`/app/webhooks`) to push events to another system. Both are admin territory: webhook routes need `cluster.admin`.

A webhook has a name, a URL, the events it listens to, and an optional secret. Events include `vm.created`, `vm.deleted`, `vm.started`, `vm.stopped`, `vm.restarted`, `vm.failed`, `vm.health_changed`, `snapshot.created`, `snapshot.restored`, `backup.completed`, `backup.failed`, `migration.started`, `migration.completed`, `alert.triggered` and `alert.resolved`.

Rules the server enforces when you save one:

- The URL must start with `https://`.
- It must not point to `localhost`, a private or internal address, or `metadata.google.internal`. The name is looked up when you save and every answer must be public.
- If `ZORVIA_WEBHOOK_ALLOWLIST` is set, the host must be on it.

Each delivery is an HTTPS POST with retries and back-off (set the retry count and delay when you create it). If you set a secret, it is sent in the `X-Zorvia-Webhook-Secret` header. **It is a shared secret in a header, not a signature of the body**, so check it on the receiving side and use HTTPS only. The webhook's row shows the delivery count, failure count and success rate; a webhook with failures needs its receiver looked at. **Test** sends a sample event.

## Where to go next

| Task | Page |
|---|---|
| Single sign-on | [OIDC](../OIDC.md), [SAML](../SAML.md) |
| Namespaces, quotas and who sees what | [Tenancy](../TENANCY.md) |
| Replicas and a shared database | [HA](../HA.md), [PostgreSQL](../POSTGRES.md) |
| Certificates | [TLS rotation](../TLS_ROTATION.md) |
| What to back up | [Upgrade](../UPGRADE.md), [Off-cluster backup](../OFFCLUSTER_BACKUP.md) |
