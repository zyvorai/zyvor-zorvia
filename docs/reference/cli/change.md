---
title: zorvia change
sidebar_position: 22
---

# `zorvia change`

Drift detection and change planning

## `zorvia change`

```text
Drift detection and change planning

Usage: zorvia change [OPTIONS] <COMMAND>

Commands:
  lint   Lint VM manifests for day-2 pitfalls (live-migration blockers, ephemeral disks, secrets in cloud-init)
  drift  Detect semantic drift between a desired VM and live or captured state
  plan   Translate semantic VM drift into a conservative operational change plan
  help   Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia change lint`

```text
Lint VM manifests for day-2 pitfalls (live-migration blockers, ephemeral disks, secrets in cloud-init)

Usage: zorvia change lint [OPTIONS] <FILES>...

Arguments:
  <FILES>...  KubeVirt VirtualMachine or Zorvia VMConfig files

Options:
      --fail-on <FAIL_ON>  Fail when a finding reaches this severity (none, info, low, medium, high) [default: high]
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -v, --verbose            Enable verbose logging
  -h, --help               Print help
```

### `zorvia change drift`

```text
Detect semantic drift between a desired VM and live or captured state

Usage: zorvia change drift [OPTIONS] <DESIRED>

Arguments:
  <DESIRED>  Desired VM manifest (KubeVirt VirtualMachine or Zorvia VMConfig)

Options:
      --actual <ACTUAL>    Compare against another manifest instead of the live cluster
      --vm <VM>            VM name override for live comparison (defaults to metadata.name)
      --ignore <IGNORE>    Ignore an RFC 6901 JSON pointer; repeat for multiple paths. A pointer ending in /* ignores the entire subtree
      --include-status     Include controller-owned status in the comparison
  -v, --verbose            Enable verbose logging
      --fail-on <FAIL_ON>  Fail when drift reaches this severity (none, info, low, medium, high, critical) [default: high]
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia change plan`

```text
Translate semantic VM drift into a conservative operational change plan

Usage: zorvia change plan [OPTIONS] <DESIRED>

Arguments:
  <DESIRED>  Desired VM manifest (KubeVirt VirtualMachine or Zorvia VMConfig)

Options:
      --actual <ACTUAL>   Compare against another manifest instead of the live cluster
      --vm <VM>           VM name override for live comparison (defaults to metadata.name)
      --ignore <IGNORE>   Ignore an RFC 6901 JSON pointer; repeat for multiple paths. A pointer ending in /* ignores the entire subtree
      --include-status    Include controller-owned status in the comparison
  -v, --verbose           Enable verbose logging
      --fail-on-downtime  Fail when the plan requires planned downtime
      --fail-on-recreate  Fail when the plan requires VM/VMI recreation
  -o, --output <OUTPUT>   Output format (table, yaml, json) [default: table]
  -h, --help              Print help
```
