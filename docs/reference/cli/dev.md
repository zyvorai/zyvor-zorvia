---
title: zorvia dev
sidebar_position: 21
---

# `zorvia dev`

Developer tooling

## `zorvia dev`

```text
Developer tooling

Usage: zorvia dev [OPTIONS] <COMMAND>

Commands:
  completions         Generate shell completions
  config-save         Save a VM configuration as a reusable template
  config-load         Load a saved configuration template
  config-list         List saved configuration templates
  config-delete       Delete a saved configuration template
  diff                Compare two VM configurations
  terraform-scaffold  Write a Terraform scaffold that drives the Zorvia HTTP API
  help                Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia dev completions`

```text
Generate shell completions

Usage: zorvia dev completions [OPTIONS] <SHELL>

Arguments:
  <SHELL>  Shell type (bash, zsh, fish, powershell, elvish)

Options:
  -o, --output <OUTPUT>  Output file (defaults to stdout)
      --install          Show install instructions
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia dev config-save`

```text
Save a VM configuration as a reusable template

Usage: zorvia dev config-save [OPTIONS] --file <FILE> <NAME>

Arguments:
  <NAME>  Template name

Options:
  -f, --file <FILE>                Path to configuration file
  -d, --description <DESCRIPTION>  Description
  -c, --category <CATEGORY>        Category (dev, test, staging, prod, db, web, cicd, ml) [default: dev]
  -t, --tags <TAGS>                Tags (comma-separated)
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia dev config-load`

```text
Load a saved configuration template

Usage: zorvia dev config-load [OPTIONS] <NAME>

Arguments:
  <NAME>  Template name

Options:
  -o, --output <OUTPUT>  Output file (defaults to stdout)
  -f, --format <FORMAT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia dev config-list`

```text
List saved configuration templates

Usage: zorvia dev config-list [OPTIONS]

Options:
  -c, --category <CATEGORY>  Filter by category
  -t, --tag <TAG>            Filter by tag
      --sort-by <SORT_BY>    Sort by (name, usage, created) [default: name]
  -o, --output <OUTPUT>      Output format (table, yaml, json) [default: table]
  -v, --verbose              Enable verbose logging
  -h, --help                 Print help
```

### `zorvia dev config-delete`

```text
Delete a saved configuration template

Usage: zorvia dev config-delete [OPTIONS] <NAME>

Arguments:
  <NAME>  Template name

Options:
  -y, --yes      Skip confirmation
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia dev diff`

```text
Compare two VM configurations

Usage: zorvia dev diff [OPTIONS] <SOURCE> <TARGET>

Arguments:
  <SOURCE>  First configuration file
  <TARGET>  Second configuration file

Options:
      --show-unchanged   Show unchanged fields
  -o, --output <OUTPUT>  Output format (text, yaml, json) [default: text]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia dev terraform-scaffold`

```text
Write a Terraform scaffold that drives the Zorvia HTTP API

Usage: zorvia dev terraform-scaffold [OPTIONS]

Options:
  -o, --output <OUTPUT>  Output directory [default: ./terraform/zorvia-vm]
      --url <URL>        Zorvia API base URL embedded in the example [default: https://127.0.0.1:30152]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```
