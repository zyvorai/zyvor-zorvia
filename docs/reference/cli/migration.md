---
title: zorvia migration
sidebar_position: 10
---

# `zorvia migration`

VM live migration

## `zorvia migration`

```text
VM live migration

Usage: zorvia migration [OPTIONS] <COMMAND>

Commands:
  migrate           Migrate a VM to another node
  migration-status  Show migration status
  migration-list    List migrations
  help              Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia migration migrate`

```text
Migrate a VM to another node

Usage: zorvia migration migrate [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -t, --target-node <TARGET_NODE>        Target node (auto-select if not specified)
      --migration-type <MIGRATION_TYPE>  Migration type (live, offline, post-copy) [default: live]
      --plan                             Show migration plan without executing
  -v, --verbose                          Enable verbose logging
  -h, --help                             Print help
```

### `zorvia migration migration-status`

```text
Show migration status

Usage: zorvia migration migration-status [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -w, --watch                Watch mode - continuously update status
      --interval <INTERVAL>  Update interval in seconds (for watch mode) [default: 5]
  -v, --verbose              Enable verbose logging
  -h, --help                 Print help
```

### `zorvia migration migration-list`

```text
List migrations

Usage: zorvia migration migration-list [OPTIONS]

Options:
  -A, --all-namespaces   Show all namespaces
      --state <STATE>    Filter by state (running, succeeded, failed)
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```
