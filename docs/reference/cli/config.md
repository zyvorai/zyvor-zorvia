---
title: zorvia config
sidebar_position: 31
---

# `zorvia config`

Zorvia's own CLI configuration file

## `zorvia config`

```text
Zorvia's own CLI configuration file

Usage: zorvia config [OPTIONS] <COMMAND>

Commands:
  config-show  Show current configuration
  config-init  Initialize default configuration file
  help         Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia config config-show`

```text
Show current configuration

Usage: zorvia config config-show [OPTIONS]

Options:
      --path     Show config file path only
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia config config-init`

```text
Initialize default configuration file

Usage: zorvia config config-init [OPTIONS]

Options:
      --force    Overwrite existing config file
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```
