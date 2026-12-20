---
title: zorvia cloud
sidebar_position: 35
---

# `zorvia cloud`

Build a cluster on AWS, Azure or Google Cloud and run Zorvia on it

## `zorvia cloud`

```text
Build a cluster on AWS, Azure or Google Cloud and run Zorvia on it

Usage: zorvia cloud [OPTIONS] <COMMAND>

Commands:
  create      Create a cluster on AWS, Azure or Google Cloud, install KubeVirt, CDI and Zorvia, and print the console address
  delete      Delete a cluster made by `cloud create`: every VM and volume in it, then the cluster and network
  status      Show nodes, KubeVirt, CDI, Zorvia and VMs of a cluster
  kubeconfig  Print the path of a cluster's kubeconfig
  list        List the clusters made from this machine
  help        Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia cloud create`

```text
Create a cluster on AWS, Azure or Google Cloud, install KubeVirt, CDI and Zorvia, and print the console address

Uses the credentials you already have for the cloud (aws configure, az login, gcloud auth) and needs terraform (or tofu), kubectl and helm, plus the cloud's CLI. Creates billable resources.

Usage: zorvia cloud create [OPTIONS] --provider <PROVIDER> <NAME>

Arguments:
  <NAME>
          Cluster name (3-24 characters: lowercase letters, digits, '-')

Options:
      --provider <PROVIDER>
          Cloud: aws, azure or gcp

      --region <REGION>
          Region (default: us-east-1, eastus or us-central1)

      --zone <ZONE>
          Google Cloud zone (default: <region>-a)

      --project <PROJECT>
          Google Cloud project ID (required for gcp)

  -v, --verbose
          Enable verbose logging

      --subscription <SUBSCRIPTION>
          Azure subscription ID (required for azure; or set AZURE_SUBSCRIPTION_ID)

      --node-type <NODE_TYPE>
          Worker type (default: c5.metal on aws, Standard_D8s_v5 on azure, n2-standard-8 on gcp)

      --nodes <NODES>
          Number of worker nodes
          
          [default: 1]

      --kubernetes-version <KUBERNETES_VERSION>
          Kubernetes version (default: the cloud's default)

      --chart <CHART>
          Helm chart: a directory or oci:// reference (default: charts/zorvia in the current directory)

      --image-tag <IMAGE_TAG>
          Zorvia image tag (default: this binary's version)

      --allow-cidr <ALLOW_CIDR>
          Allow only this source range to reach the console (repeatable, for example 203.0.113.0/24)

      --dry-run
          Show the steps without running anything or creating files

      --yes
          Do not ask for confirmation

  -h, --help
          Print help (see a summary with '-h')
```

### `zorvia cloud delete`

```text
Delete a cluster made by `cloud create`: every VM and volume in it, then the cluster and network

Usage: zorvia cloud delete [OPTIONS] <NAME>

Arguments:
  <NAME>  

Options:
      --dry-run  Show the steps without running anything
      --yes      Do not ask for confirmation
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia cloud status`

```text
Show nodes, KubeVirt, CDI, Zorvia and VMs of a cluster

Usage: zorvia cloud status [OPTIONS] <NAME>

Arguments:
  <NAME>  

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia cloud kubeconfig`

```text
Print the path of a cluster's kubeconfig

Usage: zorvia cloud kubeconfig [OPTIONS] <NAME>

Arguments:
  <NAME>  

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```

### `zorvia cloud list`

```text
List the clusters made from this machine

Usage: zorvia cloud list [OPTIONS]

Options:
  -v, --verbose  Enable verbose logging
  -h, --help     Print help
```
