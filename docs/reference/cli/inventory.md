---
title: zorvia inventory
sidebar_position: 18
---

# `zorvia inventory`

Inventory, tags, attributes, and activity

## `zorvia inventory`

```text
Inventory, tags, attributes, and activity

Usage: zorvia inventory [OPTIONS] <COMMAND>

Commands:
  show                      Show Datacenter -> Cluster -> Host/Folder -> VM inventory
  tag-set                   Set/remove VM tags backed by Kubernetes labels
  tag-remove                
  attribute-set             Set/remove custom attributes backed by Kubernetes annotations
  attribute-remove          
  inventory-datacenter-set  Logical inventory assignment
  inventory-cluster-set     
  inventory-folder-set      
  pool                      Resource pools (named VM sets with advisory limits), via the REST API (Experimental: needs ZORVIA_EXPERIMENTAL=1 on the server)
  activity                  Recent Tasks, Events and Alarms derived from Kubernetes Events
  help                      Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia inventory show`

```text
Show Datacenter -> Cluster -> Host/Folder -> VM inventory

Usage: zorvia inventory show [OPTIONS]

Options:
  -A, --all-namespaces           
      --datacenter <DATACENTER>  
      --cluster <CLUSTER>        
      --folder <FOLDER>          
  -v, --verbose                  Enable verbose logging
  -o, --output <OUTPUT>          [default: table]
  -h, --help                     Print help
```

### `zorvia inventory tag-set`

```text
Set/remove VM tags backed by Kubernetes labels

Usage: zorvia inventory tag-set [OPTIONS] <VM> <KEY> <VALUE>

Arguments:
  <VM>     
  <KEY>    
  <VALUE>  

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia inventory tag-remove`

```text
Usage: zorvia inventory tag-remove [OPTIONS] <VM> <KEY>

Arguments:
  <VM>   
  <KEY>  

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia inventory attribute-set`

```text
Set/remove custom attributes backed by Kubernetes annotations

Usage: zorvia inventory attribute-set [OPTIONS] <VM> <KEY> <VALUE>

Arguments:
  <VM>     
  <KEY>    
  <VALUE>  

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia inventory attribute-remove`

```text
Usage: zorvia inventory attribute-remove [OPTIONS] <VM> <KEY>

Arguments:
  <VM>   
  <KEY>  

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia inventory inventory-datacenter-set`

```text
Logical inventory assignment

Usage: zorvia inventory inventory-datacenter-set [OPTIONS] <VM> <DATACENTER>

Arguments:
  <VM>          
  <DATACENTER>  

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia inventory inventory-cluster-set`

```text
Usage: zorvia inventory inventory-cluster-set [OPTIONS] <VM> <CLUSTER>

Arguments:
  <VM>       
  <CLUSTER>  

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia inventory inventory-folder-set`

```text
Usage: zorvia inventory inventory-folder-set [OPTIONS] <VM> <FOLDER>

Arguments:
  <VM>      
  <FOLDER>  

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia inventory pool`

```text
Resource pools (named VM sets with advisory limits), via the REST API (Experimental: needs ZORVIA_EXPERIMENTAL=1 on the server)

Usage: zorvia inventory pool [OPTIONS] <COMMAND>

Commands:
  list       List pools with usage and limit status
  create     Define a pool with optional limits (evaluated read-only; advisory at VM create)
  show       Show one pool with its member VMs
  report     Usage versus limits for one pool (read-only)
  hierarchy  Datacenter > cluster > folder > pool view
  assign     Add a VM to a pool (sets the pool.zorvia.io/<pool> label)
  unassign   Remove a VM from a pool
  delete     Delete a pool definition (refused while VMs are members unless --unassign)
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

#### `zorvia inventory pool list`

```text
List pools with usage and limit status

Usage: zorvia inventory pool list [OPTIONS]

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia inventory pool create`

```text
Define a pool with optional limits (evaluated read-only; advisory at VM create)

Usage: zorvia inventory pool create [OPTIONS] <NAME>

Arguments:
  <NAME>  Pool name (lowercase letters, digits, '-')

Options:
      --description <DESCRIPTION>
          Short description
      --url <URL>
          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --max-vms <MAX_VMS>
          Maximum number of VMs
      --token <TOKEN>
          API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure
          Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --max-vcpus <MAX_VCPUS>
          Maximum total vCPUs
      --ca-cert <CA_CERT>
          PEM file with the CA certificate that signed the server's certificate
      --max-memory-mib <MAX_MEMORY_MIB>
          Maximum total memory in MiB
  -v, --verbose
          Enable verbose logging
  -o, --output <OUTPUT>
          Output format (table, yaml, json) [default: table]
  -h, --help
          Print help
```

#### `zorvia inventory pool show`

```text
Show one pool with its member VMs

Usage: zorvia inventory pool show [OPTIONS] <NAME>

Arguments:
  <NAME>  Pool name

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia inventory pool report`

```text
Usage versus limits for one pool (read-only)

Usage: zorvia inventory pool report [OPTIONS] <NAME>

Arguments:
  <NAME>  Pool name

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia inventory pool hierarchy`

```text
Datacenter > cluster > folder > pool view

Usage: zorvia inventory pool hierarchy [OPTIONS]

Options:
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

#### `zorvia inventory pool assign`

```text
Add a VM to a pool (sets the pool.zorvia.io/<pool> label)

Usage: zorvia inventory pool assign [OPTIONS] <POOL> <VM>

Arguments:
  <POOL>  Pool name
  <VM>    VM name

Options:
      --namespace <NAMESPACE>  VM namespace (default: the server's)
      --url <URL>              Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>          API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure               Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>      PEM file with the CA certificate that signed the server's certificate
  -v, --verbose                Enable verbose logging
  -o, --output <OUTPUT>        Output format (table, yaml, json) [default: table]
  -h, --help                   Print help
```

#### `zorvia inventory pool unassign`

```text
Remove a VM from a pool

Usage: zorvia inventory pool unassign [OPTIONS] <POOL> <VM>

Arguments:
  <POOL>  Pool name
  <VM>    VM name

Options:
      --namespace <NAMESPACE>  VM namespace (default: the server's)
      --url <URL>              Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>          API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure               Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>      PEM file with the CA certificate that signed the server's certificate
  -v, --verbose                Enable verbose logging
  -o, --output <OUTPUT>        Output format (table, yaml, json) [default: table]
  -h, --help                   Print help
```

#### `zorvia inventory pool delete`

```text
Delete a pool definition (refused while VMs are members unless --unassign)

Usage: zorvia inventory pool delete [OPTIONS] <NAME>

Arguments:
  <NAME>  Pool name

Options:
      --unassign           Also remove the pool label from every member VM
      --url <URL>          Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152 [env: ZORVIA_URL=]
      --token <TOKEN>      API token (prefer the environment variable) [env: ZORVIA_TOKEN]
      --insecure           Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
      --ca-cert <CA_CERT>  PEM file with the CA certificate that signed the server's certificate
  -v, --verbose            Enable verbose logging
  -o, --output <OUTPUT>    Output format (table, yaml, json) [default: table]
  -h, --help               Print help
```

### `zorvia inventory activity`

```text
Recent Tasks, Events and Alarms derived from Kubernetes Events

Usage: zorvia inventory activity [OPTIONS]

Options:
  -A, --all-namespaces       
      --target <TARGET>      
      --severity <SEVERITY>  
      --kind <KIND>          
  -v, --verbose              Enable verbose logging
  -l, --limit <LIMIT>        [default: 100]
  -o, --output <OUTPUT>      [default: table]
  -h, --help                 Print help
```
