---
title: zorvia tenancy
sidebar_position: 17
---

# `zorvia tenancy`

Multi-tenancy: tenants, users, roles, quotas, groups

## `zorvia tenancy`

```text
Multi-tenancy: tenants, users, roles, quotas, groups

Usage: zorvia tenancy [OPTIONS] <COMMAND>

Commands:
  tenants-list       List tenants
  tenants-create     Create tenant
  tenants-show       Show tenant details
  tenants-delete     Delete tenant
  users-list         List users
  users-create       Create user
  users-assign-role  Assign role to user
  roles-list         List roles
  roles-show         Show role details
  roles-create       Create custom role
  quotas-list        List resource quotas
  quotas-create      Create resource quota
  quotas-show        Show quota details
  groups-list        List groups
  groups-create      Create group
  groups-add-user    Add user to group
  help               Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia tenancy tenants-list`

```text
List tenants

Usage: zorvia tenancy tenants-list [OPTIONS]

Options:
      --active-only      Show only active tenants
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia tenancy tenants-create`

```text
Create tenant

Usage: zorvia tenancy tenants-create [OPTIONS] --owner <OWNER> --email <EMAIL> <NAME>

Arguments:
  <NAME>  Tenant name

Options:
  -o, --owner <OWNER>              Owner user ID
  -e, --email <EMAIL>              Contact email
  -d, --description <DESCRIPTION>  Description
      --namespace <NAMESPACE>      Default namespace
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia tenancy tenants-show`

```text
Show tenant details

Usage: zorvia tenancy tenants-show [OPTIONS] <TENANT>

Arguments:
  <TENANT>  Tenant ID or name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia tenancy tenants-delete`

```text
Delete tenant

Usage: zorvia tenancy tenants-delete [OPTIONS] <TENANT>

Arguments:
  <TENANT>  Tenant ID

Options:
  -y, --yes      Skip confirmation
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia tenancy users-list`

```text
List users

Usage: zorvia tenancy users-list [OPTIONS]

Options:
      --active-only      Show only active users
  -g, --group <GROUP>    Filter by group
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia tenancy users-create`

```text
Create user

Usage: zorvia tenancy users-create [OPTIONS] --email <EMAIL> <USERNAME>

Arguments:
  <USERNAME>  Username

Options:
  -e, --email <EMAIL>  Email address
  -r, --role <ROLE>    Assign role
  -g, --group <GROUP>  Add to group
  -v, --verbose        Enable verbose logging
  -h, --help           Print help
```

### `zorvia tenancy users-assign-role`

```text
Assign role to user

Usage: zorvia tenancy users-assign-role [OPTIONS] <USER> <ROLE>

Arguments:
  <USER>  User ID or username
  <ROLE>  Role to assign

Options:
  -s, --scope <SCOPE>  Scope (cluster or namespace:NAME) [default: cluster]
  -v, --verbose        Enable verbose logging
  -h, --help           Print help
```

### `zorvia tenancy roles-list`

```text
List roles

Usage: zorvia tenancy roles-list [OPTIONS]

Options:
      --builtin          Show only built-in roles
      --custom           Show only custom roles
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia tenancy roles-show`

```text
Show role details

Usage: zorvia tenancy roles-show [OPTIONS] <ROLE>

Arguments:
  <ROLE>  Role name

Options:
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia tenancy roles-create`

```text
Create custom role

Usage: zorvia tenancy roles-create [OPTIONS] --permissions <PERMISSIONS> <NAME>

Arguments:
  <NAME>  Role name

Options:
  -d, --description <DESCRIPTION>  Description
  -p, --permissions <PERMISSIONS>  Permissions (comma-separated, e.g. vm:create,vm:view)
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia tenancy quotas-list`

```text
List resource quotas

Usage: zorvia tenancy quotas-list [OPTIONS]

Options:
  -n, --namespace <NAMESPACE>  Filter by namespace
      --exceeded               Show only exceeded quotas
  -o, --output <OUTPUT>        Output format (table, yaml, json) [default: table]
  -v, --verbose                Enable verbose logging
  -h, --help                   Print help
```

### `zorvia tenancy quotas-create`

```text
Create resource quota

Usage: zorvia tenancy quotas-create [OPTIONS] --namespace <NAMESPACE> <NAME>

Arguments:
  <NAME>  Quota name

Options:
  -n, --namespace <NAMESPACE>  Namespace
  -p, --preset <PRESET>        Preset (small, medium, large, unlimited) [default: medium]
  -v, --verbose                Enable verbose logging
  -h, --help                   Print help
```

### `zorvia tenancy quotas-show`

```text
Show quota details

Usage: zorvia tenancy quotas-show [OPTIONS] <QUOTA>

Arguments:
  <QUOTA>  Quota ID or name

Options:
      --utilization      Show utilization
  -o, --output <OUTPUT>  Output format (yaml, json) [default: yaml]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia tenancy groups-list`

```text
List groups

Usage: zorvia tenancy groups-list [OPTIONS]

Options:
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia tenancy groups-create`

```text
Create group

Usage: zorvia tenancy groups-create [OPTIONS] <NAME>

Arguments:
  <NAME>  Group name

Options:
  -d, --description <DESCRIPTION>  Description
  -r, --role <ROLE>                Assign role to group
  -v, --verbose                    Enable verbose logging
  -h, --help                       Print help
```

### `zorvia tenancy groups-add-user`

```text
Add user to group

Usage: zorvia tenancy groups-add-user [OPTIONS] <GROUP> <USER>

Arguments:
  <GROUP>  Group ID or name
  <USER>   User ID or username

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```
