---
title: zorvia profile
sidebar_position: 3
---

# `zorvia profile`

Reusable VM configuration profiles

## `zorvia profile`

```text
Reusable VM configuration profiles

Usage: zorvia profile [OPTIONS] <COMMAND>

Commands:
  profiles        List VM resource profiles (dev, prod, high-perf, etc.)
  show            Show specific profile details
  profile-create  Create a custom profile
  profile-edit    Edit a custom profile
  profile-delete  Delete a custom profile
  help            Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia profile profiles`

```text
List VM resource profiles (dev, prod, high-perf, etc.)

Usage: zorvia profile profiles [OPTIONS]

Options:
  -d, --details  Show detailed information
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia profile show`

```text
Show specific profile details

Usage: zorvia profile show [OPTIONS] <NAME>

Arguments:
  <NAME>  Profile name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia profile profile-create`

```text
Create a custom profile

Usage: zorvia profile profile-create [OPTIONS] --cpus <CPUS> --memory <MEMORY> --disk-size <DISK_SIZE> <NAME>

Arguments:
  <NAME>  Profile name (lowercase alphanumeric with hyphens)

Options:
      --cpus <CPUS>                      CPU cores
      --sockets <SOCKETS>                CPU sockets [default: 1]
      --threads <THREADS>                CPU threads per core [default: 1]
      --memory <MEMORY>                  Memory (e.g., 4Gi, 512Mi, 16G)
  -v, --verbose                          Enable verbose logging
      --disk-size <DISK_SIZE>            Disk size (e.g., 10Gi, 500G)
      --description <DESCRIPTION>        Profile description
      --use-cases <USE_CASES>            Use cases (comma-separated)
      --recommended-os <RECOMMENDED_OS>  Recommended OS templates (comma-separated)
      --from-file <FROM_FILE>            Load profile from YAML file
  -h, --help                             Print help
```

### `zorvia profile profile-edit`

```text
Edit a custom profile

Usage: zorvia profile profile-edit [OPTIONS] <NAME>

Arguments:
  <NAME>  Profile name

Options:
      --cpus <CPUS>                      CPU cores
      --sockets <SOCKETS>                CPU sockets
      --threads <THREADS>                CPU threads per core
      --memory <MEMORY>                  Memory (e.g., 4Gi, 512Mi, 16G)
  -v, --verbose                          Enable verbose logging
      --disk-size <DISK_SIZE>            Disk size (e.g., 10Gi, 500G)
      --description <DESCRIPTION>        Profile description
      --use-cases <USE_CASES>            Use cases (comma-separated)
      --recommended-os <RECOMMENDED_OS>  Recommended OS templates (comma-separated)
  -h, --help                             Print help
```

### `zorvia profile profile-delete`

```text
Delete a custom profile

Usage: zorvia profile profile-delete [OPTIONS] <NAME>

Arguments:
  <NAME>  Profile name

Options:
  -y, --yes      Skip confirmation prompt
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```
