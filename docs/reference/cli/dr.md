---
title: zorvia dr
sidebar_position: 25
---

# `zorvia dr`

Disaster-recovery pairs, via the REST API (Experimental)

## `zorvia dr`

```text
Disaster-recovery pairs, via the REST API (Experimental)

Usage: zorvia dr [OPTIONS] <COMMAND>

Commands:
  pair  Disaster-recovery pairs (Experimental: needs ZORVIA_EXPERIMENTAL=1 on the server)
  help  Print this message or the help of the given subcommand(s)

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia dr pair`

```text
Disaster-recovery pairs (Experimental: needs ZORVIA_EXPERIMENTAL=1 on the server)

Usage: zorvia dr pair [OPTIONS] <COMMAND>

Commands:
  list           List pairs with their RPO/RTO status
  create         Create a pair for a VM
  delete         Delete a pair (the VMs and backups are not touched; refused while a failover or failback is active). Needs --yes
  status         Show RPO/RTO health, lag and last success
  failover       Fail over to the DR copy. Dry run (plan only) unless --execute is given
  failback-plan  Show the manual failback steps and blockers
  resume         Resume replication after a manual failback
  help           Print this message or the help of the given subcommand(s)

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia dr pair list`

```text
List pairs with their RPO/RTO status

Usage: zorvia dr pair list [OPTIONS]

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia dr pair create`

```text
Create a pair for a VM

Usage: zorvia dr pair create [OPTIONS] --vm <VM> --rpo-seconds <RPO_SECONDS> <NAME>

Arguments:
  <NAME>  Pair name

Options:
      --url <URL>                    Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --vm <VM>                      Source VM
      --namespace <NAMESPACE>        Source namespace (default: the server's)
      --token <TOKEN>                API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --dr-namespace <DR_NAMESPACE>  Namespace the VM is restored into on failover
      --insecure                     Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>            PEM file with the CA certificate that signed the server's certificate
      --rpo-seconds <RPO_SECONDS>    Recovery point objective in seconds (60..604800)
  -v, --verbose                      Enable verbose logging
  -o, --output <OUTPUT>              Output format (table, yaml, json) [default: table]
      --rto-seconds <RTO_SECONDS>    Recovery time objective in seconds
  -h, --help                         Print help
```

#### `zorvia dr pair delete`

```text
Delete a pair (the VMs and backups are not touched; refused while a failover or failback is active). Needs --yes

Usage: zorvia dr pair delete [OPTIONS] <NAME>

Arguments:
  <NAME>  Pair name

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --yes                Confirm the deletion
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia dr pair status`

```text
Show RPO/RTO health, lag and last success

Usage: zorvia dr pair status [OPTIONS] <NAME>

Arguments:
  <NAME>  Pair name

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia dr pair failover`

```text
Fail over to the DR copy. Dry run (plan only) unless --execute is given

Usage: zorvia dr pair failover [OPTIONS] <NAME>

Arguments:
  <NAME>  Pair name

Options:
      --execute            Really fail over (otherwise only the plan is shown)
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --confirm <CONFIRM>  With --execute: the exact phrase "failover <pair name>"
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --no-start           Restore the VM but do not start it
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia dr pair failback-plan`

```text
Show the manual failback steps and blockers

Usage: zorvia dr pair failback-plan [OPTIONS] <NAME>

Arguments:
  <NAME>  Pair name

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia dr pair resume`

```text
Resume replication after a manual failback

Usage: zorvia dr pair resume [OPTIONS] --confirm <CONFIRM> <NAME>

Arguments:
  <NAME>  Pair name

Options:
      --confirm <CONFIRM>  The exact phrase "resume <pair name>"
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```
