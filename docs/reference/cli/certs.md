---
title: zorvia certs
sidebar_position: 27
---

# `zorvia certs`

Certificate inventory, expiry alerts and cert-manager renewal, via the REST API (Experimental)

## `zorvia certs`

```text
Certificate inventory, expiry alerts and cert-manager renewal, via the REST API (Experimental)

Usage: zorvia certs [OPTIONS] <COMMAND>

Commands:
  list          List certificates (subject, issuer, SANs, expiry, key, flags); never prints keys
  status        Expiry-monitoring settings and the last check
  alerts        Recent expiry alerts
  cert-manager  cert-manager Certificates and their Ready state
  help          Print this message or the help of the given subcommand(s)

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia certs list`

```text
List certificates (subject, issuer, SANs, expiry, key, flags); never prints keys

Usage: zorvia certs list [OPTIONS]

Options:
      --namespace <NAMESPACE>
          Only this namespace (also hides Zorvia's own certificate files)
      --url <URL>
          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --expiring-within-days <EXPIRING_WITHIN_DAYS>
          Only certificates expiring within this many days (or already expired)
      --token <TOKEN>
          API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure
          Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>
          PEM file with the CA certificate that signed the server's certificate
  -v, --verbose
          Enable verbose logging
  -o, --output <OUTPUT>
          Output format (table, yaml, json) [default: table]
  -h, --help
          Print help
```

### `zorvia certs status`

```text
Expiry-monitoring settings and the last check

Usage: zorvia certs status [OPTIONS]

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia certs alerts`

```text
Recent expiry alerts

Usage: zorvia certs alerts [OPTIONS]

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia certs cert-manager`

```text
cert-manager Certificates and their Ready state

Usage: zorvia certs cert-manager [OPTIONS] <COMMAND>

Commands:
  list   List cert-manager Certificates with Ready state
  renew  Ask cert-manager to re-issue a Certificate (marks it Issuing, like `cmctl renew`)
  help   Print this message or the help of the given subcommand(s)

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia certs cert-manager list`

```text
List cert-manager Certificates with Ready state

Usage: zorvia certs cert-manager list [OPTIONS]

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia certs cert-manager renew`

```text
Ask cert-manager to re-issue a Certificate (marks it Issuing, like `cmctl renew`)

Usage: zorvia certs cert-manager renew [OPTIONS] --confirm <CONFIRM> <NAMESPACE> <NAME>

Arguments:
  <NAMESPACE>  Certificate namespace
  <NAME>       Certificate name

Options:
      --confirm <CONFIRM>  The exact phrase "renew <namespace>/<name>"
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```
