---
title: zorvia automation
sidebar_position: 15
---

# `zorvia automation`

Automation, workflows, and schedules

## `zorvia automation`

```text
Automation, workflows, and schedules

Usage: zorvia automation [OPTIONS] <COMMAND>

Commands:
  automation-list      List automation rules
  automation-create    Create automation rule
  automation-get       Show automation rule details
  automation-run       Execute automation rule
  workflow-list        List workflows
  workflow-create      Create workflow
  workflow-get         Show workflow details
  workflow-run         Execute workflow
  workflow-executions  List workflow executions
  schedule-list        List scheduled tasks
  schedule-create      Create scheduled task
  help                 Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia automation automation-list`

```text
List automation rules

Usage: zorvia automation automation-list [OPTIONS]

Options:
      --enabled-only     Show only enabled rules
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia automation automation-create`

```text
Create automation rule

Usage: zorvia automation automation-create [OPTIONS] <NAME>

Arguments:
  <NAME>  Rule name

Options:
  -d, --description <DESCRIPTION>  Description
  -t, --trigger <TRIGGER>          Trigger type (manual, schedule, event, metric) [default: manual]
      --enable                     Enable immediately
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia automation automation-get`

```text
Show automation rule details

Usage: zorvia automation automation-get [OPTIONS] <RULE>

Arguments:
  <RULE>  Rule ID or name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia automation automation-run`

```text
Execute automation rule

Usage: zorvia automation automation-run [OPTIONS] <RULE>

Arguments:
  <RULE>  Rule ID or name

Options:
      --dry-run  Dry run - show what would be done
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia automation workflow-list`

```text
List workflows

Usage: zorvia automation workflow-list [OPTIONS]

Options:
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia automation workflow-create`

```text
Create workflow

Usage: zorvia automation workflow-create [OPTIONS] <NAME>

Arguments:
  <NAME>  Workflow name

Options:
  -d, --description <DESCRIPTION>  Description
  -t, --template <TEMPLATE>        Template (provisioning, disaster-recovery, maintenance)
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia automation workflow-get`

```text
Show workflow details

Usage: zorvia automation workflow-get [OPTIONS] <WORKFLOW>

Arguments:
  <WORKFLOW>  Workflow ID or name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia automation workflow-run`

```text
Execute workflow

Usage: zorvia automation workflow-run [OPTIONS] <WORKFLOW>

Arguments:
  <WORKFLOW>  Workflow ID or name

Options:
  -w, --watch    Show execution progress
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia automation workflow-executions`

```text
List workflow executions

Usage: zorvia automation workflow-executions [OPTIONS] [WORKFLOW]

Arguments:
  [WORKFLOW]  Workflow ID or name (optional, shows all if not provided)

Options:
  -l, --limit <LIMIT>    Limit results [default: 10]
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia automation schedule-list`

```text
List scheduled tasks

Usage: zorvia automation schedule-list [OPTIONS]

Options:
      --enabled-only     Show only enabled tasks
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia automation schedule-create`

```text
Create scheduled task

Usage: zorvia automation schedule-create [OPTIONS] --rule <RULE> --schedule <SCHEDULE> <NAME>

Arguments:
  <NAME>  Task name

Options:
  -r, --rule <RULE>          Rule ID to execute
  -s, --schedule <SCHEDULE>  Schedule (hourly, daily, weekly, interval:3600)
      --enable               Enable immediately
  -v, --verbose              Enable verbose logging
  -h, --help                 Print help
```
