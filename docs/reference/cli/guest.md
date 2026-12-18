---
title: zorvia guest
sidebar_position: 23
---

# `zorvia guest`

Guest agent insight and image readiness

## `zorvia guest`

```text
Guest agent insight and image readiness

Usage: zorvia guest [OPTIONS] <COMMAND>

Commands:
  guest-insight  Inspect QEMU Guest Agent and guest OS/network visibility for a VM
  image-bundle   Generate a versioned CDI DataVolume plus stable DataSource golden-image bundle
  image-upload   Upload a local disk image (qcow2, raw, vmdk, vhdx, vhd, vdi, iso) to a new CDI DataVolume through the upload proxy (Experimental: needs ZORVIA_EXPERIMENTAL=1)
  wait-ready     Wait until a VM has an IP and Ready=True (cloud-init / DHCP done)
  wait-image     Wait until a CDI DataVolume reaches Succeeded
  help           Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia guest guest-insight`

```text
Inspect QEMU Guest Agent and guest OS/network visibility for a VM

Usage: zorvia guest guest-insight [OPTIONS] <VM>

Arguments:
  <VM>  VM name

Options:
  -o, --output <OUTPUT>  Output format (table, yaml, json) [default: table]
      --strict           Return non-zero when QEMU Guest Agent is not detected
  -v, --verbose          Enable verbose logging
  -h, --help             Print help
```

### `zorvia guest image-bundle`

```text
Generate a versioned CDI DataVolume plus stable DataSource golden-image bundle

Usage: zorvia guest image-bundle [OPTIONS] --version <VERSION> --source <SOURCE> --size <SIZE> <NAME>

Arguments:
  <NAME>  Stable image name / DataSource alias

Options:
      --version <VERSION>              Immutable image version (for example 24.04-r2)
      --source <SOURCE>                CDI source URL (http[s]://... or docker://...)
      --source-type <SOURCE_TYPE>      Source type (http or registry) [default: http]
      --size <SIZE>                    Requested PVC size
  -v, --verbose                        Enable verbose logging
      --storage-class <STORAGE_CLASS>  StorageClass for the imported DataVolume
      --checksum <CHECKSUM>            Optional source checksum annotation
  -o, --output <OUTPUT>                Output file (defaults to stdout)
      --format <FORMAT>                Output format (yaml or json) [default: yaml]
  -h, --help                           Print help
```

### `zorvia guest image-upload`

```text
Upload a local disk image (qcow2, raw, vmdk, vhdx, vhd, vdi, iso) to a new CDI DataVolume through the upload proxy (Experimental: needs ZORVIA_EXPERIMENTAL=1)

Usage: zorvia guest image-upload [OPTIONS] --name <NAME> --size <SIZE> <FILE>

Arguments:
  <FILE>  Path to the image file

Options:
      --name <NAME>                    DataVolume / PVC name to create
      --size <SIZE>                    Requested PVC size (for example 20Gi); must hold the virtual disk size
      --storage-class <STORAGE_CLASS>  StorageClass for the DataVolume
      --format <FORMAT>                Declared format (raw, qcow2, vmdk, vhdx, vhd, vdi, iso); must match detection
  -v, --verbose                        Enable verbose logging
      --sha256 <SHA256>                Expected SHA-256 of the file; a mismatch aborts the upload
      --proxy-url <PROXY_URL>          CDI upload proxy URL (https) [env: ZORVIA_CDI_UPLOAD_PROXY_URL=]
      --proxy-ca <PROXY_CA>            PEM CA file for the proxy certificate [env: ZORVIA_CDI_UPLOAD_PROXY_CA_FILE=]
      --max-bytes <MAX_BYTES>          Hard size cap in bytes (default 20 GiB)
      --validate-only                  Only detect and validate the format; do not touch the cluster
  -h, --help                           Print help
```

### `zorvia guest wait-ready`

```text
Wait until a VM has an IP and Ready=True (cloud-init / DHCP done)

Usage: zorvia guest wait-ready [OPTIONS] <NAME>

Arguments:
  <NAME>  VM name

Options:
      --timeout <TIMEOUT>  Timeout in seconds [default: 120]
  -v, --verbose            Enable verbose logging
  -h, --help               Print help
```

### `zorvia guest wait-image`

```text
Wait until a CDI DataVolume reaches Succeeded

Usage: zorvia guest wait-image [OPTIONS] <NAME>

Arguments:
  <NAME>  DataVolume name

Options:
      --timeout <TIMEOUT>  Timeout in seconds [default: 90]
  -v, --verbose            Enable verbose logging
  -h, --help               Print help
```
