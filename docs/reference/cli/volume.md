---
title: zorvia volume
sidebar_position: 26
---

# `zorvia volume`

Volume encryption, via the REST API (Experimental)

## `zorvia volume`

```text
Volume encryption, via the REST API (Experimental)

Usage: zorvia volume [OPTIONS] <COMMAND>

Commands:
  encryption  Envelope encryption of volumes (Experimental: needs ZORVIA_EXPERIMENTAL=1 on the server)
  help        Print this message or the help of the given subcommand(s)

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia volume encryption`

```text
Envelope encryption of volumes (Experimental: needs ZORVIA_EXPERIMENTAL=1 on the server)

Usage: zorvia volume encryption [OPTIONS] <COMMAND>

Commands:
  status       Show the key provider and its readiness
  plan         Preflight an encrypted volume (changes nothing)
  apply        Wrap a key, create its Secret and the DataVolume (needs --yes)
  guest-token  Issue a one-time guest-LUKS unlock token and the guest cloud-config (needs --yes). The output contains a single-use bearer token; treat it as a secret
  rotate       Re-wrap a volume's key under the current provider key (needs --yes)
  help         Print this message or the help of the given subcommand(s)

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia volume encryption status`

```text
Show the key provider and its readiness

Usage: zorvia volume encryption status [OPTIONS]

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia volume encryption plan`

```text
Preflight an encrypted volume (changes nothing)

Usage: zorvia volume encryption plan [OPTIONS] --size <SIZE> --storage-class <STORAGE_CLASS> <VM> <VOLUME>

Arguments:
  <VM>      VM name
  <VOLUME>  Disk name (the DataVolume is <vm>-<volume>)

Options:
      --size <SIZE>
          Requested size, e.g. 20Gi
      --url <URL>
          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --storage-class <STORAGE_CLASS>
          StorageClass that encrypts
      --token <TOKEN>
          API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --acknowledge-unverified-encryption
          Accept a StorageClass whose provisioner Zorvia cannot verify as encrypting
      --insecure
          Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>
          PEM file with the CA certificate that signed the server's certificate
      --guest-luks
          LUKS inside the guest instead of a StorageClass that encrypts (Experimental, partial)
  -v, --verbose
          Enable verbose logging
  -o, --output <OUTPUT>
          Output format (table, yaml, json) [default: table]
  -h, --help
          Print help
```

#### `zorvia volume encryption apply`

```text
Wrap a key, create its Secret and the DataVolume (needs --yes)

Usage: zorvia volume encryption apply [OPTIONS] --size <SIZE> --storage-class <STORAGE_CLASS> <VM> <VOLUME>

Arguments:
  <VM>      VM name
  <VOLUME>  Disk name

Options:
      --size <SIZE>
          Requested size, e.g. 20Gi
      --url <URL>
          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --storage-class <STORAGE_CLASS>
          StorageClass that encrypts
      --token <TOKEN>
          API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --acknowledge-unverified-encryption
          Accept a StorageClass whose provisioner Zorvia cannot verify as encrypting
      --insecure
          Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>
          PEM file with the CA certificate that signed the server's certificate
      --guest-luks
          LUKS inside the guest instead of a StorageClass that encrypts (Experimental, partial)
  -v, --verbose
          Enable verbose logging
  -o, --output <OUTPUT>
          Output format (table, yaml, json) [default: table]
      --yes
          Confirm the change
  -h, --help
          Print help
```

#### `zorvia volume encryption guest-token`

```text
Issue a one-time guest-LUKS unlock token and the guest cloud-config (needs --yes). The output contains a single-use bearer token; treat it as a secret

Usage: zorvia volume encryption guest-token [OPTIONS] <VM> <VOLUME>

Arguments:
  <VM>      VM name
  <VOLUME>  Disk name

Options:
      --ttl <TTL>          Token lifetime in seconds (30-900)
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --yes                Confirm
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia volume encryption rotate`

```text
Re-wrap a volume's key under the current provider key (needs --yes)

Usage: zorvia volume encryption rotate [OPTIONS] <VM> <VOLUME>

Arguments:
  <VM>      VM name
  <VOLUME>  Disk name

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --yes                Confirm the change
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```
