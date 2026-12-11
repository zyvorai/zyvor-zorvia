// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! MCP resources (read-only views of the API) and prompts (canned workflows).
//!
//! A resource read is a GET replayed through REST with the caller's own credential, exactly like
//! a read-only tool, so it can show nothing the credential could not already fetch. Prompts are
//! plain text templates that tell the model which tools to use; they carry no authority.

use super::{
    permitted, rest_error_text, valid_segment, DispatchResult, Dispatcher, McpContext,
    INVALID_PARAMS,
};
use serde_json::{json, Value};

/// JSON-RPC error for a REST failure while reading a resource.
const INTERNAL_ERROR: i64 = -32603;
/// MCP's "resource not found" code.
const RESOURCE_NOT_FOUND: i64 = -32002;
/// Entries returned by `zorvia://audit/recent`.
const RECENT_AUDIT_ENTRIES: usize = 50;

struct Static {
    uri: &'static str,
    name: &'static str,
    description: &'static str,
    path: &'static str,
}

const STATIC: &[Static] = &[
    Static {
        uri: "zorvia://vms",
        name: "vms",
        description: "All virtual machines with status, resources and node.",
        path: "/vms",
    },
    Static {
        uri: "zorvia://cluster/health",
        name: "cluster-health",
        description: "Health of the Zorvia API and its cluster connection.",
        path: "/health",
    },
    Static {
        uri: "zorvia://audit/recent",
        name: "audit-recent",
        description: "The most recent audit-trail entries (needs cluster.admin).",
        path: "/audit/logs",
    },
];

/// `resources/list`: only what the caller's role can read.
pub(super) fn list(ctx: &McpContext<'_>) -> Value {
    let items: Vec<Value> = STATIC
        .iter()
        .filter(|r| ctx.can("GET", r.path))
        .map(|r| {
            json!({
                "uri": r.uri, "name": r.name, "description": r.description,
                "mimeType": "application/json"
            })
        })
        .collect();
    json!({ "resources": items })
}

pub(super) fn templates() -> Value {
    json!({ "resourceTemplates": [{
        "uriTemplate": "zorvia://vms/{name}",
        "name": "vm",
        "description": "One virtual machine: spec, status, IP addresses and conditions.",
        "mimeType": "application/json"
    }]})
}

/// REST path behind a resource URI, if it is one we serve.
fn resolve(uri: &str) -> Option<String> {
    if let Some(r) = STATIC.iter().find(|r| r.uri == uri) {
        return Some(r.path.to_string());
    }
    let name = uri.strip_prefix("zorvia://vms/")?;
    valid_segment(name).then(|| format!("/vms/{name}"))
}

pub(super) async fn read(
    params: &Value,
    disp: &dyn Dispatcher,
    ctx: &McpContext<'_>,
) -> Result<Value, (i64, String)> {
    let uri = params.get("uri").and_then(Value::as_str).ok_or((
        INVALID_PARAMS,
        "resources/read requires a string 'uri'".to_string(),
    ))?;
    let path = resolve(uri).ok_or((RESOURCE_NOT_FOUND, format!("Unknown resource: {uri}")))?;
    if !permitted("GET", &path, ctx.permissions.as_deref()) {
        return Err((
            RESOURCE_NOT_FOUND,
            format!("Resource {uri} is not available to this credential"),
        ));
    }
    let res: DispatchResult = disp
        .dispatch("GET", path, None, ctx.via("resources/read"))
        .await;
    if !(200..300).contains(&res.status) {
        let code = if res.status == 404 {
            RESOURCE_NOT_FOUND
        } else {
            INTERNAL_ERROR
        };
        return Err((code, rest_error_text(&res)));
    }
    let mut body = res.body;
    if uri == "zorvia://audit/recent" {
        if let Some(a) = body.as_array_mut() {
            a.truncate(RECENT_AUDIT_ENTRIES);
        }
    }
    let text = serde_json::to_string_pretty(&body).unwrap_or_else(|_| body.to_string());
    Ok(json!({ "contents": [{ "uri": uri, "mimeType": "application/json", "text": text }] }))
}

struct PromptArg {
    name: &'static str,
    description: &'static str,
    required: bool,
}

struct Prompt {
    name: &'static str,
    description: &'static str,
    args: &'static [PromptArg],
    /// Text with `{arg}` placeholders.
    template: &'static str,
}

