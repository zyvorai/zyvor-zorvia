---
title: zorvia maintenance
sidebar_position: 19
---

# `zorvia maintenance`

Maintenance mode

## `zorvia maintenance`

```text
Maintenance mode

Usage: zorvia maintenance [OPTIONS] <COMMAND>

Commands:
  maintenance-plan    Dry-run a host maintenance/evacuation plan
  maintenance-enter   Cordon a host and submit migrations/controlled stops
  maintenance-status  Show host maintenance state and remaining VMIs
  maintenance-exit    Uncordon a host and leave maintenance mode
  help                Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia maintenance maintenance-plan`

```text
Dry-run a host maintenance/evacuation plan

Usage: zorvia maintenance maintenance-plan [OPTIONS] <NODE>

Arguments:
  <NODE>  

Options:
      --max-parallel <MAX_PARALLEL>  [default: 2]
  -o, --output <OUTPUT>              [default: table]
  -v, --verbose                      Enable verbose logging
  -h, --help                         Print help
```

### `zorvia maintenance maintenance-enter`

```text
Cordon a host and submit migrations/controlled stops

Usage: zorvia maintenance maintenance-enter [OPTIONS] <NODE>

Arguments:
  <NODE>  

Options:
      --max-parallel <MAX_PARALLEL>  [default: 2]
      --dry-run                      
      --force                        
  -v, --verbose                      Enable verbose logging
  -h, --help                         Print help
```

### `zorvia maintenance maintenance-status`

```text
Show host maintenance state and remaining VMIs

Usage: zorvia maintenance maintenance-status [OPTIONS] <NODE>

Arguments:
  <NODE>  

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia maintenance maintenance-exit`

```text
Uncordon a host and leave maintenance mode

Usage: zorvia maintenance maintenance-exit [OPTIONS] <NODE>

Arguments:
  <NODE>  

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```
