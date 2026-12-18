---
title: zorvia vm
sidebar_position: 1
---

# `zorvia vm`

VM lifecycle: create, list, inspect, and control virtual machines

## `zorvia vm`

```text
VM lifecycle: create, list, inspect, and control virtual machines

Usage: zorvia vm [OPTIONS] <COMMAND>

Commands:
  create     Create a new VM
  list       List VMs in the namespace
  get        Get details of a VM
  delete     Delete a VM
  start      Start a VM
  stop       Stop a VM
  restart    Restart a VM
  pause      Pause a running VM (KubeVirt VMI pause)
  resume     Resume a paused VM
  console    Attach to a VM's serial console
  ssh        SSH into a running VM
  vnc        Open VNC console for a VM
  logs       Stream logs from a VM's virt-launcher pod
  status     Show platform status (Cilium-style) or detailed VM status
  clone      Clone an existing VM
  resources  Show resource usage summary
  export     Export VM configuration
  wizard     Interactive VM creation wizard
  batch      Create multiple VMs from a batch configuration file
  help       Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia vm create`

```text
Create a new VM

Usage: zorvia vm create [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -t, --template <TEMPLATE>
          Use a template (ubuntu, centos, fedora, debian, rhel, windows)
  -f, --from-file <FROM_FILE>
          Load configuration from file
      --cpus <CPUS>
          Number of CPU cores
      --memory <MEMORY>
          Memory size (e.g., 4Gi, 8Gi)
  -v, --verbose
          Enable verbose logging
      --disk-size <DISK_SIZE>
          Disk size (e.g., 20Gi, 40Gi)
      --storage-class <STORAGE_CLASS>
          Storage class for disks
      --container-disk <CONTAINER_DISK>
          Container disk image
      --cloud-init <CLOUD_INIT>
          Cloud-init user data file
      --dry-run
          Dry run (don't create, just show manifest)
  -o, --output <OUTPUT>
          Output format (yaml, json) [default: yaml]
  -h, --help
          Print help
```

### `zorvia vm list`

```text
List VMs in the namespace

Usage: zorvia vm list [OPTIONS]

Options:
  -A, --all-namespaces   Show all namespaces
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia vm get`

```text
Get details of a VM

Usage: zorvia vm get [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia vm delete`

```text
Delete a VM

Usage: zorvia vm delete [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -y, --yes      Skip confirmation
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia vm start`

```text
Start a VM

Usage: zorvia vm start [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia vm stop`

```text
Stop a VM

Usage: zorvia vm stop [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia vm restart`

```text
Restart a VM

Usage: zorvia vm restart [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia vm pause`

```text
Pause a running VM (KubeVirt VMI pause)

Usage: zorvia vm pause [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia vm resume`

```text
Resume a paused VM

Usage: zorvia vm resume [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia vm console`

```text
Attach to a VM's serial console

Usage: zorvia vm console [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia vm ssh`

```text
SSH into a running VM

Usage: zorvia vm ssh [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
      --user <USER>  SSH user (default: root) [default: root]
  -v, --verbose      Enable verbose logging
  -h, --help         Print help
```

### `zorvia vm vnc`

```text
Open VNC console for a VM

Usage: zorvia vm vnc [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia vm logs`

```text
Stream logs from a VM's virt-launcher pod

Usage: zorvia vm logs [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -f, --follow       Follow log output
      --tail <TAIL>  Number of lines to show [default: 100]
  -v, --verbose      Enable verbose logging
  -h, --help         Print help
```

### `zorvia vm status`

```text
Show platform status (Cilium-style) or detailed VM status

Usage: zorvia vm status [OPTIONS] [NAME]

Arguments:
  [NAME]  VM name (omit for cluster/platform status)

Options:
  -w, --watch                          Watch mode - continuously update status (VM mode)
      --interval <INTERVAL>            Update interval in seconds (for watch mode) [default: 3]
  -o, --output <OUTPUT>                Output format: summary or json (platform status) [default: summary]
  -v, --verbose                        Enable verbose logging
      --wait                           Wait for platform status to report success
      --wait-duration <WAIT_DURATION>  Maximum time to wait for status [default: 5m]
      --interactive <INTERACTIVE>      Refresh status in place while waiting (platform status) [default: true] [possible values: true, false]
  -h, --help                           Print help
```

### `zorvia vm clone`

```text
Clone an existing VM

Usage: zorvia vm clone [OPTIONS] <SOURCE> <TARGET>

Arguments:
  <SOURCE>  Source VM name
  <TARGET>  New VM name

Options:
      --start    Start the cloned VM immediately
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia vm resources`

```text
Show resource usage summary

Usage: zorvia vm resources [OPTIONS]

Options:
  -A, --all-namespaces     Show all namespaces
      --sort-by <SORT_BY>  Sort by (name, cpu, memory) [default: name]
  -v, --verbose            Enable verbose logging
  -h, --help               Print help
```

### `zorvia vm export`

```text
Export VM configuration

Usage: zorvia vm export [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -o, --output <OUTPUT>  Output file (defaults to stdout)
      --kubevirt         Export as KubeVirt manifest
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia vm wizard`

```text
Interactive VM creation wizard

Usage: zorvia vm wizard [OPTIONS] [NAME]

Arguments:
  [NAME]  VM name (optional, will prompt if not provided)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia vm batch`

```text
Create multiple VMs from a batch configuration file

Usage: zorvia vm batch [OPTIONS] <FILE>

Arguments:
  <FILE>  Path to batch configuration file (YAML/JSON)

Options:
  -n, --namespace <NAMESPACE>  Namespace override for all VMs
      --dry-run                Dry run - show what would be created
      --continue-on-error      Continue on errors instead of stopping
  -v, --verbose                Enable verbose logging
  -h, --help                   Print help
```
