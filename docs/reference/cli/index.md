---
title: CLI reference
sidebar_position: 1
---

# CLI reference

These pages are generated from `zorvia --help` of the **v0.9.0** binary, walking every subcommand, so flags and defaults are exactly what the binary reports. Run `zorvia <command> --help` for the same text, and `zorvia commands` for the grouped list.

## Global options

```text
      --namespace <NAMESPACE>    Kubernetes namespace [env: ZORVIA_NAMESPACE=] [default: default]
      --kubeconfig <KUBECONFIG>  Path to kubeconfig file [env: KUBECONFIG=]
      --config <CONFIG>          Path to config file (default: ~/.config/zorvia/config.toml) [env: ZORVIA_CONFIG=]
  -v, --verbose                  Enable verbose logging
  -h, --help                     Print help
  -V, --version                  Print version
```

Commands marked *via the REST API* call a running Zorvia server (see [REST API reference](../rest-api.md)); the others use your kubeconfig directly.

## Commands

| Command | What it does |
|---|---|
| [`vm`](vm.md) | VM lifecycle: create, list, inspect, and control virtual machines |
| [`template`](template.md) | OS templates and config generation |
| [`profile`](profile.md) | Reusable VM configuration profiles |
| [`blueprint`](blueprint.md) | Multi-VM blueprints and deployment |
| [`advisor`](advisor.md) | Health checks and recommendations |
| [`snapshot`](snapshot.md) | VM disk snapshots |
| [`monitor`](monitor.md) | Live resource monitoring |
| [`disk`](disk.md) | Disk management |
| [`network`](network.md) | Networking |
| [`migration`](migration.md) | VM live migration |
| [`ha`](ha.md) | High availability and node evacuation |
| [`backup`](backup.md) | Backup, restore, and disaster recovery |
| [`security`](security.md) | Security scanning, compliance, and audit |
| [`cost`](cost.md) | Cost analysis, budgets, and optimization |
| [`automation`](automation.md) | Automation, workflows, and schedules |
| [`observability`](observability.md) | Logs, metrics, alerts, and insights |
| [`tenancy`](tenancy.md) | Multi-tenancy: tenants, users, roles, quotas, groups |
| [`inventory`](inventory.md) | Inventory, tags, attributes, and activity |
| [`maintenance`](maintenance.md) | Maintenance mode |
| [`placement`](placement.md) | Placement advice and rebalancing |
| [`dev`](dev.md) | Developer tooling |
| [`change`](change.md) | Drift detection and change planning |
| [`guest`](guest.md) | Guest agent insight and image readiness |
| [`api`](api.md) | API server, keys, webhooks, and TUI |
| [`dr`](dr.md) | Disaster-recovery pairs, via the REST API (Experimental) |
| [`volume`](volume.md) | Volume encryption, via the REST API (Experimental) |
| [`certs`](certs.md) | Certificate inventory, expiry alerts and cert-manager renewal, via the REST API (Experimental) |
| [`rescue`](rescue.md) | Offline guest-disk rescue operations, via the REST API (Experimental) |
| [`autoscaler`](autoscaler.md) | Autoscaler loop status and recent decisions, via the REST API (Experimental, read-only) |
| [`mcp`](mcp.md) | MCP server for AI assistants: a stdio bridge to a Zorvia API (see docs/MCP.md) |
| [`config`](config.md) | Zorvia's own CLI configuration file |
| [`init`](init.md) | Initialize a new zorvia project |
| [`info`](info.md) | Show environment and version information |
| [`adopt`](adopt.md) | Read-only report on the VMs Zorvia can see and what it manages today |
| [`cloud`](cloud.md) | Build a cluster on AWS, Azure or Google Cloud and run Zorvia on it |
| [`commands`](commands.md) | List all commands grouped by category |
