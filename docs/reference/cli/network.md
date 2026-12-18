---
title: zorvia network
sidebar_position: 9
---

# `zorvia network`

Networking

## `zorvia network`

```text
Networking

Usage: zorvia network [OPTIONS] <COMMAND>

Commands:
  network-list       List network interfaces for a VM
  network-get        Show network interface details
  network-bandwidth  Monitor network bandwidth for a VM
  network-traffic    Show network traffic analysis
  network-policies   List network policies
  network-policy     Show network policy details
  help               Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia network network-list`

```text
List network interfaces for a VM

Usage: zorvia network network-list [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia network network-get`

```text
Show network interface details

Usage: zorvia network network-get [OPTIONS] <VM> <INTERFACE>

Arguments:
  <VM>         VM name
  <INTERFACE>  Interface name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia network network-bandwidth`

```text
Monitor network bandwidth for a VM

Usage: zorvia network network-bandwidth [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -i, --interface <INTERFACE>  Interface name (optional, shows all if not provided)
  -w, --watch                  Watch mode - continuously update
      --interval <INTERVAL>    Update interval in seconds (for watch mode) [default: 5]
  -v, --verbose                Enable verbose logging
  -h, --help                   Print help
```

### `zorvia network network-traffic`

```text
Show network traffic analysis

Usage: zorvia network network-traffic [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -i, --interface <INTERFACE>  Interface name
  -p, --period <PERIOD>        Time period (5m, 15m, 1h, 6h) [default: 15m]
      --top <TOP>              Show top N talkers [default: 10]
  -o, --output <OUTPUT>        Output format (table, json, yaml) [default: table]
  -v, --verbose                Enable verbose logging
  -h, --help                   Print help
```

### `zorvia network network-policies`

```text
List network policies

Usage: zorvia network network-policies [OPTIONS]

Options:
  -A, --all-namespaces   Show all namespaces
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia network network-policy`

```text
Show network policy details

Usage: zorvia network network-policy [OPTIONS] <NAME>

Arguments:
  <NAME>  Policy name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```
