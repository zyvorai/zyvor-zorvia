---
title: zorvia blueprint
sidebar_position: 4
---

# `zorvia blueprint`

Multi-VM blueprints and deployment

## `zorvia blueprint`

```text
Multi-VM blueprints and deployment

Usage: zorvia blueprint [OPTIONS] <COMMAND>

Commands:
  blueprints          List multi-VM blueprints (LAMP, Kubernetes, 3-tier, etc.)
  show                Show specific blueprint details
  deploy              Deploy a multi-VM blueprint
  blueprint-create    Create a custom blueprint
  blueprint-edit      Edit a custom blueprint
  blueprint-delete    Delete a custom blueprint
  blueprint-validate  Validate a blueprint file
  help                Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia blueprint blueprints`

```text
List multi-VM blueprints (LAMP, Kubernetes, 3-tier, etc.)

Usage: zorvia blueprint blueprints [OPTIONS]

Options:
  -t, --tag <TAG>  Filter by tag
  -d, --details    Show detailed information
  -v, --verbose    Enable verbose logging
  -h, --help       Print help
```

### `zorvia blueprint show`

```text
Show specific blueprint details

Usage: zorvia blueprint show [OPTIONS] <NAME>

Arguments:
  <NAME>  Blueprint name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia blueprint deploy`

```text
Deploy a multi-VM blueprint

Usage: zorvia blueprint deploy [OPTIONS] <BLUEPRINT>

Arguments:
  <BLUEPRINT>  Blueprint name

Options:
  -p, --prefix <PREFIX>  Name prefix for VMs (default: blueprint name)
      --start            Start VMs after creation
      --dry-run          Dry run - show what would be created
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia blueprint blueprint-create`

```text
Create a custom blueprint

Usage: zorvia blueprint blueprint-create [OPTIONS] --from-file <FROM_FILE> <NAME>

Arguments:
  <NAME>  Blueprint name (lowercase alphanumeric with hyphens)

Options:
      --from-file <FROM_FILE>      Load blueprint from YAML file
      --description <DESCRIPTION>  Blueprint description
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia blueprint blueprint-edit`

```text
Edit a custom blueprint

Usage: zorvia blueprint blueprint-edit [OPTIONS] <NAME>

Arguments:
  <NAME>  Blueprint name

Options:
      --description <DESCRIPTION>  Blueprint description
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia blueprint blueprint-delete`

```text
Delete a custom blueprint

Usage: zorvia blueprint blueprint-delete [OPTIONS] <NAME>

Arguments:
  <NAME>  Blueprint name

Options:
  -y, --yes      Skip confirmation prompt
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia blueprint blueprint-validate`

```text
Validate a blueprint file

Usage: zorvia blueprint blueprint-validate [OPTIONS] <FILE>

Arguments:
  <FILE>  Path to blueprint YAML file

Options:
  -d, --detailed  Show detailed validation report
  -v, --verbose   Enable verbose logging
  -h, --help      Print help
```
