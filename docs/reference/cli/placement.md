---
title: zorvia placement
sidebar_position: 20
---

# `zorvia placement`

Placement advice and rebalancing

## `zorvia placement`

```text
Placement advice and rebalancing

Usage: zorvia placement [OPTIONS] <COMMAND>

Commands:
  placement-advisor    Explain the best node for a prospective VM
  placement-rebalance  Recommend migrations that reduce node imbalance; does not execute them
  help                 Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia placement placement-advisor`

```text
Explain the best node for a prospective VM

Usage: zorvia placement placement-advisor [OPTIONS] --cpu <CPU> --memory-gib <MEMORY_GIB>

Options:
      --cpu <CPU>                        
      --memory-gib <MEMORY_GIB>          
      --required-label <REQUIRED_LABEL>  
      --avoid-node <AVOID_NODE>          
  -v, --verbose                          Enable verbose logging
      --preferred-zone <PREFERRED_ZONE>  
  -o, --output <OUTPUT>                  [default: table]
  -h, --help                             Print help
```

### `zorvia placement placement-rebalance`

```text
Recommend migrations that reduce node imbalance; does not execute them

Usage: zorvia placement placement-rebalance [OPTIONS]

Options:
      --threshold <THRESHOLD>            [default: 0.15]
      --max-migrations <MAX_MIGRATIONS>  [default: 5]
  -o, --output <OUTPUT>                  [default: table]
  -v, --verbose                          Enable verbose logging
  -h, --help                             Print help
```
