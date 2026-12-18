---
title: zorvia advisor
sidebar_position: 5
---

# `zorvia advisor`

Health checks and recommendations

## `zorvia advisor`

```text
Health checks and recommendations

Usage: zorvia advisor [OPTIONS] <COMMAND>

Commands:
  health     Run health check on a VM configuration or running VM
  recommend  Get resource recommendations for a workload
  help       Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia advisor health`

```text
Run health check on a VM configuration or running VM

Usage: zorvia advisor health [OPTIONS] <TARGET>

Arguments:
  <TARGET>  VM name (for running VM) or config file path

Options:
  -d, --detailed  Show detailed checks
  -v, --verbose   Enable verbose logging
  -h, --help      Print help
```

### `zorvia advisor recommend`

```text
Get resource recommendations for a workload

Usage: zorvia advisor recommend [OPTIONS] <WORKLOAD>

Arguments:
  <WORKLOAD>  Workload type (web, database, cache, ci, etc.)

Options:
  -a, --alternatives  Show alternative profiles
  -v, --verbose       Enable verbose logging
  -h, --help          Print help
```
