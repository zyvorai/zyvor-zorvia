---
title: Create a cluster on a cloud
sidebar_position: 2
---

# Create a cluster on a cloud

`zorvia cloud create` builds a Kubernetes cluster on AWS, Azure or Google Cloud, installs KubeVirt, CDI and Zorvia on it, and prints the console address. `zorvia cloud delete` removes all of it again. It is Zorvia's version of an installer that makes the machines and the cluster for you.

:::caution Not yet run against a real cloud
The Terraform for the three clouds passes `tofu validate`, the plan and the step runner are unit-tested, and a full create and delete was run against stand-in tools. **No cluster has been created on a real AWS, Azure or Google Cloud account yet.** Expect to fix small things on the first real run, and start with a throwaway account or project. This page says what is known and what is not.
:::

## What it creates

| | AWS | Azure | Google Cloud |
|---|---|---|---|
| Cluster | EKS | AKS | GKE (one zone) |
| Network | New VPC, two subnets, one NAT gateway | AKS-managed | The project's `default` network (it must exist) |
| Worker nodes | `c5.metal` (bare metal) | `Standard_D8s_v5` | `n2-standard-8`, nested virtualization on |
| Storage | `gp3` made the default class | Cluster default | Cluster default |
| Console | A load balancer in front of the Zorvia pod | same | same |

VMs need hardware virtualization. AWS provides it on bare-metal instance types; on Azure and Google Cloud the nodes use nested virtualization. Change the type with `--node-type`, and read the cloud's own list of types that allow it before you pick another.

Then it installs KubeVirt v1.10.0 and CDI v1.67.0 (pinned, the versions Zorvia is run against) and the Zorvia Helm chart with the published image and `labMode=false`.

**Cost.** Bare-metal and 8-vCPU nodes, a NAT gateway and a load balancer are billed by the hour while the cluster exists. Run `zorvia cloud delete` when you are done.

## Before you start

You need on your PATH:

- `terraform` (or `tofu`), `kubectl` and `helm`
- the cloud's CLI: `aws`, `az` or `gcloud` (it is used to fetch the cluster's credentials)
- credentials for that cloud, set up the way the cloud's own tools expect (`aws configure` or `AWS_PROFILE`, `az login`, `gcloud auth application-default login`). Zorvia does not read, copy or store them.
- on Google Cloud, `gke-gcloud-auth-plugin`, which `kubectl` needs for GKE
- a checkout of this repository: the chart is not published to a registry yet, so the command takes it from `charts/zorvia` (run from the checkout root, or pass `--chart <path>`)

## Create

Look first. `--dry-run` prints every step and creates nothing:

```bash
zorvia cloud create demo --provider aws --dry-run
```

Then create. Give `--allow-cidr` so only your network can reach the console:

```bash
zorvia cloud create demo --provider aws --region us-east-1 --nodes 1 \
  --allow-cidr 203.0.113.0/24
```

Per cloud:

```bash
zorvia cloud create demo --provider azure --subscription <subscription-id> --region eastus
zorvia cloud create demo --provider gcp --project <project-id> --region us-central1 --zone us-central1-a
```

It asks you to type the cluster name before it creates anything (`--yes` skips the question). Expect it to take a while: most of the time is the cloud building the cluster and nodes. The real duration has not been measured here. At the end it prints the admin password **once** and the console address:

```text
  admin user:     admin
  admin password: ...
  Console: https://<address>
```

The certificate is self-signed, so the browser warns once; see [First sign-in](first-sign-in.md).

Without `--allow-cidr` the load balancer accepts connections from anywhere. HTTPS, sign-in and lockouts still apply, but restrict it if you can.

If a step fails, fix the cause and run the same command again. Every step can be repeated, and an existing admin Secret is kept, not replaced.

## Use it

```bash
zorvia cloud list                    # clusters made from this machine
zorvia cloud status demo             # nodes, KubeVirt, CDI, Zorvia and VMs
export KUBECONFIG=$(zorvia cloud kubeconfig demo)
```

The cluster's files (Terraform, its local state and the kubeconfig) are in `~/.zorvia/clouds/<name>/` (or under `$ZORVIA_HOME`). **Keep that directory.** The Terraform state is local: lose it and Terraform no longer knows what to delete, and the cloud keeps billing you.

## Delete

```bash
zorvia cloud delete demo --dry-run   # see the steps
zorvia cloud delete demo
```

Delete first removes Zorvia and its load balancer, every VM and every volume in the cluster, and only then destroys the cluster and network. That order matters: a load balancer or disk created by the cluster is not in Terraform's state and would stay behind and keep billing. **Everything in the cluster is deleted and cannot be recovered.** The cleanup steps are best effort; if they cannot reach the cluster, the destroy still runs, so check the cloud console for leftover disks and load balancers afterwards.

## Limits

- Not tested on a real cloud (above).
- Single-zone on Google Cloud, two availability zones for the AWS network, and no node autoscaling.
- VMs exposed with NodePort (SSH, VNC) need the cloud's firewall or security group opened to those ports yourself; `zorvia cloud` does not open them.
- Terraform state is local, not in a remote backend.
- The Zorvia chart must come from a repository checkout until it is published.
- Upgrades of the cluster or of Zorvia are not part of this command: use the cloud's tools and [Upgrade](../UPGRADE.md).
