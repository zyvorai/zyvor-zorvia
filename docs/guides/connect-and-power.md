---
title: Connect to a VM and control its power
sidebar_position: 6
---

# Connect to a VM and control its power

Everything on this page was run against a real install: an Ubuntu 22.04 container-disk VM with SSH exposed, driven through the REST API. The same actions exist as buttons on the VM page and as `zorvia vm ...` commands (see the [CLI reference](../reference/cli/vm.md)); this page shows the API calls because those are what was exercised. In the examples, `$B` is your base address (for example `https://<node-ip>:30152`) and `$TOKEN` a token from [Authentication](../reference/rest-api.md#authentication).

## Connect with SSH

1. Create the VM with **Expose SSH** ticked (the default in the wizard) and give it your public key. Through the API:

   ```bash
   curl -sk -X POST $B/api/vms -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' -d '{
     "name":"web1","image":"quay.io/containerdisks/ubuntu:22.04","cpus":2,"memory":2048,
     "guest_os":"linux","expose_ssh":true,
     "cloud_init":{"username":"ubuntu","ssh_authorized_keys":["ssh-ed25519 AAAA... you@laptop"]}}'
   ```

   The response (HTTP 201) lists `port_forwards` with the `host_port` Zorvia opened.

2. Wait until the VM is running. A fresh Ubuntu container disk took about 95 seconds to reach `Running` on a loaded single node.
3. Connect from your own machine with the key, no password:

   ```bash
   ssh -i ~/.ssh/id_ed25519 -p <host_port> ubuntu@<node-ip>
   ```

   The first attempt right after `Running` was refused ("Connection refused") because the guest was still booting; the second, 15 seconds later, logged in. If you get a refusal, wait and retry.

The exposed port is a Kubernetes NodePort Service named `<vm>-p22-tcp`. Anyone who can reach the node address can reach that port, so use key-only login and untick **Expose SSH** for VMs that should stay private.

:::note
The console's **Terminal**, **SSH** and **VNC** tabs reach the guest through Zorvia and need no exposed port. See [Create your first VM](create-first-vm.md).
:::

## Power actions

All of these return HTTP 204 with an empty body.

| Action | Call | What happens |
|---|---|---|
| Pause | `POST /api/vms/{name}/pause` | The guest is frozen. The instance keeps phase `Running`; its `Paused` condition becomes `True`. |
| Resume | `POST /api/vms/{name}/resume` | The `Paused` condition clears. |
| Restart | `POST /api/vms/{name}/restart` | A new instance is scheduled and was running again after about 15 seconds. |
| Stop | `POST /api/vms/{name}/stop` | The instance is removed and the VM shows `Stopped`. |
| Start | `POST /api/vms/{name}/start` | Running again after about 10 seconds. |

Things to know:

- **The IP changes.** The VM's address was different after a restart (`10.42.0.5` before, `10.42.0.6` after). Use the exposed NodePort or the VM name, not the pod IP.
- **Container-disk VMs lose their data** on stop and restart, because their root disk is not persistent (see [Create your first VM](create-first-vm.md)).
- A paused VM still shows as running in lists. Check the pause state on the VM page, or read the `Paused` condition.

## Delete a VM

```bash
curl -sk -X DELETE $B/api/vms/web1 -H "Authorization: Bearer $TOKEN"
```

The call returns 204 immediately, but removing the VM took **one to two minutes** because the instance and its pod terminate gracefully. The exposed-port Service was removed with the VM.

:::note
Deleting a VM also removes its **config-only snapshots** (snapshots that captured no disk data, such as those of container-disk VMs), because there is nothing to restore without the VM. Snapshots that hold disk data are **kept** so you can still restore them, and the delete response carries the header `X-Zorvia-Snapshots-Kept: <n>` when any were left. To remove those too, delete with `?delete_snapshots=true`:

```bash
curl -sk -X DELETE "$B/api/vms/web1?delete_snapshots=true" -H "Authorization: Bearer $TOKEN"
```

Releases before this change left every snapshot behind; list leftovers with `kubectl get vmsnapshot` in the VM's namespace. See [Snapshots, clones and resizing](snapshots-clone-resize.md).
:::
