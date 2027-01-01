# AI features

> **Status: Preview.** Off by default. `POST /api/vms/{name}/ai/diagnose` (`vm.power`).

Gathers VM and VMI status, guest-agent insight, recent Kubernetes events and launcher pod logs, redacts them, and asks a model for a diagnosis with evidence and next steps. The VM page has an **AI** tab with a "Diagnose this VM" button.

## Explaining alerts, tasks and sizing advice

| Route | Permission | What is sent |
|---|---|---|
| `POST /api/alerts/{id}/ai/explain` | `vm.power` | the alert, its rule, the VM's status and events (no logs) |
| `POST /api/operations/{id}/ai/explain` | `cluster.admin` | the task record, plus the VM's status and events when the task is about a VM |
| `POST /api/optimization/ai/explain` | `vm.read` | the recommendations the server calculated |

The console has buttons for alerts and sizing advice. Tasks have no console page, so ask the [assistant](ASSISTANT.md) or call the route.

## Sizing and idle advice

`GET /api/optimization/recommendations` needs no model. The server samples each VM in its own namespace every 5 minutes and keeps up to 7 days in memory. A VM gets advice only after `ZORVIA_ADVICE_MIN_HOURS` (default 24) of samples, and a dimension that was not measured is left unchanged:

- idle: CPU 95th percentile under 5%.
- oversized: CPU 95th percentile under 30%, or memory under 40%. The suggested size puts that percentile near 70%.

History is lost on restart and is per replica.

## Safety

- **Read-only.** On these routes the model has no tools; it returns text. Any fix goes through the normal routes with your own token.
- **Redacted.** Evidence passes through `commercial::redact` (same rules as [diagnostic bundles](DIAGNOSTIC_PRIVACY.md)) and is capped at 24 KiB. Redaction matches known shapes (keys named like secrets, tokens, PEM blocks, cloud-config documents); a password written into a log as ordinary prose is not recognised.
- **Transparent.** The response includes `evidence_sent`, the exact redacted payload; the UI shows it under "Evidence sent to the provider".
- **Same access as logs.** Launcher logs are part of the evidence, so the route needs `vm.power`, like `/vms/{name}/logs`.

## Configuration

| Variable | Meaning |
|---|---|
| `ZORVIA_AI_ENABLED` | `1` to enable. Unset returns `503 AI_NOT_CONFIGURED`. |
| `ZORVIA_AI_PROVIDER` | `anthropic` (default) or `openai` (any OpenAI-compatible endpoint, e.g. a self-hosted model) |
| `ZORVIA_AI_API_KEY` | Provider key. Required for `anthropic`; optional for local `openai` endpoints. |
| `ZORVIA_AI_BASE_URL` | Required for `openai`. Optional override for `anthropic`. |
| `ZORVIA_AI_MODEL` | Required for `openai`. Defaults to `claude-sonnet-5-5` for `anthropic`. |

Helm: `ai.enabled`, `ai.provider`, `ai.baseUrl`, `ai.model`, `ai.apiKeySecret`. For Ollama use provider `openai`, base URL `http://<host>:11434/v1` and a model that supports tool calls if the assistant is to use it.

With a hosted provider, redacted evidence leaves the cluster. Use the `openai` provider with a self-hosted model to keep it on-prem.
