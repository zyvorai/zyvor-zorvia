---
title: zorvia snapshot
sidebar_position: 6
---

# `zorvia snapshot`

VM disk snapshots

## `zorvia snapshot`

```text
VM disk snapshots

Usage: zorvia snapshot [OPTIONS] <COMMAND>

Commands:
  snapshot-create   Create a VM snapshot
  snapshot-list     List snapshots
  snapshot-get      Show snapshot details
  snapshot-delete   Delete a snapshot
  snapshot-restore  Restore VM from snapshot
  help              Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia snapshot snapshot-create`

```text
Create a VM snapshot

Usage: zorvia snapshot snapshot-create [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -n, --name <NAME>                Snapshot name (optional, auto-generated if not provided)
  -d, --description <DESCRIPTION>  Description of the snapshot
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia snapshot snapshot-list`

```text
List snapshots

Usage: zorvia snapshot snapshot-list [OPTIONS] [VM]

Arguments:
  [VM]  VM name (optional, shows all snapshots if not provided)

Options:
  -A, --all-namespaces   Show all namespaces
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia snapshot snapshot-get`

```text
Show snapshot details

Usage: zorvia snapshot snapshot-get [OPTIONS] <NAME>

Arguments:
  <NAME>  Snapshot name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia snapshot snapshot-delete`

```text
Delete a snapshot

Usage: zorvia snapshot snapshot-delete [OPTIONS] <NAME>

Arguments:
  <NAME>  Snapshot name

Options:
  -y, --yes      Skip confirmation
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia snapshot snapshot-restore`

```text
Restore VM from snapshot

Usage: zorvia snapshot snapshot-restore [OPTIONS] <SNAPSHOT>

Arguments:
  <SNAPSHOT>  Snapshot name

Options:
  -t, --target <TARGET>  Target VM name (if different from original)
      --in-place         Restore in-place (overwrite existing VM)
      --start            Start VM after restore
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```
