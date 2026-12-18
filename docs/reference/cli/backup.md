---
title: zorvia backup
sidebar_position: 12
---

# `zorvia backup`

Backup, restore, and disaster recovery

## `zorvia backup`

```text
Backup, restore, and disaster recovery

Usage: zorvia backup [OPTIONS] <COMMAND>

Commands:
  backup-create           Create a VM backup
  backup-list             List backups
  backup-get              Show backup details
  backup-delete           Delete a backup
  backup-restore          Restore VM from backup
  backup-verify           Verify backup integrity
  backup-schedules        List backup schedules
  backup-schedule-create  Create backup schedule
  recovery-plan           Show disaster recovery plan
  recovery-execute        Execute disaster recovery
  help                    Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia backup backup-create`

```text
Create a VM backup

Usage: zorvia backup backup-create [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -n, --name <NAME>                Backup name (auto-generated if not specified)
      --backup-type <BACKUP_TYPE>  Backup type (full, incremental, differential) [default: full]
      --compression <COMPRESSION>  Compression type (gzip, zstd, lz4, none) [default: gzip]
      --no-encryption              Disable encryption
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia backup backup-list`

```text
List backups

Usage: zorvia backup backup-list [OPTIONS] [VM]

Arguments:
  [VM]  VM name (optional, shows all if not specified)

Options:
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia backup backup-get`

```text
Show backup details

Usage: zorvia backup backup-get [OPTIONS] <NAME>

Arguments:
  <NAME>  Backup name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia backup backup-delete`

```text
Delete a backup

Usage: zorvia backup backup-delete [OPTIONS] <NAME>

Arguments:
  <NAME>  Backup name

Options:
  -y, --yes      Skip confirmation
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia backup backup-restore`

```text
Restore VM from backup

Usage: zorvia backup backup-restore [OPTIONS] <BACKUP>

Arguments:
  <BACKUP>  Backup name

Options:
  -t, --target <TARGET>  Target VM name (defaults to original)
      --start            Start VM after restore
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia backup backup-verify`

```text
Verify backup integrity

Usage: zorvia backup backup-verify [OPTIONS] <NAME>

Arguments:
  <NAME>  Backup name

Options:
      --verification-type <VERIFICATION_TYPE>
          Verification type (quick, standard, full) [default: standard]
  -v, --verbose
          Enable verbose logging
  -h, --help
          Print help
```

### `zorvia backup backup-schedules`

```text
List backup schedules

Usage: zorvia backup backup-schedules [OPTIONS]

Options:
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia backup backup-schedule-create`

```text
Create backup schedule

Usage: zorvia backup backup-schedule-create [OPTIONS] --schedule <SCHEDULE> <NAME>

Arguments:
  <NAME>  Schedule name

Options:
      --schedule <SCHEDULE>  Schedule type (hourly, daily, weekly, monthly)
      --vm <VM>              VM selector (all, or specific VM name)
  -v, --verbose              Enable verbose logging
  -h, --help                 Print help
```

### `zorvia backup recovery-plan`

```text
Show disaster recovery plan

Usage: zorvia backup recovery-plan [OPTIONS] <NAME>

Arguments:
  <NAME>  Plan name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia backup recovery-execute`

```text
Execute disaster recovery

Usage: zorvia backup recovery-execute [OPTIONS] <PLAN>

Arguments:
  <PLAN>  Plan name

Options:
      --dry-run  Dry run - show what would be done
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```
