---
title: zorvia ha
sidebar_position: 11
---

# `zorvia ha`

High availability and node evacuation

## `zorvia ha`

```text
High availability and node evacuation

Usage: zorvia ha [OPTIONS] <COMMAND>

Commands:
  ha-config          Configure VM high availability
  ha-status          Show VM HA status
  evacuate-node      Evacuate/drain a node
  evacuation-status  Show node evacuation status
  help               Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia ha ha-config`

```text
Configure VM high availability

Usage: zorvia ha ha-config [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
      --enable                                 Enable HA
      --disable                                Disable HA
      --priority <PRIORITY>                    HA priority (critical, high, normal, low)
      --eviction-strategy <EVICTION_STRATEGY>  Eviction strategy (live-migrate, shutdown, none)
  -v, --verbose                                Enable verbose logging
  -h, --help                                   Print help
```

### `zorvia ha ha-status`

```text
Show VM HA status

Usage: zorvia ha ha-status [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia ha evacuate-node`

```text
Evacuate/drain a node

Usage: zorvia ha evacuate-node [OPTIONS] <NODE>

Arguments:
  <NODE>  Node name

Options:
  -r, --reason <REASON>              Reason for evacuation
      --max-parallel <MAX_PARALLEL>  Max parallel migrations [default: 2]
      --timeout <TIMEOUT>            Timeout in seconds [default: 3600]
      --force                        Force evacuation
  -v, --verbose                      Enable verbose logging
      --plan                         Show evacuation plan without executing
  -h, --help                         Print help
```

### `zorvia ha evacuation-status`

```text
Show node evacuation status

Usage: zorvia ha evacuation-status [OPTIONS] <NODE>

Arguments:
  <NODE>  Node name

Options:
  -w, --watch    Watch mode - continuously update status
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```
