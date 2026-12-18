---
title: zorvia api
sidebar_position: 24
---

# `zorvia api`

API server, keys, webhooks, and TUI

## `zorvia api`

```text
API server, keys, webhooks, and TUI

Usage: zorvia api [OPTIONS] <COMMAND>

Commands:
  api-serve       Start the REST API server
  api-status      Show API server status
  api-routes      List API routes
  api-spec        Generate OpenAPI specification
  api-key-list    Manage API keys
  api-key-create  Create an API key
  api-key-delete  Delete an API key
  webhook-list    List webhook registrations
  webhook-create  Register a webhook
  webhook-delete  Delete a webhook
  tui             Launch interactive TUI
  help            Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia api api-serve`

```text
Start the REST API server

Usage: zorvia api api-serve [OPTIONS]

Options:
  -p, --port <PORT>              Port to listen on
      --host <HOST>              Host to bind to
      --tls                      Enable TLS
      --tls-cert <TLS_CERT>      TLS certificate path
  -v, --verbose                  Enable verbose logging
      --tls-key <TLS_KEY>        TLS key path
      --auth <AUTH>              Authentication method (none, api-key, bearer, basic, oauth2, mtls)
      --rate-limit <RATE_LIMIT>  Rate limit (requests per minute, 0 to disable)
  -h, --help                     Print help
```

### `zorvia api api-status`

```text
Show API server status

Usage: zorvia api api-status [OPTIONS]

Options:
  -o, --output <OUTPUT>  Output format (text, yaml, json) [default: text]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia api api-routes`

```text
List API routes

Usage: zorvia api api-routes [OPTIONS]

Options:
  -m, --method <METHOD>  Filter by method (GET, POST, PUT, DELETE)
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia api api-spec`

```text
Generate OpenAPI specification

Usage: zorvia api api-spec [OPTIONS]

Options:
  -f, --format <FORMAT>  Output format (yaml, json) [default: yaml]
  -o, --output <OUTPUT>  Output file (defaults to stdout)
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia api api-key-list`

```text
Manage API keys

Usage: zorvia api api-key-list [OPTIONS]

Options:
      --active-only      Show only active keys
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia api api-key-create`

```text
Create an API key

Usage: zorvia api api-key-create [OPTIONS] <NAME>

Arguments:
  <NAME>  Key name

Options:
  -p, --permissions <PERMISSIONS>  Permissions (comma-separated: read, write, admin) [default: read]
      --rate-limit <RATE_LIMIT>    Rate limit for this key (requests per minute)
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia api api-key-delete`

```text
Delete an API key

Usage: zorvia api api-key-delete [OPTIONS] <KEY>

Arguments:
  <KEY>  Key ID or name

Options:
  -y, --yes      Skip confirmation
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia api webhook-list`

```text
List webhook registrations

Usage: zorvia api webhook-list [OPTIONS]

Options:
      --active-only      Show only active webhooks
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia api webhook-create`

```text
Register a webhook

Usage: zorvia api webhook-create [OPTIONS] --url <URL> --events <EVENTS> <NAME>

Arguments:
  <NAME>  Webhook name

Options:
  -u, --url <URL>        Webhook URL
  -e, --events <EVENTS>  Events to subscribe to (comma-separated)
  -s, --secret <SECRET>  Webhook secret for signing
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia api webhook-delete`

```text
Delete a webhook

Usage: zorvia api webhook-delete [OPTIONS] <WEBHOOK>

Arguments:
  <WEBHOOK>  Webhook ID or name

Options:
  -y, --yes      Skip confirmation
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia api tui`

```text
Launch interactive TUI

Usage: zorvia api tui [OPTIONS]

Options:
      --no-splash      Disable splash screen
      --theme <THEME>  Theme (light, dark)
  -i, --interactive    Enable enhanced interactive mode with dialogs and menus
  -v, --verbose        Enable verbose logging
  -h, --help           Print help
```
