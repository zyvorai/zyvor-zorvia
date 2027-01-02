// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! MCP (Model Context Protocol) server core.
//!
//! A deliberately small, dependency-free implementation of the request/response subset of MCP
//! that AI clients need to manage VMs: `initialize`, `ping`, `tools/list`, `tools/call`,
//! `resources/*` and `prompts/*` over JSON-RPC 2.0 (the "Streamable HTTP" transport with plain JSON responses).
//!
//! Tools are a typed facade over the existing REST API. A tool call is turned into a REST request
//! and handed to a [`Dispatcher`]; the server's real dispatcher replays it through the same router,
//! so authentication, RBAC, namespace tenancy, rate limiting, audit and webhooks are enforced by
//! the REST layer exactly as for any other client. Nothing here decides who may do what.

pub mod approval;
pub mod assistant;
mod resources;

use crate::api::auth::permissions::required_permission;
use crate::api::auth::ApiPermission;
use approval::ReplayStore;
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;

/// Newest protocol revision implemented. Older revisions in [`SUPPORTED_VERSIONS`] are accepted.
pub const LATEST_PROTOCOL_VERSION: &str = "2025-06-18";
const SUPPORTED_VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

/// Cap on tool-result text so a large fleet cannot blow up a client's context window.
const MAX_RESULT_CHARS: usize = 200_000;

const INSTRUCTIONS: &str = "Zorvia manages KubeVirt virtual machines. Use list_vms / get_vm to inspect, \
start_vm / stop_vm / restart_vm for power, create_vm to provision, resize_vm to change CPU or memory, and the snapshot tools for recovery points. \
Read-only tools (events, metrics, disks, interfaces, templates, audit) help diagnose. \
Destructive tools (delete_vm, delete_snapshot, revert_snapshot) do nothing without approval: call plan_change \
first, describe its preview to the user, and after they agree pass the returned approval_token (single use, \
valid a few minutes) to the destructive tool; the older confirm=true is accepted unless the server requires \
tokens. Every action runs with the caller's own permissions and is recorded in the audit trail.";

// JSON-RPC error codes.
const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

/// Outcome of a REST call made on behalf of a tool.
#[derive(Debug, Clone)]
pub struct DispatchResult {
    pub status: u16,
    pub body: Value,
}

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Performs the REST call behind a tool. `path` is relative to `/api` (for example `/vms/web-1/start`).
/// `via` is the audit marker (`mcp; tool=<name>; client=<client>`) to send as `x-zorvia-via`.
pub trait Dispatcher: Send + Sync {
    fn dispatch<'a>(
        &'a self,
        method: &'static str,
        path: String,
        body: Option<Value>,
        via: String,
    ) -> BoxFuture<'a, DispatchResult>;
}

/// Server-side switches.
#[derive(Debug, Clone, Default)]
pub struct McpConfig {
    /// Tool names that are not offered and cannot be called.
    pub disabled_tools: HashSet<String>,
    /// `ZORVIA_MCP_REQUIRE_APPROVAL=1`: destructive tools accept only an `approval_token`
    /// (from `plan_change`); `confirm: true` alone is refused.
    pub require_approval: bool,
}

impl McpConfig {
    /// `ZORVIA_MCP_DISABLE_TOOLS=delete_vm,revert_snapshot`
    pub fn from_env() -> Self {
        let disabled_tools = std::env::var("ZORVIA_MCP_DISABLE_TOOLS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let require_approval = matches!(
            std::env::var("ZORVIA_MCP_REQUIRE_APPROVAL").as_deref(),
            Ok("1") | Ok("true") | Ok("TRUE") | Ok("yes")
        );
        Self {
            disabled_tools,
            require_approval,
        }
    }
}

/// `ZORVIA_MCP_ENABLED=1` turns the endpoint on. It is off by default.
pub fn enabled_from_env() -> bool {
    matches!(
        std::env::var("ZORVIA_MCP_ENABLED").as_deref(),
        Ok("1") | Ok("true") | Ok("TRUE") | Ok("yes")
    )
}

/// Per-request facts about the caller. None of it grants anything: it only shapes what is
/// listed, what an approval token is bound to and what the audit marker says.
pub struct McpContext<'a> {
    /// Stable identity of the credential (used to bind approval tokens).
    pub caller: String,
    /// Permissions of the credential, if known. Used only to hide tools from `tools/list` and to
    /// give `plan_change` an early, friendly refusal; REST still decides every real call.
    /// `None`: unknown, list everything.
    pub permissions: Option<Vec<ApiPermission>>,
    /// Client label for the audit marker (sanitized before use).
    pub client: String,
    pub approval_key: [u8; 32],
    pub replay: &'a ReplayStore,
    /// Current unix time in seconds.
    pub now: u64,
}

impl McpContext<'_> {
    fn via(&self, tool: &str) -> String {
        let clean = |s: &str| -> String {
            s.chars()
                .take(64)
                .map(|c| {
                    if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | ' ') {
                        c
                    } else {
                        '_'
                    }
                })
                .collect()
        };
        let client = clean(&self.client);
        let client = if client.trim().is_empty() {
            "unknown".to_string()
        } else {
            client
        };
        format!("mcp; tool={}; client={client}", clean(tool))
    }

    fn can(&self, method: &str, path: &str) -> bool {
        permitted(method, path, self.permissions.as_deref())
    }
}

/// Would a credential holding `perms` pass the REST permission gate for this call? (`None`: unknown.)
fn permitted(method: &str, path: &str, perms: Option<&[ApiPermission]>) -> bool {
    let path = path.split('?').next().unwrap_or(path);
    match (required_permission(method, path), perms) {
        (None, _) | (_, None) => true,
        (Some(p), Some(perms)) => perms.contains(&p),
    }
}

/// One MCP tool and the REST call it maps to.
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub method: &'static str,
    /// REST path under `/api`; `{name}` and `{id}` are filled from the arguments of the same name.
    pub path: &'static str,
    /// Argument keys forwarded as the JSON request body (empty: no body).
    pub body_keys: &'static [&'static str],
    /// Argument keys forwarded as URL query parameters (string values only).
    pub query_keys: &'static [&'static str],
    pub read_only: bool,
    pub destructive: bool,
    pub idempotent: bool,
    schema: fn() -> Value,
}

fn string_prop(description: &str) -> Value {
    json!({ "type": "string", "description": description })
}

fn vm_name_prop() -> Value {
    string_prop("VM name (Kubernetes name: letters, digits, '-', '.', '_').")
}

fn namespace_prop() -> Value {
    string_prop(
        "Namespace of the VM, as list_vms reports it. Omit only for the server's own namespace.",
    )
}

fn approval_token_prop() -> Value {
    string_prop("Single-use token from plan_change for exactly these arguments (valid about 5 minutes). Preferred over confirm.")
}

fn confirm_prop() -> Value {
    json!({ "type": "boolean", "description": "Legacy: true after the user agreed. Refused when the server requires approval tokens; prefer approval_token." })
}

fn schema_none() -> Value {
    json!({ "type": "object", "properties": {}, "additionalProperties": false })
}

fn schema_vm() -> Value {
    json!({
        "type": "object",
        "properties": { "name": vm_name_prop(), "namespace": namespace_prop() },
        "required": ["name"],
        "additionalProperties": false
    })
}

fn schema_vm_confirm() -> Value {
    json!({
        "type": "object",
        "properties": {
            "name": vm_name_prop(), "namespace": namespace_prop(),
            "approval_token": approval_token_prop(),
            "confirm": confirm_prop()
        },
        "required": ["name"],
        "additionalProperties": false
    })
}

fn schema_create_vm() -> Value {
    json!({
        "type": "object",
        "properties": {
            "name": vm_name_prop(),
            "image": string_prop("Boot source: a container disk image (e.g. quay.io/containerdisks/ubuntu:22.04), or pvc:<name>, datavolume:<name>, blank:."),
            "cpus": { "type": "integer", "minimum": 1, "description": "Number of vCPUs." },
            "memory": { "type": "integer", "minimum": 256, "description": "Memory in MiB (minimum 256)." },
            "disk": { "type": "integer", "minimum": 1, "description": "Root disk size in GB (default 20)." },
            "start": { "type": "boolean", "description": "Start the VM after creating it." },
            "guest_os": string_prop("Guest OS hint, e.g. linux or windows."),
            "tenant": string_prop("Tenant / namespace to create the VM in, if the caller is namespace-scoped."),
            "labels": { "type": "object", "additionalProperties": { "type": "string" }, "description": "Labels to set on the VM." },
            "expose_ssh": { "type": "boolean", "description": "Expose SSH through a service." }
        },
        "required": ["name", "image", "cpus", "memory"],
        "additionalProperties": false
    })
}

fn schema_audit_query() -> Value {
    json!({
        "type": "object",
        "properties": {
            "user": string_prop("Only entries by this user or token name."),
            "action": string_prop("Only this action, e.g. Create, Delete, Start, Stop, Restart, Snapshot."),
            "resource_type": string_prop("Only this resource type, e.g. vm."),
            "resource_name": string_prop("Only this resource name."),
            "status": { "type": "string", "enum": ["success", "failure"], "description": "Only successful or failed actions." }
        },
        "additionalProperties": false
    })
}

