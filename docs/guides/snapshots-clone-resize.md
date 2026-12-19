---
title: Snapshots, clones and resizing
sidebar_position: 7
---

# Snapshots, clones and resizing

Run against an Ubuntu 22.04 container-disk VM through the REST API on a real install. `$B` and `$TOKEN` are as in [Connect to a VM and control its power](connect-and-power.md).

## Snapshots

Create:

```bash
curl -sk -X POST $B/api/vms/web1/snapshots -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{"name":"before-change","description":"before upgrade"}'
```

The response (HTTP 201) has `"id":"web1-before-change"`. **The snapshot's id is the VM name, a dash, and the name you gave.** Use that id for revert and delete.

List with `GET /api/vms/web1/snapshots`.


![The Snapshots tab with Create Snapshot](../screenshots/guide-vm-snapshots.jpg)

### What a snapshot of this kind contains

For the container-disk VM tested here, the snapshot reported `"size_bytes":0` and type `Disk`. A container-disk VM has no persistent volume, so there is no disk data to capture; the snapshot holds the VM configuration only. Snapshots are only meaningful for data when the VM boots from a persistent volume. Check `size_bytes` before relying on a snapshot.

### Revert

```bash
curl -sk -X POST $B/api/vms/web1/snapshots/web1-before-change/revert -H "Authorization: Bearer $TOKEN"
```

The VM must be stopped first. On a running VM the call fails with HTTP 409 `VM_RUNNING` and the message "the VM is running. Stop it first and retry". Stop the VM, revert, then start it. A revert of a stopped VM was not exercised in this test.

### Delete

```bash
curl -sk -X DELETE $B/api/vms/web1/snapshots/web1-before-change -H "Authorization: Bearer $TOKEN"
```

Using only the short name (`before-change`) returns HTTP 404 `NOT_FOUND`. Use the full id.

## Clone

```bash
curl -sk -X POST $B/api/vms/web1/clone -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{"target_name":"web1-copy"}'
```

HTTP 200 with `"clone_mode":"cdi"`. The message says the clone starts once its CDI DataVolumes succeed. Right after the call the new VM listed as `starting`. Cloning needs CDI installed in the cluster. The clone copies the live disk state; the `include_snapshots` field is accepted but currently has no effect.

## Resize CPU and memory while running (hotplug)

```bash
curl -sk -X POST $B/api/vms/web1/hotplug/cpu    -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' -d '{"count":3}'
curl -sk -X POST $B/api/vms/web1/hotplug/memory -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' -d '{"size_mb":1024}'
```

Observed behaviour:

The console's Hotplug tab labels the CPU field **Target vCPU count** and the memory field **Add memory (MB)**:

![The Hotplug tab: target vCPU count and add-memory fields](../screenshots/guide-vm-hotplug.jpg)

- **Memory:** `size_mb` is the amount to **add**, not the new total. Asking for 3072 on a 2048 MB VM was treated as a request for 5 GiB and rejected with HTTP 409 `HOTPLUG_LIMIT_EXCEEDED` ("requested 5Gi exceeds maxGuest=4Gi"). The ceiling here was 4 GiB for a 2 GiB VM.
- **CPU:** a request with `count` 3 on a 2-vCPU VM returned HTTP 202 and the VM then listed 4 vCPUs, with `hotplug_converged` still `false` in the response. The test did not check the CPU count inside the guest, so confirm it there before relying on it.
- The VM's IP changed after the CPU change, consistent with the instance being moved. Do not depend on the pod IP.

## Add an exposed port to a running VM

```bash
curl -sk -X POST $B/api/vms/web1/port-forwards -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{"guest_port":8080,"host_port":30080,"protocol":"tcp"}'
```

The body requires **both** `guest_port` and `host_port`. Sending only `guest_port` returns HTTP 422 `missing field host_port`. This request with both fields was not run in this test.
