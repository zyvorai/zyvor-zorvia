# MCP: let AI assistants manage VMs

Zorvia speaks the [Model Context Protocol](https://modelcontextprotocol.io), so an AI assistant (Claude Desktop,
Claude Code, an IDE plugin, your own agent) can list, create, power-cycle and snapshot VMs.

**Security model in one line:** every tool call is replayed through the normal REST API with *the caller's own
credential*. Authentication, role and scope checks, namespace restrictions, rate limiting, audit trail and webhooks
are the REST layer's, unchanged. MCP adds no permissions of its own: an agent can do exactly what its token can do.

## Turn it on

MCP is **off by default**; the endpoint returns 404 until enabled.

```bash
# Helm
helm upgrade --install zorvia charts/zorvia ... --set mcp.enabled=true

# or any deployment
ZORVIA_MCP_ENABLED=1
```

Withhold individual tools with `ZORVIA_MCP_DISABLE_TOOLS=delete_vm,delete_snapshot,revert_snapshot`
(Helm: `--set 'mcp.disableTools={delete_vm,delete_snapshot,revert_snapshot}'`). Disabled tools are neither listed
nor callable.

## Give the agent its own token

Never hand an agent your admin login. Create a scoped, namespace-confined API token (admin only):

```bash
curl -sk -H "Authorization: Bearer $ADMIN_JWT" -H 'content-type: application/json' \
  https://HOST:30152/api/v1/api-tokens \
  -d '{"name":"claude-readonly","role":"viewer","namespaces":["dev"]}'
```

| Goal | Token role | Effect |
|------|-----------|--------|
| Look around, answer questions | `viewer` | `list_vms`, `get_vm`, `list_snapshots`, `cluster_health` work; everything else returns 403 |
| Operate VMs | `user` | adds power, create VM, snapshots. `delete_vm` and `delete_snapshot` still need `vm.delete`, which `user` does not have |
| Full lifecycle | `admin` | everything; use sparingly and prefer `namespaces` |

A token shown once at creation is the only copy; store it in your secret manager.

## Connect a client

**Remote (HTTP) clients:**

```bash
claude mcp add --transport http zorvia https://HOST:30152/api/mcp --header "x-api-key: $ZORVIA_TOKEN"
```

**Clients that launch a local command (stdio):** `zorvia mcp` bridges stdio to the server and holds no
permissions itself.

```bash
export ZORVIA_URL=https://HOST:30152
export ZORVIA_TOKEN=...            # prefer the environment over --token, which shows in `ps`
zorvia mcp --ca-cert ca.pem        # or --insecure for a lab cluster's self-signed certificate
```

Claude Desktop (`claude_desktop_config.json`):

```json
{
  "mcpServers": {
    "zorvia": {
      "command": "zorvia",
      "args": ["mcp", "--ca-cert", "/path/to/ca.pem"],
      "env": { "ZORVIA_URL": "https://HOST:30152", "ZORVIA_TOKEN": "..." }
    }
  }
}
```

## Tools

| Tool | REST call | Needs |
|------|-----------|-------|
| `list_vms` | `GET /vms` | any authenticated |
| `get_vm` | `GET /vms/{name}` | any authenticated |
| `list_snapshots` | `GET /vms/{name}/snapshots` | any authenticated |
| `cluster_health` | `GET /health` | any authenticated |
| `start_vm` / `stop_vm` / `restart_vm` | `POST /vms/{name}/start\|stop\|restart` | `vm.power` |
| `create_vm` | `POST /vms` | `vm.create` |
| `create_snapshot` | `POST /vms/{name}/snapshots` | `vm.create` |
| `revert_snapshot` | `POST /vms/{name}/snapshots/{id}/revert` | `vm.create` |
| `delete_vm` | `DELETE /vms/{name}` | `vm.delete` |
| `delete_snapshot` | `DELETE /vms/{name}/snapshots/{id}` | `vm.delete` |
| `list_events` | `GET /events` | any authenticated |
| `get_vm_metrics` | `GET /vms/{name}/metrics` | any authenticated |
| `list_hosts` | `GET /hosts` | any authenticated |
| `get_resource_advice` | `GET /optimization/recommendations` | any authenticated |
| `list_tasks` | `GET /operations` | `cluster.admin` |
| `get_task` | `GET /operations/{id}` | `cluster.admin` |
| `resize_vm` | `POST /vms/{name}/resize` | `vm.create` |
| `list_disks` | `GET /vms/{name}/disks` | any authenticated |
| `list_vm_interfaces` | `GET /vms/{name}/interfaces` | any authenticated |
| `list_templates` | `GET /templates` | any authenticated |
| `query_audit` | `GET /audit/logs` | `cluster.admin` |
| `plan_change` | reads `GET /vms/{name}` (and optionally `POST /vms/{name}/plan`) | any authenticated |