fn schema_plan_change() -> Value {
    json!({
        "type": "object",
        "properties": {
            "tool": string_prop("The mutating tool to preview, e.g. delete_vm, revert_snapshot, create_vm, stop_vm."),
            "arguments": { "type": "object", "description": "The arguments you intend to pass to that tool (confirm / approval_token are ignored)." },
            "desired": { "type": "object", "description": "Optional. A desired VM manifest (KubeVirt VirtualMachine or Zorvia VMConfig). When given with arguments.name, the server's change planner also reports the runtime impact of moving the VM to it (restart / recreate / online)." }
        },
        "required": ["tool", "arguments"],
        "additionalProperties": false
    })
}

fn schema_create_snapshot() -> Value {
    json!({
        "type": "object",
        "properties": {
            "name": vm_name_prop(), "namespace": namespace_prop(),
            "snapshot_name": string_prop("Name for the new snapshot."),
            "description": string_prop("Optional description."),
            "snapshot_type": { "type": "string", "enum": ["Disk", "Memory"], "description": "Snapshot type (default Disk)." }
        },
        "required": ["name", "snapshot_name"],
        "additionalProperties": false
    })
}

fn schema_snapshot_confirm() -> Value {
    json!({
        "type": "object",
        "properties": {
            "name": vm_name_prop(), "namespace": namespace_prop(),
            "id": string_prop("Snapshot id or name, as returned by list_snapshots."),
            "approval_token": approval_token_prop(),
            "confirm": confirm_prop()
        },
        "required": ["name", "id"],
        "additionalProperties": false
    })
}

fn schema_resize_vm() -> Value {
    json!({
        "type": "object",
        "properties": {
            "name": vm_name_prop(), "namespace": namespace_prop(),
            "cpus": { "type": "integer", "minimum": 1, "description": "New total number of vCPUs." },
            "memory_mib": { "type": "integer", "minimum": 256, "description": "New total memory in MiB." }
        },
        "required": ["name"],
        "additionalProperties": false
    })
}

fn schema_task() -> Value {
    json!({
        "type": "object",
        "properties": { "id": string_prop("Task id, as returned by list_tasks.") },
        "required": ["id"],
        "additionalProperties": false
    })
}

/// A read-only tool with no arguments beyond its schema.
const fn read_tool(
    name: &'static str,
    description: &'static str,
    path: &'static str,
    schema: fn() -> Value,
) -> Tool {
    Tool {
        name,
        description,
        method: "GET",
        path,
        body_keys: &[],
        query_keys: &[],
        read_only: true,
        destructive: false,
        idempotent: true,
        schema,
    }
}

/// Name of the preview tool, which is handled specially (see [`plan_change`]).
const PLAN_CHANGE: &str = "plan_change";

/// Every tool the server can offer. This table is the whole attack surface of MCP: a tool is
/// available only if it is listed here, and the REST permission model decides who may call it.
pub static TOOLS: &[Tool] = &[
    Tool {
        name: "list_vms",
        description: "List virtual machines with their status, resources and node.",
        method: "GET",
        path: "/vms",
        body_keys: &[],
        query_keys: &[],
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: schema_none,
    },
    Tool {
        name: "get_vm",
        description: "Get one virtual machine: spec, status, IP addresses and conditions.",
        method: "GET",
        path: "/vms/{name}",
        body_keys: &[],
        query_keys: &[],
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: schema_vm,
    },
    Tool {
        name: "list_snapshots",
        description: "List the snapshots of a virtual machine.",
        method: "GET",
        path: "/vms/{name}/snapshots",
        body_keys: &[],
        query_keys: &[],
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: schema_vm,
    },
    Tool {
        name: "cluster_health",
        description: "Check that the Zorvia API and its cluster connection are healthy.",
        method: "GET",
        path: "/health",
        body_keys: &[],
        query_keys: &[],
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: schema_none,
    },
    Tool {
        name: "start_vm",
        description: "Power on a virtual machine.",
        method: "POST",
        path: "/vms/{name}/start",
        body_keys: &[],
        query_keys: &[],
        read_only: false,
        destructive: false,
        idempotent: true,
        schema: schema_vm,
    },
    Tool {
        name: "stop_vm",
        description: "Power off a virtual machine. Running workloads in the guest are interrupted.",
        method: "POST",
        path: "/vms/{name}/stop",
        body_keys: &[],
        query_keys: &[],
        read_only: false,
        destructive: false,
        idempotent: true,
        schema: schema_vm,
    },
    Tool {
        name: "restart_vm",
        description: "Restart a virtual machine. Running workloads in the guest are interrupted.",
        method: "POST",
        path: "/vms/{name}/restart",
        body_keys: &[],
        query_keys: &[],
        read_only: false,
        destructive: false,
        idempotent: false,
        schema: schema_vm,
    },
    Tool {
        name: "create_vm",
        description: "Create a virtual machine from an image with the given CPU, memory and disk.",
        method: "POST",
        path: "/vms",
        body_keys: &[
            "name",
            "image",
            "cpus",
            "memory",
            "disk",
            "start",
            "guest_os",
            "tenant",
            "labels",
            "expose_ssh",
        ],
        query_keys: &[],
        read_only: false,
        destructive: false,
        idempotent: false,
        schema: schema_create_vm,
    },
    Tool {
        name: "delete_vm",
        description: "Permanently delete a virtual machine. Requires confirm=true.",
        method: "DELETE",
        path: "/vms/{name}",
        body_keys: &[],
        query_keys: &[],
        read_only: false,
        destructive: true,
        idempotent: true,
        schema: schema_vm_confirm,
    },
    Tool {
        name: "create_snapshot",
        description: "Take a snapshot of a virtual machine.",
        method: "POST",
        path: "/vms/{name}/snapshots",
        body_keys: &["name", "description", "snapshot_type"],
        query_keys: &[],
        read_only: false,
        destructive: false,
        idempotent: false,
        schema: schema_create_snapshot,
    },
    Tool {
        name: "delete_snapshot",
        description: "Permanently delete a snapshot (a recovery point). Requires confirm=true.",
        method: "DELETE",
        path: "/vms/{name}/snapshots/{id}",
        body_keys: &[],
        query_keys: &[],
        read_only: false,
        destructive: true,
        idempotent: true,
        schema: schema_snapshot_confirm,
    },
    Tool {
        name: "revert_snapshot",
        description: "Revert a virtual machine to a snapshot, discarding changes made since. Requires confirm=true.",
        method: "POST",
        path: "/vms/{name}/snapshots/{id}/revert",
        body_keys: &[],
        query_keys: &[],
        read_only: false,
        destructive: true,
        idempotent: false,
        schema: schema_snapshot_confirm,
    },
    Tool {
        name: "list_events",
        description: "Recent cluster events (warnings and notices) in the server's namespace.",
        method: "GET",
        path: "/events",
        body_keys: &[],
        query_keys: &[],
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: schema_none,
    },
    Tool {
        name: "get_vm_metrics",
        description: "CPU, memory and disk usage of one virtual machine.",
        method: "GET",
        path: "/vms/{name}/metrics",
        body_keys: &[],
        query_keys: &[],
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: schema_vm,
    },
    Tool {
        name: "list_disks",
        description: "List the disks of a virtual machine (source, size, bus).",
        method: "GET",
        path: "/vms/{name}/disks",
        body_keys: &[],
        query_keys: &[],
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: schema_vm,
    },
    Tool {
        name: "list_vm_interfaces",
        description: "List the network interfaces of a virtual machine. (The REST API has no cluster-wide network listing.)",
        method: "GET",
        path: "/vms/{name}/interfaces",
        body_keys: &[],
        query_keys: &[],
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: schema_vm,
    },
    Tool {
        name: "list_templates",
        description: "List the VM templates that can be deployed.",
        method: "GET",
        path: "/templates",
        body_keys: &[],
        query_keys: &[],
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: schema_none,
    },
    Tool {
        name: "query_audit",
        description: "Query the audit trail, newest first, optionally filtered. Needs cluster.admin; other callers get 403 and do not see this tool listed.",
        method: "GET",
        path: "/audit/logs",
        body_keys: &[],
        query_keys: &["user", "action", "resource_type", "resource_name", "status"],
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: schema_audit_query,
    },
    Tool {
        name: "resize_vm",
        description: "Set a virtual machine's vCPU count and/or memory. A running VM can only grow, within its hotplug headroom; otherwise stop it first.",
        method: "POST",
        path: "/vms/{name}/resize",
        body_keys: &["cpus", "memory_mib"],
        query_keys: &[],
        read_only: false,
        destructive: false,
        idempotent: true,
        schema: schema_resize_vm,
    },
    read_tool(
        "list_hosts",
        "List the hosts (cluster nodes) with their capacity and the vCPU and memory assigned to VMs on each.",
        "/hosts",
        schema_none,
    ),
    read_tool(
        "get_resource_advice",
        "Right-sizing and idle-VM recommendations calculated from usage the server measured. VMs without enough history are only counted.",
        "/optimization/recommendations",
        schema_none,
    ),
    read_tool(
        "list_tasks",
        "Recent background tasks (backups, restores, migrations and so on) with their state and error. Needs cluster.admin.",
        "/operations",
        schema_none,
    ),
    read_tool(
        "get_task",
        "One background task: state, phase, error and result. Needs cluster.admin.",
        "/operations/{id}",
        schema_task,
    ),
    Tool {
        name: PLAN_CHANGE,
        description: "Preview a change WITHOUT applying it: shows the target's current state and the REST call that would be made, and for destructive tools returns a single-use approval_token. A preview, not a simulation of the cluster's outcome. Show it to the user before calling the destructive tool.",
        // The lookup it replays; the tool itself never mutates.
        method: "GET",
        path: "/vms/{name}",
        body_keys: &[],
        query_keys: &[],
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: schema_plan_change,
    },
];

