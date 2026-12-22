---
title: Storage with Atlas
sidebar_position: 8
---

# Storage with Atlas

Atlas is an optional storage control plane that Zorvia can show and drive from the **Storage** page. This guide is the task view: connect it, create a volume, expand it, and fix a volume whose claim is missing. The full architecture and every route are in [Zorvia + Atlas integration](../ATLAS_INTEGRATION.md).

Everything here was run on a dev cluster with Atlas and Rook-Ceph, through the console.

## Before you start

| You need | Why |
|---|---|
| `ATLAS_URL` and an Atlas token in the `zorvia-atlas` Secret | Without them the Atlas sections on the Storage page say "not configured". See [Connecting a cluster](../ATLAS_INTEGRATION.md#connecting-a-cluster). |
| `ATLAS_TENANT_ID` | Zorvia needs a tenant to create a volume. Without one, Create volume fails with a missing-tenant error. Set it once with `ATLAS_TENANT_ID=<tenant> ./deploy/remote-deploy.sh ...`; later redeploys keep it. |
| A StorageClass with the name Atlas gives its volumes | Atlas creates each volume as a PVC in the `default` namespace with the class named on the volume (`zyvor-rbd-prod` on the dev cluster). If that class does not exist, the PVC stays `Pending` forever. |
| The `StorageAdmin` role in Zorvia | Create, Expand, Repair and Delete need it. Reading the page does not. |

The Atlas token has its own role, separate from yours in Zorvia. An `operator` token can create and expand volumes. It cannot delete volumes or cordon a backend; Atlas answers `action requires a higher role (FORBIDDEN)` and Zorvia shows that message. Mint an `admin` token only if Zorvia should be allowed to delete.

## Create a volume

1. Open **Storage** and scroll to the **Atlas** card.
2. Under **Volumes**, fill in a name and a size in GiB. The VM field is optional.
3. Select **Create volume**.

A **volume.create** job appears under **Recent jobs** and moves to `succeeded`. The new volume shows in the list with the state Atlas reports.

## Expand a volume

Type the new total size (it must be larger than the current size) and select **Expand**. A **volume.expand** job runs. Atlas resizes the claim and the underlying image.

A claim's reported capacity does not change until a pod mounts it, because the filesystem is resized at mount time. Atlas and the image show the new size at once; `kubectl get pvc` shows the old capacity until then.

## Why a volume says "pending"

Atlas marks a new volume `pending` and does not check the claim again afterwards. A volume can therefore read `pending` while its claim is already bound.

Zorvia looks at the claim itself. When Atlas says a volume is not `available` and the cluster reports its PVC as `Bound`, a green **PVC bound** badge appears next to the state. The state in Atlas is unchanged; the badge shows what the cluster says. The same view is available as `GET /api/v1/atlas/volumes/pvc-status`, which lists the claim phase (`Bound`, `Pending`, `Lost`, `missing` or `Unknown`) for each such volume.

## Repair a missing claim

A volume can exist in Atlas while its PVC is gone, for example after the claim was deleted by hand. A volume with a PVC name that Atlas does not call `available` has a **Repair** button.

Repair rebuilds the claim from Atlas's own record: the same name, namespace, size and StorageClass, `ReadWriteOnce`. It is safe to press twice. If the claim already exists, nothing changes and the toast says so. A claim it creates carries the label `app.kubernetes.io/managed-by=zorvia-repair` and the annotation `zorvia.zyvor.dev/atlas-volume-id`, and the action is written to the audit log.

If the repaired claim stays `Pending`, the StorageClass in the volume's record does not exist on the cluster. Create it, and the claim binds. Repair does not create StorageClasses.

## Job errors

A failed job shows a short summary. Select **Show details** for the full text Atlas returned, and **Hide details** to fold it away.

## What this guide does not cover

- Deleting volumes and cordoning backends: they work, but need an Atlas token with a higher role than `operator`.
- Whether Atlas drives real Ceph: that depends on the Atlas deployment, not on Zorvia. A lab Atlas can run a simulated driver, where volumes and inventory are invented. Check Atlas's own driver mode before trusting its capacity numbers.
