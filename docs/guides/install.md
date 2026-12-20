---
title: Installation guide
sidebar_position: 1
---

# Installation guide

This page installs Zorvia into an existing Kubernetes cluster with Helm. Every step below was run on a fresh namespace against the `v0.9.0` chart and the public image `ghcr.io/zyvorai/zorvia`.

Here is what you are installing and what it talks to:

![Zorvia architecture: clients reach one Zorvia pod; Zorvia talks to the Kubernetes API, KubeVirt and CDI in your cluster, keeps state on a volume or in PostgreSQL, and can send backups to an S3 or Azure store](../diagrams/architecture.svg)

The chart installs the one Zorvia pod and its volume. KubeVirt, CDI, PostgreSQL and the backup store are yours to provide. More on [How Zorvia works](how-zorvia-works.md).

## Before you start

| Requirement | Detail |
|---|---|
| Kubernetes | 1.33 or newer (see [Upgrade](../UPGRADE.md)). The tested cluster ran k3s v1.36. |
| KubeVirt | Installed and working. CDI is optional (golden images, disk upload). |
| Storage | A default `StorageClass`. Zorvia keeps users, sessions and the audit trail on a 1 Gi volume. |
| Tools | `kubectl`, `helm` 3, `openssl`, and a checkout of the repository at the release tag you want. |
| CPU architecture | The published image is `amd64` only. |

The chart is not yet published to a chart registry, so you install from the repository checkout:

```bash
git clone --branch v0.9.0 https://github.com/zyvorai/zyvor-zorvia.git
cd zyvor-zorvia
```

## 1. Create the credentials Secret

```bash
kubectl create namespace zorvia-system
ZORVIA_NAMESPACE=zorvia-system ./scripts/create-auth-secret.sh
```

The script prints the admin password once. The same value is stored in the Secret `zorvia-auth`.

:::caution
Running the script again **overwrites** the Secret and generates a new password. If you are locked out, read the current value instead (see [First sign-in](first-sign-in.md)).
:::

## 2. Install the chart

```bash
helm upgrade --install zorvia charts/zorvia -n zorvia-system \
  --set auth.existingSecret=zorvia-auth \
  --set image.repository=ghcr.io/zyvorai/zorvia \
  --set image.tag=0.9.0 \
  --set image.pullPolicy=IfNotPresent \
  --set labMode=false \
  --set service.type=NodePort --set service.nodePort=30152
kubectl -n zorvia-system rollout status deploy/zorvia
```

Notes from the tested install:

- **`labMode` defaults to `true`.** Lab mode accepts known default passwords and a shared API key. Always set `labMode=false` outside a throwaway lab. With it off, the default `admin`/`admin` login is refused (HTTP 401).
- The chart's default image settings (`pullPolicy: Never`, local image name) only work if you built the image on the node. Set the repository, tag and pull policy as shown.
- Resource names follow the release name (`<release>-zorvia`, or just `<release>` when it already contains "zorvia"). Two installs in one cluster need different release names, namespaces and NodePorts, because the ClusterRole and ClusterRoleBinding are cluster-wide.
- First start took 65 to 98 seconds on a loaded single node.

## 3. Check it

```bash
curl -sk https://<node-ip>:30152/api/v1/health
```

A healthy install answers HTTP 200. Then open `https://<node-ip>:30152`. The browser first shows a full-page certificate warning, because Zorvia makes its own certificate; that is expected, and [First sign-in](first-sign-in.md#the-certificate-warning) shows the two clicks to continue and how to remove it. Then continue with [First sign-in](first-sign-in.md). Once you have VMs, [The Dashboard and its charts](dashboard.md) explains what you see.

## Reaching the console without a NodePort

If you do not set a NodePort, port-forward instead:

```bash
kubectl -n zorvia-system port-forward svc/zorvia 8443:443
```

For Ingress, Gateway API HTTPRoute and OpenShift Route values, see the chart's `values-production.yaml` and `values-openshift.yaml`, and [Adopt an existing KubeVirt cluster](../adopt-existing-kubevirt-cluster.md).

## Uninstall

```bash
helm uninstall zorvia -n zorvia-system
```

`helm uninstall` removes the Deployment, Service and RBAC (about 6 seconds in testing) but **leaves the data volume and the `zorvia-auth` Secret**. This is deliberate: it keeps your users and audit trail. To remove everything:

```bash
kubectl delete namespace zorvia-system
```

Deleting the namespace deletes the data volume; the storage provisioner then removes the volume itself within about a minute. VMs you created live in their own namespaces and are not removed by either command.
