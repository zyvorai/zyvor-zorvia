---
title: zorvia monitor
sidebar_position: 7
---

# `zorvia monitor`

Live resource monitoring

## `zorvia monitor`

```text
Live resource monitoring

Usage: zorvia monitor [OPTIONS] <COMMAND>

Commands:
  monitor-live     Show live performance monitoring for a VM
  monitor-stats    Get performance statistics for a VM
  monitor-compare  Compare performance of multiple VMs
  monitor-top      Show top VMs by resource usage
  help             Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia monitor monitor-live`

```text
Show live performance monitoring for a VM

Usage: zorvia monitor monitor-live [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -i, --interval <INTERVAL>  Update interval in seconds [default: 5]
  -v, --verbose              Enable verbose logging
  -h, --help                 Print help
```

### `zorvia monitor monitor-stats`

```text
Get performance statistics for a VM

Usage: zorvia monitor monitor-stats [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -p, --period <PERIOD>  Time period (5m, 15m, 1h, 6h, 24h, 7d) [default: 1h]
  -o, --output <OUTPUT>  Output format (table, json, yaml, summary) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia monitor monitor-compare`

```text
Compare performance of multiple VMs

Usage: zorvia monitor monitor-compare [OPTIONS] [VMS]...

Arguments:
  [VMS]...  VM names to compare

Options:
  -o, --output <OUTPUT>  Output format (table, json, yaml) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia monitor monitor-top`

```text
Show top VMs by resource usage

Usage: zorvia monitor monitor-top [OPTIONS]

Options:
  -A, --all-namespaces     Show all namespaces
      --sort-by <SORT_BY>  Sort by (cpu, memory, disk, score) [default: score]
  -l, --limit <LIMIT>      Number of VMs to show [default: 10]
  -v, --verbose            Enable verbose logging
  -h, --help               Print help
```
