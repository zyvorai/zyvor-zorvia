---
title: zorvia template
sidebar_position: 2
---

# `zorvia template`

OS templates and config generation

## `zorvia template`

```text
OS templates and config generation

Usage: zorvia template [OPTIONS] <COMMAND>

Commands:
  generate   Generate a VM manifest without creating it
  templates  List available templates
  images     List the disk image catalog (blank disks + quay.io containerdisks)
  show       Show template details
  validate   Validate a VM configuration file
  help       Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia template generate`

```text
Generate a VM manifest without creating it

Usage: zorvia template generate [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
  -t, --template <TEMPLATE>    Use a template
  -f, --from-file <FROM_FILE>  Load configuration from file
      --cpus <CPUS>            Number of CPU cores
      --memory <MEMORY>        Memory size
  -v, --verbose                Enable verbose logging
      --disk-size <DISK_SIZE>  Disk size
  -o, --output <OUTPUT>        Output file (defaults to stdout)
      --format <FORMAT>        Output format (yaml, json) [default: yaml]
      --kubevirt               Generate KubeVirt VirtualMachine CRD instead of VMConfig
  -h, --help                   Print help
```

### `zorvia template templates`

```text
List available templates

Usage: zorvia template templates [OPTIONS]

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia template images`

```text
List the disk image catalog (blank disks + quay.io containerdisks)

Usage: zorvia template images [OPTIONS]

Options:
  -o, --output <OUTPUT>  Output format (table, json, yaml) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia template show`

```text
Show template details

Usage: zorvia template show [OPTIONS] <NAME>

Arguments:
  <NAME>  Template name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia template validate`

```text
Validate a VM configuration file

Usage: zorvia template validate [OPTIONS] <FILE>

Arguments:
  <FILE>  Path to configuration file

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```
