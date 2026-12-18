---
title: zorvia cost
sidebar_position: 14
---

# `zorvia cost`

Cost analysis, budgets, and optimization

## `zorvia cost`

```text
Cost analysis, budgets, and optimization

Usage: zorvia cost [OPTIONS] <COMMAND>

Commands:
  cost-analyze   Show VM cost analysis
  cost-summary   Show cost summary
  cost-report    Generate cost report
  budget-list    Manage budgets
  budget-create  Create a budget
  budget-status  Show budget status
  cost-optimize  Get cost optimization recommendations
  cost-waste     Show cost waste report
  cost-forecast  Forecast costs
  help           Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia cost cost-analyze`

```text
Show VM cost analysis

Usage: zorvia cost cost-analyze [OPTIONS] [VM]

Arguments:
  [VM]  VM name (optional, shows all if not provided)

Options:
  -p, --period <PERIOD>  Time period (7d, 30d, 90d, 180d, 365d) [default: 30d]
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia cost cost-summary`

```text
Show cost summary

Usage: zorvia cost cost-summary [OPTIONS]

Options:
  -n, --namespace <NAMESPACE>  Namespace filter
  -p, --period <PERIOD>        Time period (7d, 30d, 90d, 180d, 365d) [default: 30d]
      --group-by <GROUP_BY>    Group by (namespace, team, project)
  -o, --output <OUTPUT>        Output format (table, yaml, json) [default: table]
  -v, --verbose                Enable verbose logging
  -h, --help                   Print help
```

### `zorvia cost cost-report`

```text
Generate cost report

Usage: zorvia cost cost-report [OPTIONS]

Options:
  -r, --report-type <REPORT_TYPE>  Report type (daily, weekly, monthly, quarterly, yearly) [default: monthly]
  -f, --format <FORMAT>            Export format (json, csv, yaml) [default: json]
  -o, --output <OUTPUT>            Output file (defaults to stdout)
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia cost budget-list`

```text
Manage budgets

Usage: zorvia cost budget-list [OPTIONS]

Options:
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia cost budget-create`

```text
Create a budget

Usage: zorvia cost budget-create [OPTIONS] --amount <AMOUNT> <NAME>

Arguments:
  <NAME>  Budget name

Options:
  -a, --amount <AMOUNT>
          Budget amount
  -p, --period <PERIOD>
          Budget period (daily, weekly, monthly, quarterly, yearly) [default: monthly]
  -s, --scope <SCOPE>
          Scope (global, namespace:NAME, team:NAME, project:NAME) [default: global]
      --alert-threshold <ALERT_THRESHOLD>
          Alert threshold (e.g., 80 for 80%)
  -v, --verbose
          Enable verbose logging
  -h, --help
          Print help
```

### `zorvia cost budget-status`

```text
Show budget status

Usage: zorvia cost budget-status [OPTIONS] <NAME>

Arguments:
  <NAME>  Budget name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia cost cost-optimize`

```text
Get cost optimization recommendations

Usage: zorvia cost cost-optimize [OPTIONS] [VM]

Arguments:
  [VM]  VM name (optional, shows all if not provided)

Options:
      --high-priority-only  Show only high priority recommendations
  -o, --output <OUTPUT>     Output format (table, yaml, json) [default: table]
  -v, --verbose             Enable verbose logging
  -h, --help                Print help
```

### `zorvia cost cost-waste`

```text
Show cost waste report

Usage: zorvia cost cost-waste [OPTIONS]

Options:
      --waste-type <WASTE_TYPE>  Waste type filter (idle, oversized, storage, snapshots)
      --min-waste <MIN_WASTE>    Minimum monthly waste to show [default: 10]
  -o, --output <OUTPUT>          Output format (table, yaml, json) [default: table]
  -v, --verbose                  Enable verbose logging
  -h, --help                     Print help
```

### `zorvia cost cost-forecast`

```text
Forecast costs

Usage: zorvia cost cost-forecast [OPTIONS]

Options:
  -b, --budget <BUDGET>  Budget to compare against
  -p, --period <PERIOD>  Forecast period (7d, 30d, 90d) [default: 30d]
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```
