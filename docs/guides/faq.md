---
title: FAQ
sidebar_position: 5
---

# Frequently asked questions

Short answers, each taken from the docs and the code. For a symptom with a fix, see [Troubleshooting](troubleshooting.md).

## What it is

### Is Zorvia a hypervisor?

No. Zorvia is a control plane for [KubeVirt](https://kubevirt.io). It asks Kubernetes to run each VM, and KubeVirt starts it as a pod on one of your nodes. CDI imports the disk images. See [How Zorvia works](how-zorvia-works.md).

### Do I need Kubernetes?

Yes. Zorvia runs in a Kubernetes cluster that already has KubeVirt. It needs Kubernetes 1.33 or newer and a default StorageClass. CDI is optional, but golden images and disk upload need it.

If you have no cluster, `zorvia cloud create` builds one on AWS, Azure or Google Cloud and installs everything on it. That command has **not yet been run against a real cloud account**, so read [Create a cluster on a cloud](cloud-install.md) and use `--dry-run` first.

### What does it run on? Does it work on ARM?

The published image is `amd64` only. VMs need hardware virtualization on the nodes (on AWS that means bare-metal instance types).

### Is it free? What is the licence?

The source is available under the Zyvor Production Licence 2.0; read the `LICENSE` file in the repository for the terms. Support is a separate paid service contract and is not a software licence. See [Support scope](../SUPPORT_SCOPE.md).

## Installing and signing in

### Why does my browser say the connection is not private?

Zorvia serves HTTPS with a self-signed certificate until you give it your own. The warning is expected. Choose Advanced, then Proceed, or install your own certificate (`tls.existingSecret`). See [First sign-in](first-sign-in.md) and [TLS rotation](../TLS_ROTATION.md).

### Where is the admin password?

It is in the Secret `zorvia-auth`, created by `scripts/create-auth-secret.sh` or by the deploy script, which prints it once.

```bash
kubectl -n zorvia-system get secret zorvia-auth \
  -o jsonpath='{.data.admin-password}' | base64 -d; echo
```

Running `create-auth-secret.sh` again changes nothing. `ZORVIA_ROTATE_JWT=1` rotates the JWT secret, restarts the API and signs everyone out.

### Can I install it twice in one cluster?

Yes, with a different release name, namespace and NodePort for each. The ClusterRole and ClusterRoleBinding are cluster-wide and named after the release, so two installs with the same release name collide.

### Is the Helm chart published?

Not yet. Install from a checkout of the repository at the release tag you want. The image is public at `ghcr.io/zyvorai/zorvia`.

### Why does the pod say `ErrImageNeverPull`?

The chart's default image is `zorvia:local` with `pullPolicy: Never`, for lab builds. Set `image.repository=ghcr.io/zyvorai/zorvia`, `image.tag=<version>` and `image.pullPolicy=IfNotPresent`, or use `values-production.yaml`.

## Daily use

### Do I get signed out when Zorvia restarts?

No. A restart does not end sessions. A console sign-in lasts `ZORVIA_JWT_TTL_MINUTES` (default 60) and is renewed while you are active, up to `ZORVIA_JWT_MAX_SESSION_MINUTES` (default 24 hours). After that you see "Session expired" and sign in again. Details in [Administrator basics](admin-basics.md#how-long-a-sign-in-lasts).

### Does a snapshot include my data?

Only if the VM boots from a persistent volume. A container-disk VM has no persistent volume, so its snapshot holds the configuration only. Check `size_bytes` in the snapshot before relying on it. See [Snapshots, clones and resizing](snapshots-clone-resize.md).

### Can I run Windows VMs?

The Create VM wizard has a Windows option that hands the machine to Kryton, a separate Windows virtualization control plane (see [Kryton integration](../KRYTON_INTEGRATION.md)). Windows guests, including virtio drivers and the guest agent, are listed under "Not validated" in the [support matrix](../SUPPORT_MATRIX.md), so test them yourself before depending on them.

### Can I move VMs in from VMware?

There is a vCenter import built on h2kvm, which you supply yourself. It is Experimental and has not been run against a real vCenter. See [VM import](../VM_IMPORT.md) and [Feature maturity](../FEATURE_MATURITY.md).

### Does live migration work?

It is not validated on any hardware; the test lab has one node. Do not plan around it until you have tried it on yours. See the [support matrix](../SUPPORT_MATRIX.md).

### Why is my VM stuck in `Failed` or `Scheduling` on Ubuntu or Debian hosts?

On hosts with AppArmor, the VM's compute container can be blocked. The fix and its trade-off are in [Troubleshooting](troubleshooting.md).

## Operating it

### Where does Zorvia keep its data?

Users, API-token hashes, schedules and the audit trail live on a 1 Gi volume at `/data` by default, or in PostgreSQL when `ZORVIA_DATABASE_URL` is set. Back it up. Your VMs and their disks are in Kubernetes and KubeVirt, not in Zorvia's volume.

### Can I run more than one replica?

Yes, with PostgreSQL and leader election. One replica is the default. See [HA](../HA.md) and [PostgreSQL](../POSTGRES.md). No node-loss run has been recorded, so there is no recovery-time figure.

### Is there an API and a CLI?

Yes. The console, the CLI, Terraform and AI assistants all call the same REST API, so a role check applies the same way to each. See the [CLI reference](../reference/cli/index.md) and the [REST reference](../reference/rest-api.md). Creating users and API tokens is REST only: [Administering Zorvia](administer.md).

### Does Zorvia send data anywhere?

Not by default. A support bundle is built only when an administrator asks, can be previewed, and downloads locally; uploading is a separate, explicit step. It never contains credentials, Secret contents, tokens, cloud-init data or guest disks. See [Diagnostic privacy](../DIAGNOSTIC_PRIVACY.md).

### How do I make it safe for production?

Follow [Security hardening](security-hardening.md) and the checklist in [Administrator basics](admin-basics.md).

## Storage

### What is Atlas, and do I need it?

Atlas is an optional separate storage control plane. If you do not set `ATLAS_URL`, the Storage page just says Atlas is not configured. See [Storage with Atlas](storage-atlas.md).

### Why does an Atlas volume say "pending" when its PVC is bound?

Atlas marks a new volume pending and never checks the claim again. Zorvia shows a "PVC bound" badge next to it when the cluster reports the claim as Bound.