fn tool_json(t: &Tool) -> Value {
    json!({
        "name": t.name,
        "description": t.description,
        "inputSchema": (t.schema)(),
        "annotations": {
            "readOnlyHint": t.read_only,
            "destructiveHint": t.destructive,
            "idempotentHint": t.idempotent,
            "openWorldHint": false
        }
    })
}

/// Whether `tools/list` shows this tool to the caller. Purely cosmetic: hiding a tool grants and
/// removes nothing, because REST re-checks every call.
fn tool_visible(t: &Tool, ctx: &McpContext<'_>) -> bool {
    let path = t.path.replace("{name}", "x").replace("{id}", "x");
    ctx.can(t.method, &path)
}

/// A path segment is a Kubernetes-style name. Anything else (slashes, dots-only, `..`, `?`, `#`,
/// `%`) is refused so an argument can never steer the request to a different REST route.
pub fn valid_segment(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 253
        && s != "."
        && s != ".."
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'))
}

/// Build the REST path and body for a tool call, or explain what is wrong with the arguments.
fn namespace_arg(args: &Map<String, Value>) -> Result<Option<&str>, String> {
    match args.get("namespace") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(v)) if valid_segment(v) => Ok(Some(v)),
        Some(_) => Err("argument 'namespace' must be a plain namespace name".to_string()),
    }
}

pub fn build_request(
    tool: &Tool,
    args: &Map<String, Value>,
) -> Result<(String, Option<Value>), String> {
    let mut path = tool.path.to_string();
    for key in ["name", "id"] {
        let placeholder = format!("{{{key}}}");
        if !path.contains(&placeholder) {
            continue;
        }
        let value = args
            .get(key)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("missing required string argument '{key}'"))?;
        if !valid_segment(value) {
            return Err(format!(
                "argument '{key}' must be a plain name (letters, digits, '-', '.', '_')"
            ));
        }
        path = path.replace(&placeholder, value);
    }

    let mut query = Vec::new();
    for key in tool.query_keys {
        match args.get(*key) {
            None | Some(Value::Null) => {}
            Some(Value::String(v)) if v.len() <= 200 && !v.chars().any(char::is_control) => {
                query.push(format!("{key}={}", urlencoding::encode(v)));
            }
            Some(_) => {
                return Err(format!(
                    "argument '{key}' must be a string of at most 200 characters"
                ))
            }
        }
    }
    // A VM tool acts in the namespace it is given; without one, in the server's own.
    if tool.path.starts_with("/vms/{name}") {
        if let Some(namespace) = namespace_arg(args)? {
            query.push(format!("namespace={namespace}"));
        }
    }
    if !query.is_empty() {
        path.push('?');
        path.push_str(&query.join("&"));
    }

    let body = if tool.body_keys.is_empty() {
        None
    } else {
        let mut map = Map::new();
        for key in tool.body_keys {
            // create_snapshot addresses the VM as `name`, so the snapshot's own name travels as
            // `snapshot_name` and is sent to the REST API as `name`.
            let (arg_key, body_key) = if tool.name == "create_snapshot" && *key == "name" {
                ("snapshot_name", "name")
            } else {
                (*key, *key)
            };
            if let Some(v) = args.get(arg_key).filter(|v| !v.is_null()) {
                map.insert(body_key.to_string(), v.clone());
            }
        }
        Some(Value::Object(map))
    };
    Ok((path, body))
}

fn rpc_result(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn rpc_error(id: &Value, code: i64, message: impl Into<String>) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message.into() } })
}

fn tool_text(text: String, is_error: bool) -> Value {
    let text = if text.chars().count() > MAX_RESULT_CHARS {
        let cut: String = text.chars().take(MAX_RESULT_CHARS).collect();
        format!("{cut}\n… [truncated]")
    } else {
        text
    };
    json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
}

/// Pull a human message out of a REST error body, whatever envelope it uses.
fn error_message(body: &Value) -> String {
    let candidates = [
        body.pointer("/error/message"),
        body.pointer("/message"),
        body.pointer("/error"),
        body.pointer("/data/message"),
    ];
    for c in candidates.into_iter().flatten() {
        if let Some(s) = c.as_str() {
            if !s.is_empty() {
                return s.to_string();
            }
        }
    }
    if body.is_null() {
        String::new()
    } else {
        body.to_string()
    }
}

/// Render a REST outcome as a tool result.
fn rest_result(res: &DispatchResult) -> Value {
    if (200..300).contains(&res.status) {
        let text = if res.body.is_null() {
            format!("OK ({})", res.status)
        } else {
            serde_json::to_string_pretty(&res.body).unwrap_or_else(|_| res.body.to_string())
        };
        tool_text(text, false)
    } else {
        tool_text(rest_error_text(res), true)
    }
}

fn rest_error_text(res: &DispatchResult) -> String {
    let msg = error_message(&res.body);
    let hint = match res.status {
        401 => " (the credential was rejected)",
        403 => " (the credential lacks permission for this action)",
        404 => " (not found)",
        _ => "",
    };
    format!("HTTP {}{hint}: {msg}", res.status)
}

/// Gate for destructive tools. `Ok(())` lets the call through to REST (which still checks
/// permissions); `Err(text)` refuses it without touching the cluster.
fn check_destructive(
    tool: &Tool,
    args: &Map<String, Value>,
    cfg: &McpConfig,
    ctx: &McpContext<'_>,
) -> Result<(), String> {
    match args.get("approval_token") {
        None | Some(Value::Null) => {}
        Some(Value::String(token)) => {
            // An explicit token must verify; there is no fallback to confirm=true.
            return approval::verify_and_consume(
                &ctx.approval_key,
                ctx.replay,
                token,
                &ctx.caller,
                tool.name,
                args,
                ctx.now,
            )
            .map_err(|why| format!("Refused: {why}. Nothing was changed."));
        }
        Some(_) => return Err("Refused: approval_token must be a string.".to_string()),
    }
    if cfg.require_approval {
        return Err(format!(
            "Refused: this server requires an approval_token for {0}. Call plan_change with tool=\"{0}\" and \
             the same arguments, show the preview to the user, and pass the returned approval_token \
             after they agree. confirm=true is not accepted here.",
            tool.name
        ));
    }
    if args.get("confirm").and_then(Value::as_bool) != Some(true) {
        return Err(format!(
            "Refused: {0} is destructive and was not confirmed. Call plan_change to preview it, explain \
             the impact to the user, and pass the returned approval_token (or, if this server still \
             allows it, confirm=true) only after they agree.",
            tool.name
        ));
    }
    Ok(())
}

async fn call_tool(
    params: &Value,
    disp: &dyn Dispatcher,
    cfg: &McpConfig,
    ctx: &McpContext<'_>,
) -> Result<Value, (i64, String)> {
    let name = params.get("name").and_then(Value::as_str).ok_or((
        INVALID_PARAMS,
        "tools/call requires a string 'name'".to_string(),
    ))?;
    let tool = TOOLS
        .iter()
        .find(|t| t.name == name && !cfg.disabled_tools.contains(t.name))
        .ok_or((INVALID_PARAMS, format!("Unknown tool: {name}")))?;

    let empty = Map::new();
    let args = match params.get("arguments") {
        None | Some(Value::Null) => &empty,
        Some(Value::Object(m)) => m,
        Some(_) => return Err((INVALID_PARAMS, "'arguments' must be an object".to_string())),
    };

    if tool.name == PLAN_CHANGE {
        return Ok(plan_change(args, disp, cfg, ctx).await);
    }

    if tool.destructive {
        if let Err(text) = check_destructive(tool, args, cfg, ctx) {
            return Ok(tool_text(text, true));
        }
    }

    let (path, body) = match build_request(tool, args) {
        Ok(r) => r,
        Err(msg) => return Ok(tool_text(format!("Invalid arguments: {msg}"), true)),
    };

    let res = disp
        .dispatch(tool.method, path, body, ctx.via(tool.name))
        .await;
    Ok(rest_result(&res))
}

