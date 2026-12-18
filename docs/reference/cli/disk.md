---
title: zorvia disk
sidebar_position: 8
---

# `zorvia disk`

Disk management

## `zorvia disk`

```text
Disk management

Usage: zorvia disk [OPTIONS] <COMMAND>

Commands:
  disk-expand  Expand VM disk size
  disk-health  Check disk health for a VM
  disk-script  Generate filesystem expansion script
  disk-usage   Get disk usage statistics for VMs
  help         Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia disk disk-expand`

```text
Expand VM disk size

Usage: zorvia disk disk-expand [OPTIONS] <VM> <DISK> <SIZE>

Arguments:
  <VM>    VM name
  <DISK>  Disk name
  <SIZE>  New size (e.g., 100Gi)

Options:
      --pvc <PVC>  PVC name (if different from disk name)
      --plan       Show expansion plan without executing
  -v, --verbose    Enable verbose logging
  -h, --help       Print help
```

### `zorvia disk disk-health`

```text
Check disk health for a VM

Usage: zorvia disk disk-health [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -d, --detailed  Show detailed disk information
  -v, --verbose   Enable verbose logging
  -h, --help      Print help
```

### `zorvia disk disk-script`

```text
Generate filesystem expansion script

Usage: zorvia disk disk-script [OPTIONS]

Options:
  -f, --filesystem <FILESYSTEM>  Filesystem type (ext4, xfs, lvm, lvm-xfs, btrfs) [default: lvm]
  -d, --device <DEVICE>          Device path (e.g., /dev/vda) [default: /dev/vda]
  -o, --output <OUTPUT>          Output file (defaults to stdout)
      --dry-run                  Generate dry-run script
  -v, --verbose                  Enable verbose logging
  -h, --help                     Print help
```

### `zorvia disk disk-usage`

```text
Get disk usage statistics for VMs

Usage: zorvia disk disk-usage [OPTIONS] [VM]

Arguments:
  [VM]  VM name (optional, shows all VMs if not provided)

Options:
      --sort-by <SORT_BY>  Sort by (name, usage, size, available) [default: usage]
  -o, --output <OUTPUT>    Output format (table, json, yaml) [default: table]
  -v, --verbose            Enable verbose logging
  -h, --help               Print help
```