const PROMPTS: &[Prompt] = &[
    Prompt {
        name: "provision-vm",
        description: "Plan and create a new virtual machine.",
        args: &[
            PromptArg { name: "name", description: "Name for the new VM.", required: true },
            PromptArg { name: "purpose", description: "What the VM is for (drives sizing and image choice).", required: false },
            PromptArg { name: "image", description: "Boot image, if already decided.", required: false },
        ],
        template: "Provision a new virtual machine named '{name}'. Purpose: {purpose}. Image: {image}.\n\n\
1. Call cluster_health and list_vms to confirm the cluster is healthy and the name is free.\n\
2. Call list_templates; prefer a matching template or image over guessing.\n\
3. Propose CPU, memory and disk sizes with a one-line reason each, and wait for the user to agree.\n\
4. Only then call create_vm (start=false unless the user asked to start it).\n\
5. Verify with get_vm and report the result. If a call fails with 403, report which permission is missing instead of retrying.",
    },
    Prompt {
        name: "diagnose-vm",
        description: "Investigate why a VM is unhealthy or slow.",
        args: &[
            PromptArg { name: "name", description: "VM to investigate.", required: true },
            PromptArg { name: "symptom", description: "What the user observes.", required: false },
        ],
        template: "Diagnose virtual machine '{name}'. Reported symptom: {symptom}.\n\n\
Gather evidence with read-only tools first: get_vm (state and conditions), get_vm_metrics, list_events, list_disks, \
list_vm_interfaces and list_snapshots. If the credential may read the audit trail, use query_audit with \
resource_name='{name}' to see recent changes.\n\
Summarize likely causes ranked by evidence, and say what you could not check. Do not change anything; if a fix \
needs a power action or a snapshot revert, describe it and use plan_change so the user can approve it.",
    },
    Prompt {
        name: "right-size",
        description: "Recommend CPU and memory for a VM from its observed usage.",
        args: &[PromptArg { name: "name", description: "VM to right-size.", required: true }],
        template: "Right-size virtual machine '{name}'.\n\n\
Call get_vm for the current CPU and memory and get_vm_metrics for observed usage. A single sample is weak \
evidence: say so, and ask the user for the usage pattern if it matters.\n\
Recommend new CPU and memory with the reasoning and the risk of being wrong. If the user wants to apply it, \
build the desired manifest and call plan_change with it to show whether the change needs a restart; this \
server's tools do not resize a VM in place, so point the user to the console or REST API for the actual change.",
    },
];

pub(super) fn prompts_list() -> Value {
    let items: Vec<Value> = PROMPTS
        .iter()
        .map(|p| {
            let args: Vec<Value> = p
                .args
                .iter()
                .map(|a| json!({ "name": a.name, "description": a.description, "required": a.required }))
                .collect();
            json!({ "name": p.name, "description": p.description, "arguments": args })
        })
        .collect();
    json!({ "prompts": items })
}

pub(super) fn prompt_get(params: &Value) -> Result<Value, (i64, String)> {
    let name = params.get("name").and_then(Value::as_str).ok_or((
        INVALID_PARAMS,
        "prompts/get requires a string 'name'".to_string(),
    ))?;
    let prompt = PROMPTS
        .iter()
        .find(|p| p.name == name)
        .ok_or((INVALID_PARAMS, format!("Unknown prompt: {name}")))?;
    let given = params.get("arguments").and_then(Value::as_object);
    let mut text = prompt.template.to_string();
    for a in prompt.args {
        let v = given
            .and_then(|m| m.get(a.name))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let value = match v {
            Some(v) => {
                let ok = if a.name == "name" {
                    valid_segment(v)
                } else {
                    v.chars().count() <= 200 && !v.chars().any(char::is_control)
                };
                if !ok {
                    return Err((
                        INVALID_PARAMS,
                        format!("argument '{}' is not acceptable", a.name),
                    ));
                }
                v.to_string()
            }
            None if a.required => {
                return Err((
                    INVALID_PARAMS,
                    format!("missing required argument '{}'", a.name),
                ))
            }
            None => "not specified".to_string(),
        };
        text = text.replace(&format!("{{{}}}", a.name), &value);
    }
    Ok(json!({
        "description": prompt.description,
        "messages": [{ "role": "user", "content": { "type": "text", "text": text } }]
    }))
}
