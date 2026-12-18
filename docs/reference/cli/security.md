---
title: zorvia security
sidebar_position: 13
---

# `zorvia security`

Security scanning, compliance, and audit

## `zorvia security`

```text
Security scanning, compliance, and audit

Usage: zorvia security [OPTIONS] <COMMAND>

Commands:
  security-scan      Scan VM for security vulnerabilities
  security-assess    Show security assessment for a VM
  security-harden    Apply security hardening profile
  security-profiles  List hardening profiles
  compliance-check   Run compliance check
  compliance-report  Show compliance report
  audit-list         List audit events
  audit-get          Show audit log details
  audit-stats        Show audit statistics
  help               Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia security security-scan`

```text
Scan VM for security vulnerabilities

Usage: zorvia security security-scan [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
      --scan-type <SCAN_TYPE>  Scan type (quick, standard, deep, compliance) [default: standard]
      --containers             Include container scanning
  -o, --output <OUTPUT>        Output format (table, json, yaml) [default: table]
  -v, --verbose                Enable verbose logging
  -h, --help                   Print help
```

### `zorvia security security-assess`

```text
Show security assessment for a VM

Usage: zorvia security security-assess [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia security security-harden`

```text
Apply security hardening profile

Usage: zorvia security security-harden [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -p, --profile <PROFILE>  Hardening profile (cis, stig, pci-dss, nist, custom) [default: cis]
      --verify-only        Verify only, don't apply changes
  -v, --verbose            Enable verbose logging
  -h, --help               Print help
```

### `zorvia security security-profiles`

```text
List hardening profiles

Usage: zorvia security security-profiles [OPTIONS]

Options:
  -d, --details  Show detailed information
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia security compliance-check`

```text
Run compliance check

Usage: zorvia security compliance-check [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -f, --framework <FRAMEWORK>  Compliance framework (pci-dss, hipaa, soc2, iso27001, gdpr, nist, cis) [default: pci-dss]
  -o, --output <OUTPUT>        Output format (table, yaml, json) [default: table]
  -v, --verbose                Enable verbose logging
  -h, --help                   Print help
```

### `zorvia security compliance-report`

```text
Show compliance report

Usage: zorvia security compliance-report [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -r, --report-id <REPORT_ID>  Report ID (optional, shows latest if not provided)
  -o, --output <OUTPUT>        Output format (yaml, json) [default: yaml]
  -v, --verbose                Enable verbose logging
  -h, --help                   Print help
```

### `zorvia security audit-list`

```text
List audit events

Usage: zorvia security audit-list [OPTIONS] [VM]

Arguments:
  [VM]  VM name (optional, shows all if not provided)

Options:
      --event-type <EVENT_TYPE>  Event type filter
      --severity <SEVERITY>      Severity filter (critical, high, medium, low, info)
      --security-only            Show only security events
  -o, --output <OUTPUT>          Output format (table, yaml, json) [default: table]
  -v, --verbose                  Enable verbose logging
  -h, --help                     Print help
```

### `zorvia security audit-get`

```text
Show audit log details

Usage: zorvia security audit-get [OPTIONS] <LOG_ID>

Arguments:
  <LOG_ID>  Log ID

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia security audit-stats`

```text
Show audit statistics

Usage: zorvia security audit-stats [OPTIONS] [VM]

Arguments:
  [VM]  VM name (optional, shows all if not provided)

Options:
  -p, --period <PERIOD>  Time period (24h, 7d, 30d, 90d) [default: 7d]
  -o, --output <OUTPUT>  Output format (table, json, yaml) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```
