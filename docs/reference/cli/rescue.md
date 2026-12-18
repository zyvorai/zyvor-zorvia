---
title: zorvia rescue
sidebar_position: 28
---

# `zorvia rescue`

Offline guest-disk rescue operations, via the REST API (Experimental)

## `zorvia rescue`

```text
Offline guest-disk rescue operations, via the REST API (Experimental)

Usage: zorvia rescue [OPTIONS] <COMMAND>

Commands:
  reset-password    Reset a guest user's password on a stopped VM. The password is read from a no-echo prompt, or one line of stdin when piped; there is no password option
  install-packages  Install packages into a stopped VM's disk
  inspect           Collect a bounded, redacted summary of a stopped VM's disk
  status            Show the state and result of a rescue job
  help              Print this message or the help of the given subcommand(s)

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia rescue reset-password`

```text
Reset a guest user's password on a stopped VM. The password is read from a no-echo prompt, or one line of stdin when piped; there is no password option

Usage: zorvia rescue reset-password [OPTIONS] <VM>

Arguments:
  <VM>  VM name (must be stopped)

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --user <USER>        Guest user [default: root]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --wait               Wait for the job to finish and print its final status
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --timeout <TIMEOUT>  With --wait: give up after this many seconds (1..86400) [default: 600]
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia rescue install-packages`

```text
Install packages into a stopped VM's disk

Usage: zorvia rescue install-packages [OPTIONS] <VM> <PACKAGES>...

Arguments:
  <VM>           VM name (must be stopped)
  <PACKAGES>...  Package names

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --wait               Wait for the job to finish and print its final status
      --timeout <TIMEOUT>  With --wait: give up after this many seconds (1..86400) [default: 600]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia rescue inspect`

```text
Collect a bounded, redacted summary of a stopped VM's disk

Usage: zorvia rescue inspect [OPTIONS] <VM>

Arguments:
  <VM>  VM name (must be stopped)

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --wait               Wait for the job to finish and print its final status
      --timeout <TIMEOUT>  With --wait: give up after this many seconds (1..86400) [default: 600]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia rescue status`

```text
Show the state and result of a rescue job

Usage: zorvia rescue status [OPTIONS] <VM> <JOB>

Arguments:
  <VM>   VM name
  <JOB>  Job name returned when the operation was queued

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```
