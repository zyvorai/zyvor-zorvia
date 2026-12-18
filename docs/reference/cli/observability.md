---
title: zorvia observability
sidebar_position: 16
---

# `zorvia observability`

Logs, metrics, alerts, and insights

## `zorvia observability`

```text
Logs, metrics, alerts, and insights

Usage: zorvia observability [OPTIONS] <COMMAND>

Commands:
  logs-query         Query logs
  logs-stats         Show log statistics
  logs-patterns      Analyze log patterns
  metrics-collect    Collect VM metrics
  metrics-query      Query metrics
  metrics-snapshot   Show metrics snapshot
  alerts-list        List alert rules
  alerts-create      Create alert rule
  alerts-active      Show active alerts
  alerts-resolve     Resolve alert
  insights-generate  Generate insights
  recommendations    Show recommendations
  trends-analyze     Analyze trends
  health-check       Check system health
  event-list         List activity events
  event-recent       Show recent activity events
  help               Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia observability logs-query`

```text
Query logs

Usage: zorvia observability logs-query [OPTIONS]

Options:
      --start <START>    Start time (RFC3339 format)
      --end <END>        End time (RFC3339 format)
  -l, --level <LEVEL>    Log level filter (debug, info, warning, error, critical)
  -s, --source <SOURCE>  Source filter
  -v, --verbose          Enable verbose logging
      --search <SEARCH>  Search text
      --limit <LIMIT>    Limit results [default: 100]
  -h, --help             Print help
```

### `zorvia observability logs-stats`

```text
Show log statistics

Usage: zorvia observability logs-stats [OPTIONS]

Options:
      --group-by <GROUP_BY>  Group by (level, source) [default: level]
  -v, --verbose              Enable verbose logging
  -h, --help                 Print help
```

### `zorvia observability logs-patterns`

```text
Analyze log patterns

Usage: zorvia observability logs-patterns [OPTIONS]

Options:
      --min-count <MIN_COUNT>  Minimum pattern count [default: 2]
  -v, --verbose                Enable verbose logging
  -h, --help                   Print help
```

### `zorvia observability metrics-collect`

```text
Collect VM metrics

Usage: zorvia observability metrics-collect [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia observability metrics-query`

```text
Query metrics

Usage: zorvia observability metrics-query [OPTIONS] <NAME>

Arguments:
  <NAME>  Metric name

Options:
      --start <START>              Start time (RFC3339 format)
      --end <END>                  End time (RFC3339 format)
      --aggregation <AGGREGATION>  Aggregation (avg, sum, max, min, p50, p95, p99) [default: avg]
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia observability metrics-snapshot`

```text
Show metrics snapshot

Usage: zorvia observability metrics-snapshot [OPTIONS]

Options:
      --vm <VM>                              Filter by VM
      --cpu-threshold <CPU_THRESHOLD>        CPU threshold for highlighting [default: 80]
      --memory-threshold <MEMORY_THRESHOLD>  Memory threshold for highlighting [default: 80]
  -v, --verbose                              Enable verbose logging
  -h, --help                                 Print help
```

### `zorvia observability alerts-list`

```text
List alert rules

Usage: zorvia observability alerts-list [OPTIONS]

Options:
      --enabled-only         Show only enabled rules
      --severity <SEVERITY>  Filter by severity (info, warning, critical)
  -o, --output <OUTPUT>      Output format (table, yaml, json) [default: table]
  -v, --verbose              Enable verbose logging
  -h, --help                 Print help
```

### `zorvia observability alerts-create`

```text
Create alert rule

Usage: zorvia observability alerts-create [OPTIONS] --severity <SEVERITY> --metric <METRIC> --operator <OPERATOR> --threshold <THRESHOLD> <NAME>

Arguments:
  <NAME>  Rule name

Options:
      --severity <SEVERITY>    Alert severity (info, warning, critical)
      --metric <METRIC>        Metric name
      --operator <OPERATOR>    Threshold operator (gt, lt, eq, gte, lte)
      --threshold <THRESHOLD>  Threshold value
  -v, --verbose                Enable verbose logging
      --duration <DURATION>    Duration in minutes [default: 5]
  -h, --help                   Print help
```

### `zorvia observability alerts-active`

```text
Show active alerts

Usage: zorvia observability alerts-active [OPTIONS]

Options:
      --severity <SEVERITY>  Filter by severity
  -o, --output <OUTPUT>      Output format (table, yaml, json) [default: table]
  -v, --verbose              Enable verbose logging
  -h, --help                 Print help
```

### `zorvia observability alerts-resolve`

```text
Resolve alert

Usage: zorvia observability alerts-resolve [OPTIONS] <ALERT_ID>

Arguments:
  <ALERT_ID>  Alert ID

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia observability insights-generate`

```text
Generate insights

Usage: zorvia observability insights-generate [OPTIONS] [VM]

Arguments:
  [VM]  VM name (optional, analyzes all VMs if not provided)

Options:
      --insight-type <INSIGHT_TYPE>  Insight type (performance, cost, security, availability, capacity)
      --min-severity <MIN_SEVERITY>  Minimum severity (low, medium, high) [default: low]
  -v, --verbose                      Enable verbose logging
  -h, --help                         Print help
```

### `zorvia observability recommendations`

```text
Show recommendations

Usage: zorvia observability recommendations [OPTIONS]

Options:
      --category <CATEGORY>          Category (cost, performance, security, reliability, sustainability)
      --min-priority <MIN_PRIORITY>  Minimum priority (low, medium, high) [default: low]
      --with-savings                 Show estimated savings
  -o, --output <OUTPUT>              Output format (table, yaml, json) [default: table]
  -v, --verbose                      Enable verbose logging
  -h, --help                         Print help
```

### `zorvia observability trends-analyze`

```text
Analyze trends

Usage: zorvia observability trends-analyze [OPTIONS] <METRIC>

Arguments:
  <METRIC>  Metric name

Options:
      --window <WINDOW>        Time window in hours [default: 24]
      --threshold <THRESHOLD>  Significance threshold percentage [default: 10]
  -v, --verbose                Enable verbose logging
  -h, --help                   Print help
```

### `zorvia observability health-check`

```text
Check system health

Usage: zorvia observability health-check [OPTIONS] [COMPONENT]

Arguments:
  [COMPONENT]  Component filter (optional)

Options:
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia observability event-list`

```text
List activity events

Usage: zorvia observability event-list [OPTIONS]

Options:
      --vm <VM>          Filter by VM name
  -l, --limit <LIMIT>    Maximum number of events to show [default: 20]
  -o, --output <OUTPUT>  Output format (text, yaml, json) [default: text]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia observability event-recent`

```text
Show recent activity events

Usage: zorvia observability event-recent [OPTIONS]

Options:
  -l, --limit <LIMIT>    Maximum number of events to show [default: 10]
  -o, --output <OUTPUT>  Output format (text, yaml, json) [default: text]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```