`tools/list` and `resources/list` only show what the caller's role may use. This is a convenience for the model:
`tools/call` is unchanged and the REST layer still decides every call.

Safeguards beyond RBAC:

- **Destructive tools need `confirm: true`** (`delete_vm`, `delete_snapshot`, `revert_snapshot`). Without it the
  call is refused and nothing reaches the cluster, so the model has to state the impact and get the user's
  agreement first. Tools carry `readOnlyHint` / `destructiveHint` annotations so clients can prompt too.
- **Plan, then approve.** `plan_change {tool, arguments}` previews a change without applying it and, for a destructive
  tool the caller may run, returns a short-lived `approval_token`. Pass it as `approval_token` on the real call. A
  token is signed (HMAC-SHA256, key derived from the JWT secret), expires after 5 minutes, works once, and is bound
  to the caller, the tool and the exact arguments. The replay record is in memory, so single use holds per replica and
  tokens do not survive a restart. `confirm: true` still works for compatibility; set `ZORVIA_MCP_REQUIRE_APPROVAL=1`
  to make tokens mandatory. A bad token never falls back to `confirm`.
- **Names are validated** as plain Kubernetes names; an argument can never redirect a call to another route.
- **`create_vm` forwards only the documented fields.** Advanced options (CPU pinning, hugepages, passthrough)
  stay on the REST API / console.
- Results over 200 000 characters are truncated.

## Audit

Tool calls appear in the audit trail like any REST call, under the token's identity. Filter by the token name to
review everything an agent did. Each replay also sends `x-zorvia-via: mcp; tool=<name>; client=<user agent>`, and
handlers that audit through `record_audit` append `[via ...]` to the entry's details. The marker is informational:
a direct REST caller can send the same header.

## Resources and prompts

Resources (read-only): `zorvia://vms`, `zorvia://vms/{name}`, `zorvia://cluster/health`, `zorvia://audit/recent`
(last 50 entries, admin only), plus `resources/templates/list`. Prompts: `provision-vm`, `diagnose-vm`, `right-size`.

## Verify a deployment

`scripts/mcp-smoke.sh` checks a running server end to end: authentication (401s), the protocol, a read-only token that
cannot mutate (403s for every mutating tool, even with `confirm`), the `confirm` gate, rejection of malformed names,
token revocation, and optionally a real create / snapshot / delete cycle with an audit-trail check and the stdio bridge.

```bash
ZORVIA_URL=https://HOST:30152 ZORVIA_ADMIN_USER=admin ZORVIA_ADMIN_PASSWORD=... \
  ZORVIA_INSECURE=1 SMOKE_LIFECYCLE=1 ZORVIA_BIN=$(which zorvia) ./scripts/mcp-smoke.sh
```

It mints two throwaway tokens (viewer, user) and revokes them on exit; `SMOKE_LIFECYCLE=1` also creates and deletes a
VM named `mcp-smoke-*`. Needs `curl` and `jq`. Exit status is non-zero if any check fails.

## Protocol notes

Implements MCP `2025-06-18` (also negotiates `2025-03-26` and `2024-11-05`): `initialize`, `ping`, `tools/list`,
`tools/call` over Streamable HTTP with plain JSON responses (no server-sent events; `GET /api/mcp` returns 405).
Sampling is not offered.