fn impact_of(tool: &str) -> &'static str {
    match tool {
        "delete_vm" => "Permanently deletes the virtual machine. Its disks may be removed with it; recovery is possible only from snapshots or backups that exist elsewhere.",
        "delete_snapshot" => "Permanently deletes this snapshot, which removes a recovery point.",
        "revert_snapshot" => "Reverts the VM to the snapshot; changes made since the snapshot are discarded.",
        "stop_vm" | "restart_vm" => "Interrupts workloads running in the guest.",
        "resize_vm" => "Changes the VM's vCPUs or memory; a stopped VM gets the new size at next start.",
        "create_vm" => "Creates a new VM and consumes cluster resources.",
        _ => "Changes cluster state.",
    }
}

/// `plan_change`: describe what a mutating tool call would do, without doing it. Everything it
/// reads goes through the same replay as any other tool (the caller's credential), and the only
/// side effect is minting an approval token for destructive tools. It is a preview of the REST
/// call and the object's current state, not a prediction of the cluster's reaction.
async fn plan_change(
    args: &Map<String, Value>,
    disp: &dyn Dispatcher,
    cfg: &McpConfig,
    ctx: &McpContext<'_>,
) -> Value {
    let err = |m: String| tool_text(m, true);
    let Some(target_name) = args.get("tool").and_then(Value::as_str) else {
        return err("Invalid arguments: 'tool' must be a string".to_string());
    };
    let target = TOOLS.iter().find(|t| {
        t.name == target_name
            && !cfg.disabled_tools.contains(t.name)
            && !t.read_only
            && t.name != PLAN_CHANGE
    });
    let Some(target) = target else {
        return err(format!(
            "Invalid arguments: '{target_name}' is not a mutating tool that can be planned"
        ));
    };
    let target_args = match args.get("arguments") {
        Some(Value::Object(m)) => m,
        _ => return err("Invalid arguments: 'arguments' must be an object".to_string()),
    };
    let (path, body) = match build_request(target, target_args) {
        Ok(r) => r,
        Err(msg) => return err(format!("Invalid arguments: {msg}")),
    };
    if !ctx.can(target.method, &path) {
        let route = path.split('?').next().unwrap_or(&path);
        let need = required_permission(target.method, route)
            .map(|p| p.as_str())
            .unwrap_or("a permission");
        return err(format!(
            "Not planned: this credential lacks {need}, so {target_name} would be refused (HTTP 403). \
             No approval token was issued."
        ));
    }

    let via = ctx.via(PLAN_CHANGE);
    let mut out = json!({
        "preview": true,
        "applied": false,
        "note": "Preview only; nothing was changed. This shows the object's current state and the REST call that would be made. It does not simulate the cluster's result.",
        "tool": target_name,
        "arguments": Value::Object(target_args.iter().filter(|(k, _)| k.as_str() != "approval_token" && k.as_str() != "confirm").map(|(k, v)| (k.clone(), v.clone())).collect()),
        "would_call": { "method": target.method, "path": format!("/api{path}"), "body": body },
        "impact": impact_of(target_name),
    });

    // Current state of the target VM (and snapshots, for snapshot tools), read as the caller.
    if let Some(vm) = target_args.get("name").and_then(Value::as_str) {
        if target.name != "create_vm" {
            // `build_request` above has already refused a malformed namespace.
            let suffix = match namespace_arg(target_args) {
                Ok(Some(ns)) => format!("?namespace={ns}"),
                _ => String::new(),
            };
            let vm_path = format!("/vms/{vm}{suffix}");
            let res = disp.dispatch("GET", vm_path, None, via.clone()).await;
            if !(200..300).contains(&res.status) {
                return err(format!(
                    "Not planned: could not read the target ({}). No approval token was issued.",
                    rest_error_text(&res)
                ));
            }
            out["current_state"] = res.body;
            if target_args.contains_key("id") {
                let res = disp
                    .dispatch(
                        "GET",
                        format!("/vms/{vm}/snapshots{suffix}"),
                        None,
                        via.clone(),
                    )
                    .await;
                out["snapshots"] = if (200..300).contains(&res.status) {
                    res.body
                } else {
                    json!({ "error": rest_error_text(&res) })
                };
            }
            if let Some(desired) = args.get("desired").filter(|v| v.is_object()) {
                let res = disp
                    .dispatch(
                        "POST",
                        format!("/vms/{vm}/plan{suffix}"),
                        Some(json!({ "desired": desired })),
                        via.clone(),
                    )
                    .await;
                out["change_plan"] = if (200..300).contains(&res.status) {
                    res.body
                } else {
                    json!({ "error": rest_error_text(&res) })
                };
            }
        }
    }

    if target.destructive {
        let (token, exp) = approval::issue(
            &ctx.approval_key,
            &ctx.caller,
            target.name,
            target_args,
            ctx.now,
        );
        out["approval"] = json!({
            "approval_token": token,
            "expires_at_unix": exp,
            "expires_in_seconds": approval::TOKEN_TTL_SECS,
            "single_use": true,
            "how_to_use": format!("After the user agrees, call {} with exactly these arguments plus approval_token.", target.name),
        });
    }
    tool_text(
        serde_json::to_string_pretty(&out).unwrap_or_else(|_| out.to_string()),
        false,
    )
}

