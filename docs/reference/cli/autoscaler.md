---
title: zorvia autoscaler
sidebar_position: 29
---

# `zorvia autoscaler`

Autoscaler loop status and recent decisions, via the REST API (Experimental, read-only)

## `zorvia autoscaler`

```text
Autoscaler loop status and recent decisions, via the REST API (Experimental, read-only)

Usage: zorvia autoscaler [OPTIONS] <COMMAND>

Commands:
  status     Loop mode, leader state, targets and their hysteresis state
  decisions  Recent decisions, newest first
  help       Print this message or the help of the given subcommand(s)

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia autoscaler status`

```text
Loop mode, leader state, targets and their hysteresis state

Usage: zorvia autoscaler status [OPTIONS]

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia autoscaler decisions`

```text
Recent decisions, newest first

Usage: zorvia autoscaler decisions [OPTIONS]

Options:
      --target <TARGET>    Only this target id
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --limit <LIMIT>      Maximum number of decisions (1..=500) [default: 50]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```
