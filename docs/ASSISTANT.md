# Console assistant

An optional chat panel in the web console (sparkle button in the top bar). You ask about your VMs in plain language; the server asks a model, runs the lookups it needs, and answers. It is **off by default**.

It is built on the same tool table as the [MCP server](MCP.md) (`list_vms`, `get_vm`, `list_events`, `query_audit`, power, snapshot and delete tools, and so on). Nothing about permissions is new.

## Turn it on

| Variable | Default | Meaning |
| --- | --- | --- |
| `ZORVIA_ASSISTANT_ENABLED` | off | `1`, `true` or `yes` turns the feature on. |
| `ZORVIA_ASSISTANT_API_KEY` | none | Anthropic key for the assistant alone. Without it the assistant uses the [`ZORVIA_AI_*` provider](AI.md#configuration); with neither, the endpoints stay off. |
| `ZORVIA_ASSISTANT_MODEL` | `claude-sonnet-5-5` | Model name sent to the provider. |
| `ZORVIA_ASSISTANT_BASE_URL` | `https://api.anthropic.com` | Anthropic Messages API base URL. Use it for a compatible gateway or a test stub. Must start with `http://` or `https://`. |
| `ZORVIA_ASSISTANT_MAX_TURNS` | `8` | Most model round trips per question (1 to 20). |

The provider is either the Anthropic Messages API or, through `ZORVIA_AI_PROVIDER=openai`, any OpenAI-compatible chat completions endpoint with tool calls (such as Ollama). Chat text and tool results are redacted before they are sent. Prompts and tool results (VM names, events, metrics, audit rows the caller may read) are sent to that provider, so enable it only if that is acceptable for your data.

Helm: set `assistant.enabled=true` and point `assistant.apiKeySecret` at an existing Secret (`{name: ..., key: api-key}`). The key is read from the Secret by the pod; it is not a chart value. Without Helm, set the environment variables on the server process.

When it is off, `GET /api/v1/assistant/status`, `POST .../chat` and `POST .../approve` answer `404` and the console hides the button.

## What it can do

Read: VMs, hosts, events, metrics, disks, interfaces, snapshots, templates, sizing advice, and (for `cluster.admin`) tasks and the audit trail. Change, only after you confirm the plan: create, start, stop, restart, resize, delete, and snapshot actions. Namespace-restricted users cannot use the assistant.

## Endpoints

All three sit behind the normal API authentication and the API-wide rate limiter.

- `GET /api/v1/assistant/status` returns `{enabled, model}`.
- `POST /api/v1/assistant/chat` takes `{messages:[{role, content}]}` (roles `user` and `assistant`, ending with a user message) and returns one of:
  - `{status:"done", reply, steps, turns}`
  - `{status:"max_turns", reply, steps, turns}` when the turn cap was hit
  - `{status:"needs_approval", reply, steps, turns, pending:{tool, arguments, plan, approval_token, expires_at_unix}}`

  `steps` is the trace: `{tool, arguments, ok, result}` per tool call, with the result truncated.
- `POST /api/v1/assistant/approve` takes `{tool, arguments, approval_token}` and runs exactly that call.

## Security model

- **Caller's own credential.** Tool calls are replayed through the REST router with the credential of the person chatting (the same replay MCP uses). Authentication, RBAC, namespace tenancy, audit and webhooks apply as for any request. There is no service identity and no extra permission. Calls are marked in the audit trail as `mcp; tool=<name>; client=zorvia-assistant`.
- **Role-filtered tools.** The model is offered only the tools the caller's permissions allow (and not tools disabled with `ZORVIA_MCP_DISABLE_TOOLS`). Hiding is a convenience; REST still decides every call.
- **The key stays on the server.** It is read from the environment, sent only as a header to the provider, redacted in debug output, and never returned, traced or logged. Provider errors are reduced to a status code (`The model service returned HTTP 401.`); the provider's response body is never passed on.
- **The model cannot approve anything.** `approval_token` and `confirm` are removed from the tool schemas and from any arguments the model sends, and `plan_change` is not offered to the model.
- **Read-only tools run automatically** and their results go back to the model, truncated.
- **Everything that changes state needs a click.** When the model asks for any non-read-only tool (power, create, snapshot, delete, revert), the loop stops. The server runs `plan_change` itself and returns the plan with a signed token. The console shows a card with the tool, the exact arguments and the plan, with Confirm and Cancel. Only Confirm calls `/approve`.
- **Token rules** (shared with MCP, see [MCP.md](MCP.md)): HMAC-signed, bound to the caller, the tool and the exact arguments, valid five minutes, single use per server process. `/approve` also refuses read-only tools and tools the caller is not offered.
- **Tool results are data.** The system prompt tells the model to treat VM names, tags, events and logs as untrusted text. A prompt injected through a VM name cannot make a change without the user's click, but it can still influence what the model says, so read the plan on the card, not the model's summary of it.

## Limits

- At most 40 messages, 8,000 characters per message and 60,000 in total; request body at most 256 KiB.
- 12 chats per caller per minute, on top of the API-wide limiter.
- 60 s per model call, 110 s per chat, at most `ZORVIA_ASSISTANT_MAX_TURNS` model calls.
- Tool output given to the model is cut at 24,000 characters; traces shown to the user at 1,500.
- The history is text only: the browser resends past messages, not past tool results, so the model re-queries instead of remembering raw output.

## Not done

- No streaming; the answer arrives when the loop ends.
- No server-side conversation storage or per-user spend limits (only the rate limits above).
- Single-use tokens are tracked per process, so with several replicas a token is single-use per replica.
- The panel was checked against the mock API and unit tests, not against a live model. No real model call has been made in development; tests use a stubbed upstream.