async fn handle_one(
    msg: &Value,
    disp: &dyn Dispatcher,
    cfg: &McpConfig,
    ctx: &McpContext<'_>,
) -> Option<Value> {
    let Some(obj) = msg.as_object() else {
        return Some(rpc_error(
            &Value::Null,
            INVALID_REQUEST,
            "request must be a JSON object",
        ));
    };
    // A message with no id is a notification: it never gets a response.
    let id = obj.get("id").cloned();
    let method = obj.get("method").and_then(Value::as_str);
    let Some(method) = method else {
        // A response from the client to a server request. We send none, so ignore it.
        return id.map(|id| rpc_error(&id, INVALID_REQUEST, "missing 'method'"));
    };
    let params = obj.get("params").cloned().unwrap_or(Value::Null);

    let result: Result<Value, (i64, String)> = match method {
        "initialize" => {
            let requested = params.get("protocolVersion").and_then(Value::as_str);
            let version = requested
                .filter(|v| SUPPORTED_VERSIONS.contains(v))
                .unwrap_or(LATEST_PROTOCOL_VERSION);
            Ok(json!({
                "protocolVersion": version,
                "capabilities": {
                    "tools": { "listChanged": false },
                    "resources": { "subscribe": false, "listChanged": false },
                    "prompts": { "listChanged": false }
                },
                "serverInfo": { "name": "zorvia", "version": env!("CARGO_PKG_VERSION") },
                "instructions": INSTRUCTIONS
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => {
            let tools: Vec<Value> = TOOLS
                .iter()
                .filter(|t| !cfg.disabled_tools.contains(t.name))
                .filter(|t| tool_visible(t, ctx))
                .map(tool_json)
                .collect();
            Ok(json!({ "tools": tools }))
        }
        "tools/call" => call_tool(&params, disp, cfg, ctx).await,
        "resources/list" => Ok(resources::list(ctx)),
        "resources/templates/list" => Ok(resources::templates()),
        "resources/read" => resources::read(&params, disp, ctx).await,
        "prompts/list" => Ok(resources::prompts_list()),
        "prompts/get" => resources::prompt_get(&params),
        m if m.starts_with("notifications/") => return None,
        other => Err((METHOD_NOT_FOUND, format!("Method not found: {other}"))),
    };

    let id = id?;
    Some(match result {
        Ok(r) => rpc_result(&id, r),
        Err((code, msg)) => rpc_error(&id, code, msg),
    })
}

/// Handle one JSON-RPC payload (a single message or a batch). Returns `None` when nothing must be
/// sent back (notifications only).
pub async fn handle_payload(
    payload: &Value,
    disp: &dyn Dispatcher,
    cfg: &McpConfig,
    ctx: &McpContext<'_>,
) -> Option<Value> {
    match payload {
        Value::Array(items) if items.is_empty() => {
            Some(rpc_error(&Value::Null, INVALID_REQUEST, "empty batch"))
        }
        Value::Array(items) => {
            let mut out = Vec::new();
            for item in items {
                if let Some(r) = handle_one(item, disp, cfg, ctx).await {
                    out.push(r);
                }
            }
            if out.is_empty() {
                None
            } else {
                Some(Value::Array(out))
            }
        }
        other => handle_one(other, disp, cfg, ctx).await,
    }
}

/// Response for a body that is not valid JSON.
pub fn parse_error() -> Value {
    rpc_error(&Value::Null, PARSE_ERROR, "Parse error")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Records every REST call and answers with a canned result.
    struct Canned {
        calls: Mutex<Vec<(String, String, Option<Value>)>>,
        vias: Mutex<Vec<String>>,
        reply: DispatchResult,
    }

    impl Canned {
        fn new(status: u16, body: Value) -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                vias: Mutex::new(Vec::new()),
                reply: DispatchResult { status, body },
            }
        }
        fn calls(&self) -> Vec<(String, String, Option<Value>)> {
            self.calls.lock().unwrap().clone()
        }
        fn vias(&self) -> Vec<String> {
            self.vias.lock().unwrap().clone()
        }
    }

    impl Dispatcher for Canned {
        fn dispatch<'a>(
            &'a self,
            method: &'static str,
            path: String,
            body: Option<Value>,
            via: String,
        ) -> BoxFuture<'a, DispatchResult> {
            self.vias.lock().unwrap().push(via);
            self.calls
                .lock()
                .unwrap()
                .push((method.to_string(), path, body));
            let r = self.reply.clone();
            Box::pin(async move { r })
        }
    }

    fn call(name: &str, args: Value) -> Value {
        json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": { "name": name, "arguments": args } })
    }

    fn store() -> &'static ReplayStore {
        // One store per test binary is fine: every token carries a random id.
        ReplayStore::global()
    }

    fn ctx_with(caller: &str, perms: Option<Vec<ApiPermission>>) -> McpContext<'static> {
        McpContext {
            caller: caller.to_string(),
            permissions: perms,
            client: "test-client".to_string(),
            approval_key: approval::derive_key("unit-test-secret-unit-test-secret-0123"),
            replay: store(),
            now: 1_000_000,
        }
    }

    fn ctx() -> McpContext<'static> {
        ctx_with("api-token:t1", None)
    }

    async fn run(msg: Value, d: &Canned) -> Option<Value> {
        handle_payload(&msg, d, &McpConfig::default(), &ctx()).await
    }

    async fn run_as(
        msg: Value,
        d: &Canned,
        cfg: &McpConfig,
        c: &McpContext<'static>,
    ) -> Option<Value> {
        handle_payload(&msg, d, cfg, c).await
    }

    #[tokio::test]
    async fn initialize_negotiates_version_and_advertises_tools() {
        let d = Canned::new(200, Value::Null);
        let r = run(
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}),
            &d,
        )
        .await
        .unwrap();
        assert_eq!(r["result"]["protocolVersion"], "2024-11-05");
        assert!(r["result"]["capabilities"]["tools"].is_object());
        assert_eq!(r["result"]["serverInfo"]["name"], "zorvia");

        let r = run(
            json!({"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}),
            &d,
        )
        .await
        .unwrap();
        assert_eq!(r["result"]["protocolVersion"], LATEST_PROTOCOL_VERSION);
    }

    #[tokio::test]
    async fn notifications_get_no_response() {
        let d = Canned::new(200, Value::Null);
        assert!(run(
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            &d
        )
        .await
        .is_none());
    }

    #[tokio::test]
    async fn tools_list_has_valid_schemas_and_annotations() {
        let d = Canned::new(200, Value::Null);
        let r = run(json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}), &d)
            .await
            .unwrap();
        let tools = r["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), TOOLS.len());
        for t in tools {
            assert_eq!(t["inputSchema"]["type"], "object", "{}", t["name"]);
            assert!(t["annotations"]["readOnlyHint"].is_boolean());
        }
        let del = tools.iter().find(|t| t["name"] == "delete_vm").unwrap();
        assert_eq!(del["annotations"]["destructiveHint"], true);
        assert_eq!(del["inputSchema"]["required"], json!(["name"]));
        assert!(del["inputSchema"]["properties"]["approval_token"].is_object());
        assert!(del["inputSchema"]["properties"]["confirm"].is_object());
    }

    #[test]
    fn tool_names_are_unique_and_destructive_tools_accept_approval() {
        let mut seen = HashSet::new();
        for t in TOOLS {
            assert!(seen.insert(t.name), "duplicate tool {}", t.name);
            assert!(!(t.read_only && t.destructive), "{}", t.name);
            if t.destructive {
                let schema = (t.schema)();
                for k in ["confirm", "approval_token"] {
                    assert!(
                        schema["properties"][k].is_object(),
                        "{} must accept {k}",
                        t.name
                    );
                }
            }
            if t.read_only {
                assert_eq!(t.method, "GET", "{}", t.name);
                assert!(t.body_keys.is_empty(), "{}", t.name);
            }
        }
    }

    #[tokio::test]
    async fn read_tool_maps_to_get_and_returns_body() {
        let d = Canned::new(200, json!({"name":"web-1","status":"Running"}));
        let r = run(call("get_vm", json!({"name":"web-1"})), &d)
            .await
            .unwrap();
        assert_eq!(d.calls(), vec![("GET".into(), "/vms/web-1".into(), None)]);
        assert_eq!(r["result"]["isError"], false);
        assert!(r["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Running"));
    }

    #[tokio::test]
    async fn power_tool_posts_without_body() {
        let d = Canned::new(204, Value::Null);
        let r = run(call("start_vm", json!({"name":"web-1"})), &d)
            .await
            .unwrap();
        assert_eq!(
            d.calls(),
            vec![("POST".into(), "/vms/web-1/start".into(), None)]
        );
        assert_eq!(r["result"]["content"][0]["text"], "OK (204)");
    }

    #[tokio::test]
    async fn create_vm_forwards_only_declared_keys() {
        let d = Canned::new(201, json!({"name":"x"}));
        run(
            call(
                "create_vm",
                json!({"name":"x","image":"quay.io/a:1","cpus":2,"memory":2048,"cpu_dedicated_placement":true,"unknown":1}),
            ),
            &d,
        )
        .await
        .unwrap();
        let calls = d.calls();
        assert_eq!(calls[0].0, "POST");
        assert_eq!(calls[0].1, "/vms");
        let body = calls[0].2.clone().unwrap();
        assert_eq!(body["cpus"], 2);
        assert!(body.get("cpu_dedicated_placement").is_none());
        assert!(body.get("unknown").is_none());
    }

    #[tokio::test]
    async fn create_snapshot_sends_snapshot_name_as_name() {
        let d = Canned::new(201, json!({}));
        run(
            call(
                "create_snapshot",
                json!({"name":"web-1","snapshot_name":"before-upgrade","snapshot_type":"Disk"}),
            ),
            &d,
        )
        .await
        .unwrap();
        let calls = d.calls();
        assert_eq!(calls[0].1, "/vms/web-1/snapshots");
        let body = calls[0].2.clone().unwrap();
        assert_eq!(body["name"], "before-upgrade");
        assert_eq!(body["snapshot_type"], "Disk");
    }

    #[tokio::test]
    async fn destructive_tools_refuse_without_confirm_and_never_call_rest() {
        let d = Canned::new(204, Value::Null);
        for (tool, args) in [
            ("delete_vm", json!({"name":"web-1"})),
            ("delete_vm", json!({"name":"web-1","confirm":false})),
            ("delete_vm", json!({"name":"web-1","confirm":"true"})),
            ("delete_snapshot", json!({"name":"web-1","id":"s1"})),
            ("revert_snapshot", json!({"name":"web-1","id":"s1"})),
        ] {
            let r = run(call(tool, args), &d).await.unwrap();
            assert_eq!(r["result"]["isError"], true, "{tool}");
            assert!(r["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("confirm=true"));
        }
        assert!(d.calls().is_empty());

        run(
            call("delete_vm", json!({"name":"web-1","confirm":true})),
            &d,
        )
        .await
        .unwrap();
        assert_eq!(
            d.calls(),
            vec![("DELETE".into(), "/vms/web-1".into(), None)]
        );
    }

    #[tokio::test]
    async fn path_arguments_cannot_escape_their_segment() {
        let d = Canned::new(200, Value::Null);
        for bad in [
            "../v1/users",
            "a/b",
            "..",
            ".",
            "",
            "a?x=1",
            "a#b",
            "a%2fb",
            "a b",
        ] {
            let r = run(call("get_vm", json!({"name": bad})), &d).await.unwrap();
            assert_eq!(r["result"]["isError"], true, "{bad:?}");
        }
        let r = run(call("get_vm", json!({})), &d).await.unwrap();
        assert_eq!(r["result"]["isError"], true);
        assert!(d.calls().is_empty());
    }

    #[tokio::test]
    async fn rest_errors_surface_as_tool_errors_with_a_hint() {
        let d = Canned::new(
            403,
            json!({"error":"FORBIDDEN","message":"Missing permission: vm.power"}),
        );
        let r = run(call("stop_vm", json!({"name":"web-1"})), &d)
            .await
            .unwrap();
        assert_eq!(r["result"]["isError"], true);
        let text = r["result"]["content"][0]["text"].as_str().unwrap();
        assert!(
            text.contains("403") && text.contains("Missing permission: vm.power"),
            "{text}"
        );
    }

    #[tokio::test]
    async fn unknown_and_disabled_tools_are_invalid_params() {
        let d = Canned::new(200, Value::Null);
        let r = run(call("drop_database", json!({})), &d).await.unwrap();
        assert_eq!(r["error"]["code"], INVALID_PARAMS);

        let cfg = McpConfig {
            disabled_tools: ["delete_vm".to_string()].into_iter().collect(),
            ..Default::default()
        };
        let r = handle_payload(
            &call("delete_vm", json!({"name":"a","confirm":true})),
            &d,
            &cfg,
            &ctx(),
        )
        .await
        .unwrap();
        assert_eq!(r["error"]["code"], INVALID_PARAMS);
        let list = handle_payload(
            &json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
            &d,
            &cfg,
            &ctx(),
        )
        .await
        .unwrap();
        assert!(!list["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["name"] == "delete_vm"));
        assert!(d.calls().is_empty());
    }

    #[tokio::test]
    async fn unknown_method_and_batches() {
        let d = Canned::new(200, Value::Null);
        let r = run(
            json!({"jsonrpc":"2.0","id":1,"method":"sampling/createMessage"}),
            &d,
        )
        .await
        .unwrap();
        assert_eq!(r["error"]["code"], METHOD_NOT_FOUND);

        let r = run(
            json!([
                {"jsonrpc":"2.0","id":1,"method":"ping"},
                {"jsonrpc":"2.0","method":"notifications/initialized"}
            ]),
            &d,
        )
        .await
        .unwrap();
        assert_eq!(r.as_array().unwrap().len(), 1);
        assert!(run(json!([]), &d).await.unwrap()["error"]["code"] == INVALID_REQUEST);
    }

    /// Every tool must point at a route that really exists in the router. If a REST route is
    /// renamed, this fails instead of the tool silently returning 404 in production.
    #[test]
    fn every_tool_path_is_a_registered_route() {
        let router_src = include_str!("../api/http_server.rs");
        for t in TOOLS {
            let needle = format!("\"{}\"", t.path);
            assert!(
                router_src.contains(&needle),
                "tool {} -> {} {} is not registered in http_server.rs",
                t.name,
                t.method,
                t.path
            );
            assert!(
                !t.path.starts_with("/mcp"),
                "{} must not target MCP itself",
                t.name
            );
        }
    }

    /// The permission each tool needs is decided by the REST layer. Pin it so a change to
    /// `required_permission` that loosens a tool is noticed (and docs/MCP.md stays true).
    #[test]
    fn tool_permissions_match_the_documented_table() {
        use crate::api::auth::permissions::required_permission;
        use crate::api::auth::ApiPermission::*;
        let expected = [
            ("list_vms", None),
            ("get_vm", None),
            ("list_snapshots", None),
            ("cluster_health", None),
            ("start_vm", Some(VmPower)),
            ("stop_vm", Some(VmPower)),
            ("restart_vm", Some(VmPower)),
            ("create_vm", Some(VmCreate)),
            ("create_snapshot", Some(VmCreate)),
            ("revert_snapshot", Some(VmCreate)),
            ("delete_vm", Some(VmDelete)),
            ("delete_snapshot", Some(VmDelete)),
            ("list_events", None),
            ("get_vm_metrics", None),
            ("list_disks", None),
            ("list_vm_interfaces", None),
            ("list_templates", None),
            ("query_audit", Some(ClusterAdmin)),
            ("resize_vm", Some(VmCreate)),
            ("list_hosts", None),
            ("get_resource_advice", None),
            ("list_tasks", Some(ClusterAdmin)),
            ("get_task", Some(ClusterAdmin)),
            ("plan_change", None),
        ];
        assert_eq!(
            expected.len(),
            TOOLS.len(),
            "a tool was added without a documented permission"
        );
        for (name, want) in expected {
            let t = TOOLS.iter().find(|t| t.name == name).unwrap();
            let path = t.path.replace("{name}", "vm1").replace("{id}", "s1");
            assert_eq!(required_permission(t.method, &path), want, "{name}");
            // and the table's own claim agrees with the REST gate
            assert_eq!(t.read_only, t.method == "GET", "{name}");
        }
    }

    const ADMIN_READS: &[&str] = &["query_audit", "list_tasks", "get_task"];

    #[test]
    fn read_only_tools_need_no_write_permission_for_any_viewer() {
        use crate::api::auth::permissions::{permissions_for_role, required_permission};
        use crate::api::auth::Role;
        let viewer = permissions_for_role(&Role::Viewer);
        // read-only tools either need nothing or something a viewer holds, except those REST
        // reserves for cluster admins.
        for t in TOOLS
            .iter()
            .filter(|t| t.read_only && !ADMIN_READS.contains(&t.name))
        {
            let path = t.path.replace("{name}", "vm1");
            match required_permission(t.method, &path) {
                None => {}
                Some(p) => assert!(
                    viewer.contains(&p),
                    "viewer cannot use read-only tool {}",
                    t.name
                ),
            }
        }
        // ...and a viewer must hold none of the permissions that mutating tools require.
        for t in TOOLS.iter().filter(|t| !t.read_only) {
            let path = t.path.replace("{name}", "vm1").replace("{id}", "s1");
            let p = required_permission(t.method, &path).expect("mutating tool needs a permission");
            assert!(!viewer.contains(&p), "viewer would be allowed {}", t.name);
        }
    }

    #[test]
    fn schemas_declare_every_required_argument_as_a_property() {
        for t in TOOLS {
            let s = (t.schema)();
            let props = s["properties"].as_object().unwrap();
            for r in s["required"].as_array().into_iter().flatten() {
                assert!(
                    props.contains_key(r.as_str().unwrap()),
                    "{}: required {r} not a property",
                    t.name
                );
            }
            for k in t.query_keys {
                assert!(props.contains_key(*k), "{}: query key {k}", t.name);
            }
            // every body key must be something the schema advertises
            for k in t.body_keys {
                let arg = if t.name == "create_snapshot" && *k == "name" {
                    "snapshot_name"
                } else {
                    k
                };
                assert!(
                    props.contains_key(arg),
                    "{}: body key {k} not in schema",
                    t.name
                );
            }
            assert_eq!(s["additionalProperties"], false, "{}", t.name);
        }
    }

    #[test]
    fn long_results_are_truncated() {
        let v = tool_text("x".repeat(MAX_RESULT_CHARS + 50), false);
        assert!(v["content"][0]["text"]
            .as_str()
            .unwrap()
            .ends_with("[truncated]"));
    }

    // ---- role-filtered tools/list -------------------------------------------------------

    async fn list_names(perms: Option<Vec<ApiPermission>>) -> Vec<String> {
        let d = Canned::new(200, Value::Null);
        let r = run_as(
            json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
            &d,
            &McpConfig::default(),
            &ctx_with("c", perms),
        )
        .await
        .unwrap();
        r["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect()
    }

    #[tokio::test]
    async fn tools_list_is_filtered_by_the_callers_permissions() {
        use crate::api::auth::permissions::permissions_for_role;
        use crate::api::auth::Role;

        let viewer = list_names(Some(permissions_for_role(&Role::Viewer))).await;
        for t in TOOLS {
            let expected = t.read_only && !ADMIN_READS.contains(&t.name);
            assert_eq!(
                viewer.iter().any(|n| n == t.name),
                expected,
                "viewer {}",
                t.name
            );
        }
        assert!(viewer.contains(&"plan_change".to_string()));

        let user = list_names(Some(permissions_for_role(&Role::User))).await;
        assert!(user.contains(&"create_vm".to_string()));
        assert!(user.contains(&"stop_vm".to_string()));
        assert!(!user.contains(&"delete_vm".to_string()));
        assert!(!user.contains(&"delete_snapshot".to_string()));
        assert!(!user.contains(&"query_audit".to_string()));

        let admin = list_names(Some(permissions_for_role(&Role::Admin))).await;
        assert_eq!(admin.len(), TOOLS.len());

        // unknown permissions: nothing is hidden (REST still decides)
        assert_eq!(list_names(None).await.len(), TOOLS.len());
    }

    #[tokio::test]
    async fn hiding_a_tool_does_not_change_what_call_does() {
        // A viewer can still *call* a hidden tool; the request goes to REST, which says no.
        let d = Canned::new(403, json!({"message":"Missing permission: vm.power"}));
        let viewer = ctx_with("c", Some(vec![ApiPermission::VmRead]));
        let r = run_as(
            call("stop_vm", json!({"name":"web-1"})),
            &d,
            &McpConfig::default(),
            &viewer,
        )
        .await
        .unwrap();
        assert_eq!(r["result"]["isError"], true);
        assert_eq!(d.calls().len(), 1, "the decision stays with REST");
    }

    // ---- new read-only tools ------------------------------------------------------------

    #[tokio::test]
    async fn new_read_tools_map_to_existing_get_routes() {
        let d = Canned::new(200, json!([]));
        for (tool, args, path) in [
            ("list_events", json!({}), "/events"),
            ("get_vm_metrics", json!({"name":"w"}), "/vms/w/metrics"),
            ("list_disks", json!({"name":"w"}), "/vms/w/disks"),
            (
                "list_vm_interfaces",
                json!({"name":"w"}),
                "/vms/w/interfaces",
            ),
            ("list_templates", json!({}), "/templates"),
            ("query_audit", json!({}), "/audit/logs"),
        ] {
            run(call(tool, args), &d).await.unwrap();
            let last = d.calls().pop().unwrap();
            assert_eq!(
                (last.0.as_str(), last.1.as_str(), last.2),
                ("GET", path, None),
                "{tool}"
            );
        }
    }

    #[tokio::test]
    async fn audit_query_filters_are_url_encoded_and_validated() {
        let d = Canned::new(200, json!([]));
        run(
            call(
                "query_audit",
                json!({"user":"a b&c=d","resource_type":"vm","status":"success","bogus":"x"}),
            ),
            &d,
        )
        .await
        .unwrap();
        let path = d.calls()[0].1.clone();
        assert!(path.starts_with("/audit/logs?"), "{path}");
        assert!(path.contains("user=a%20b%26c%3Dd"), "{path}");
        assert!(path.contains("resource_type=vm") && path.contains("status=success"));
        assert!(!path.contains("bogus"));

        let r = run(call("query_audit", json!({"user": 5})), &d)
            .await
            .unwrap();
        assert_eq!(r["result"]["isError"], true);
        assert_eq!(d.calls().len(), 1);
    }

    // ---- plan_change and approval tokens ------------------------------------------------

    fn text_of(r: &Value) -> String {
        r["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .to_string()
    }

    async fn plan(d: &Canned, c: &McpContext<'static>, tool: &str, args: Value) -> Value {
        run_as(
            call("plan_change", json!({"tool": tool, "arguments": args})),
            d,
            &McpConfig::default(),
            c,
        )
        .await
        .unwrap()
    }

    fn token_of(r: &Value) -> String {
        let v: Value = serde_json::from_str(&text_of(r)).unwrap();
        v["approval"]["approval_token"]
            .as_str()
            .unwrap()
            .to_string()
    }

    #[tokio::test]
    async fn plan_change_previews_and_never_mutates() {
        let d = Canned::new(200, json!({"name":"web-1","status":"Running"}));
        let c = ctx();
        let r = plan(&d, &c, "delete_vm", json!({"name":"web-1"})).await;
        assert_eq!(r["result"]["isError"], false, "{r}");
        let v: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert_eq!(v["preview"], true);
        assert_eq!(v["applied"], false);
        assert_eq!(v["would_call"]["method"], "DELETE");
        assert_eq!(v["would_call"]["path"], "/api/vms/web-1");
        assert_eq!(v["current_state"]["status"], "Running");
        assert!(v["note"].as_str().unwrap().contains("does not simulate"));
        assert_eq!(v["approval"]["single_use"], true);
        // only reads reached REST, each tagged with the audit marker
        assert!(d.calls().iter().all(|c| c.0 == "GET"), "{:?}", d.calls());
        assert!(d
            .vias()
            .iter()
            .all(|v| v == "mcp; tool=plan_change; client=test-client"));
    }

    #[tokio::test]
    async fn plan_change_for_non_destructive_tool_issues_no_token() {
        let d = Canned::new(200, json!({"name":"web-1"}));
        let r = plan(&d, &ctx(), "stop_vm", json!({"name":"web-1"})).await;
        let v: Value = serde_json::from_str(&text_of(&r)).unwrap();
        assert!(v.get("approval").is_none());
        assert_eq!(v["would_call"]["path"], "/api/vms/web-1/stop");
    }

    #[tokio::test]
    async fn plan_change_includes_snapshots_and_the_change_planner() {
        let d = Canned::new(200, json!({"x":1}));
        let r = run_as(
            call(
                "plan_change",
                json!({"tool":"revert_snapshot","arguments":{"name":"w","id":"s1"},"desired":{"kind":"VirtualMachine"}}),
            ),
            &d,
            &McpConfig::default(),
            &ctx(),
        )
        .await
        .unwrap();
        let paths: Vec<String> = d.calls().iter().map(|c| c.1.clone()).collect();
        assert_eq!(paths, ["/vms/w", "/vms/w/snapshots", "/vms/w/plan"]);
        assert_eq!(d.calls()[2].0, "POST");
        assert_eq!(
            d.calls()[2].2,
            Some(json!({"desired":{"kind":"VirtualMachine"}}))
        );
        assert!(text_of(&r).contains("change_plan"));
    }

    #[tokio::test]
    async fn plan_change_refuses_unknown_read_only_and_unreachable_targets() {
        let d = Canned::new(200, json!({}));
        for bad in ["get_vm", "plan_change", "drop_database"] {
            let r = plan(&d, &ctx(), bad, json!({"name":"w"})).await;
            assert_eq!(r["result"]["isError"], true, "{bad}");
        }
        // target cannot be read: no token
        let gone = Canned::new(404, json!({"message":"VM not found"}));
        let r = plan(&gone, &ctx(), "delete_vm", json!({"name":"nope"})).await;
        assert_eq!(r["result"]["isError"], true);
        assert!(!text_of(&r).contains("zat1."));
        // credential lacks the permission: no token, and REST is not even asked
        let d = Canned::new(200, json!({}));
        let user = ctx_with(
            "c",
            Some(vec![ApiPermission::VmRead, ApiPermission::VmPower]),
        );
        let r = plan(&d, &user, "delete_vm", json!({"name":"w"})).await;
        assert_eq!(r["result"]["isError"], true);
        assert!(text_of(&r).contains("vm.delete"));
        assert!(d.calls().is_empty());
    }

    #[tokio::test]
    async fn approval_token_authorizes_exactly_once() {
        let d = Canned::new(200, json!({"name":"web-1"}));
        let c = ctx();
        let token = token_of(&plan(&d, &c, "delete_vm", json!({"name":"web-1"})).await);
        let before = d.calls().len();
        let cfg = McpConfig::default();
        let go = || {
            run_as(
                call("delete_vm", json!({"name":"web-1","approval_token":token})),
                &d,
                &cfg,
                &c,
            )
        };
        let r = go().await.unwrap();
        assert_eq!(r["result"]["isError"], false, "{r}");
        assert_eq!(d.calls().len(), before + 1);
        assert_eq!(d.calls().last().unwrap().0, "DELETE");
        assert_eq!(
            d.vias().last().unwrap(),
            "mcp; tool=delete_vm; client=test-client"
        );
        // replay is refused and never reaches REST
        let r = go().await.unwrap();
        assert_eq!(r["result"]["isError"], true);
        assert!(text_of(&r).contains("already used"));
        assert_eq!(d.calls().len(), before + 1);
    }

    #[tokio::test]
    async fn approval_token_is_bound_to_caller_tool_and_arguments() {
        let d = Canned::new(200, json!({"name":"web-1"}));
        let c = ctx_with("api-token:alice", None);
        let token = token_of(&plan(&d, &c, "delete_vm", json!({"name":"web-1"})).await);
        let before = d.calls().len();
        let cfg = McpConfig::default();
        let attempts: Vec<(&str, Value, McpContext<'static>)> = vec![
            (
                "delete_vm",
                json!({"name":"web-2","approval_token":token}),
                ctx_with("api-token:alice", None),
            ),
            (
                "delete_vm",
                json!({"name":"web-1","approval_token":token}),
                ctx_with("api-token:mallory", None),
            ),
            (
                "delete_snapshot",
                json!({"name":"web-1","id":"s","approval_token":token}),
                ctx_with("api-token:alice", None),
            ),
            (
                "delete_vm",
                json!({"name":"web-1","approval_token":"zat1.x.y"}),
                ctx_with("api-token:alice", None),
            ),
            // a bad token does not fall back to confirm=true
            (
                "delete_vm",
                json!({"name":"web-1","confirm":true,"approval_token":"junk"}),
                ctx_with("api-token:alice", None),
            ),
        ];
        for (tool, args, who) in attempts {
            let r = run_as(call(tool, args.clone()), &d, &cfg, &who)
                .await
                .unwrap();
            assert_eq!(r["result"]["isError"], true, "{tool} {args}");
        }
        assert_eq!(d.calls().len(), before, "no refused attempt may reach REST");
        // the genuine holder can still use it: failed attempts did not burn it
        let r = run_as(
            call("delete_vm", json!({"name":"web-1","approval_token":token})),
            &d,
            &cfg,
            &c,
        )
        .await
        .unwrap();
        assert_eq!(r["result"]["isError"], false);
    }

    #[tokio::test]
    async fn expired_tokens_are_refused() {
        let d = Canned::new(200, json!({"name":"w"}));
        let c = ctx();
        let token = token_of(&plan(&d, &c, "delete_vm", json!({"name":"w"})).await);
        let mut later = ctx();
        later.now += approval::TOKEN_TTL_SECS + 1;
        let r = run_as(
            call("delete_vm", json!({"name":"w","approval_token":token})),
            &d,
            &McpConfig::default(),
            &later,
        )
        .await
        .unwrap();
        assert_eq!(r["result"]["isError"], true);
        assert!(text_of(&r).contains("expired"));
    }

    #[tokio::test]
    async fn confirm_still_works_unless_approval_is_required() {
        let d = Canned::new(204, Value::Null);
        let strict = McpConfig {
            require_approval: true,
            ..Default::default()
        };
        let r = run_as(
            call("delete_vm", json!({"name":"w","confirm":true})),
            &d,
            &strict,
            &ctx(),
        )
        .await
        .unwrap();
        assert_eq!(r["result"]["isError"], true);
        assert!(text_of(&r).contains("requires an approval_token"));
        assert!(d.calls().is_empty());

        // legacy mode unchanged
        let r = run(call("delete_vm", json!({"name":"w","confirm":true})), &d)
            .await
            .unwrap();
        assert_eq!(r["result"]["isError"], false);
        assert_eq!(d.calls().len(), 1);
    }

    #[tokio::test]
    async fn tokens_work_for_every_destructive_tool_in_strict_mode() {
        let d = Canned::new(200, json!({"name":"w"}));
        let c = ctx();
        let strict = McpConfig {
            require_approval: true,
            ..Default::default()
        };
        for (tool, args, method) in [
            ("delete_vm", json!({"name":"w"}), "DELETE"),
            ("delete_snapshot", json!({"name":"w","id":"s1"}), "DELETE"),
            ("revert_snapshot", json!({"name":"w","id":"s1"}), "POST"),
        ] {
            let token = token_of(&plan(&d, &c, tool, args.clone()).await);
            let mut a = args.as_object().unwrap().clone();
            a.insert("approval_token".into(), json!(token));
            let r = run_as(call(tool, Value::Object(a)), &d, &strict, &c)
                .await
                .unwrap();
            assert_eq!(r["result"]["isError"], false, "{tool}: {r}");
            assert_eq!(d.calls().last().unwrap().0, method);
        }
    }

    // ---- resources and prompts ----------------------------------------------------------

    #[tokio::test]
    async fn initialize_advertises_resources_and_prompts() {
        let d = Canned::new(200, Value::Null);
        let r = run(
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
            &d,
        )
        .await
        .unwrap();
        let caps = &r["result"]["capabilities"];
        assert!(
            caps["tools"].is_object()
                && caps["resources"].is_object()
                && caps["prompts"].is_object()
        );
    }

    #[tokio::test]
    async fn resources_list_is_role_filtered_and_reads_replay_rest() {
        use crate::api::auth::permissions::permissions_for_role;
        use crate::api::auth::Role;
        let d = Canned::new(200, json!([{"name":"web-1"}]));
        let cfg = McpConfig::default();
        let admin_ctx = ctx_with("c", Some(permissions_for_role(&Role::Admin)));
        let viewer_ctx = ctx_with("c", Some(permissions_for_role(&Role::Viewer)));
        let admin = run_as(
            json!({"jsonrpc":"2.0","id":1,"method":"resources/list"}),
            &d,
            &cfg,
            &admin_ctx,
        )
        .await
        .unwrap();
        let uris = |v: &Value| -> Vec<String> {
            v["result"]["resources"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r["uri"].as_str().unwrap().to_string())
                .collect()
        };
        assert_eq!(
            uris(&admin),
            [
                "zorvia://vms",
                "zorvia://cluster/health",
                "zorvia://audit/recent"
            ]
        );
        let viewer = run_as(
            json!({"jsonrpc":"2.0","id":1,"method":"resources/list"}),
            &d,
            &cfg,
            &viewer_ctx,
        )
        .await
        .unwrap();
        assert_eq!(uris(&viewer), ["zorvia://vms", "zorvia://cluster/health"]);

        let t = run(
            json!({"jsonrpc":"2.0","id":2,"method":"resources/templates/list"}),
            &d,
        )
        .await
        .unwrap();
        assert_eq!(
            t["result"]["resourceTemplates"][0]["uriTemplate"],
            "zorvia://vms/{name}"
        );

        for (uri, path) in [
            ("zorvia://vms", "/vms"),
            ("zorvia://vms/web-1", "/vms/web-1"),
            ("zorvia://cluster/health", "/health"),
            ("zorvia://audit/recent", "/audit/logs"),
        ] {
            let r = run(
                json!({"jsonrpc":"2.0","id":3,"method":"resources/read","params":{"uri":uri}}),
                &d,
            )
            .await
            .unwrap();
            assert_eq!(r["result"]["contents"][0]["uri"], uri, "{r}");
            assert_eq!(r["result"]["contents"][0]["mimeType"], "application/json");
            let last = d.calls().pop().unwrap();
            assert_eq!((last.0.as_str(), last.1.as_str()), ("GET", path));
        }
        assert_eq!(
            d.vias().last().unwrap(),
            "mcp; tool=resources/read; client=test-client"
        );
    }

    #[tokio::test]
    async fn resource_reads_reject_unknown_unsafe_and_forbidden_uris() {
        let d = Canned::new(200, json!([]));
        for uri in [
            "zorvia://nope",
            "zorvia://vms/../x",
            "zorvia://vms/a/b",
            "http://x/vms",
            "zorvia://vms/",
        ] {
            let r = run(
                json!({"jsonrpc":"2.0","id":1,"method":"resources/read","params":{"uri":uri}}),
                &d,
            )
            .await
            .unwrap();
            assert_eq!(r["error"]["code"], -32002, "{uri}");
        }
        // audit/recent for a credential without cluster.admin never reaches REST
        let viewer = ctx_with("c", Some(vec![ApiPermission::VmRead]));
        let r = run_as(
            json!({"jsonrpc":"2.0","id":1,"method":"resources/read","params":{"uri":"zorvia://audit/recent"}}),
            &d,
            &McpConfig::default(),
            &viewer,
        )
        .await
        .unwrap();
        assert!(r["error"].is_object());
        assert!(d.calls().is_empty());
        // REST failures become JSON-RPC errors
        let denied = Canned::new(403, json!({"message":"Missing permission: cluster.admin"}));
        let r = run(json!({"jsonrpc":"2.0","id":1,"method":"resources/read","params":{"uri":"zorvia://audit/recent"}}), &denied)
            .await
            .unwrap();
        assert!(r["error"]["message"].as_str().unwrap().contains("403"));
    }

    #[tokio::test]
    async fn audit_resource_is_capped() {
        let many: Vec<Value> = (0..200).map(|i| json!({"id": i})).collect();
        let d = Canned::new(200, Value::Array(many));
        let r = run(json!({"jsonrpc":"2.0","id":1,"method":"resources/read","params":{"uri":"zorvia://audit/recent"}}), &d)
            .await
            .unwrap();
        let text = r["result"]["contents"][0]["text"].as_str().unwrap();
        let v: Value = serde_json::from_str(text).unwrap();
        assert_eq!(v.as_array().unwrap().len(), 50);
    }

    #[tokio::test]
    async fn prompts_list_and_get() {
        let d = Canned::new(200, Value::Null);
        let r = run(json!({"jsonrpc":"2.0","id":1,"method":"prompts/list"}), &d)
            .await
            .unwrap();
        let names: Vec<&str> = r["result"]["prompts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["provision-vm", "diagnose-vm", "right-size"]);

        let r = run(
            json!({"jsonrpc":"2.0","id":2,"method":"prompts/get","params":{"name":"diagnose-vm","arguments":{"name":"web-1","symptom":"slow disk"}}}),
            &d,
        )
        .await
        .unwrap();
        let text = r["result"]["messages"][0]["content"]["text"]
            .as_str()
            .unwrap();
        assert!(text.contains("'web-1'") && text.contains("slow disk"));
        assert!(!text.contains('{'), "unfilled placeholder: {text}");
        assert_eq!(r["result"]["messages"][0]["role"], "user");

        // every tool a prompt mentions exists
        for p in ["provision-vm", "diagnose-vm", "right-size"] {
            let r = run(json!({"jsonrpc":"2.0","id":2,"method":"prompts/get","params":{"name":p,"arguments":{"name":"a"}}}), &d)
                .await
                .unwrap();
            let text = r["result"]["messages"][0]["content"]["text"]
                .as_str()
                .unwrap()
                .to_string();
            for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
                if (word.starts_with("list_")
                    || word.starts_with("get_")
                    || word.ends_with("_vm")
                    || word == "plan_change"
                    || word == "query_audit")
                    && word.contains('_')
                {
                    assert!(
                        TOOLS.iter().any(|t| t.name == word),
                        "{p} mentions unknown tool {word}"
                    );
                }
            }
        }
        assert!(d.calls().is_empty());
    }

    #[tokio::test]
    async fn prompt_arguments_are_validated() {
        let d = Canned::new(200, Value::Null);
        for params in [
            json!({"name":"diagnose-vm"}),
            json!({"name":"diagnose-vm","arguments":{"name":"../x"}}),
            json!({"name":"diagnose-vm","arguments":{"name":"a","symptom":"x\ny"}}),
            json!({"name":"nope"}),
        ] {
            let r = run(
                json!({"jsonrpc":"2.0","id":1,"method":"prompts/get","params":params}),
                &d,
            )
            .await
            .unwrap();
            assert_eq!(r["error"]["code"], INVALID_PARAMS, "{params}");
        }
    }

    // ---- audit marker -------------------------------------------------------------------

    #[tokio::test]
    async fn every_replayed_call_carries_a_sanitized_via_marker() {
        let d = Canned::new(200, Value::Null);
        let mut c = ctx();
        c.client = "Evil\r\nx-api-key: z; \u{1b}[31m".to_string();
        run_as(call("list_vms", json!({})), &d, &McpConfig::default(), &c)
            .await
            .unwrap();
        let via = d.vias().pop().unwrap();
        assert!(via.starts_with("mcp; tool=list_vms; client="), "{via}");
        assert!(
            !via.contains('\r') && !via.contains('\n') && !via.contains('\u{1b}'),
            "{via:?}"
        );
        let mut c = ctx();
        c.client = String::new();
        assert_eq!(c.via("get_vm"), "mcp; tool=get_vm; client=unknown");
    }
}
