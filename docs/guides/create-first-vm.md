---
title: Create your first VM
sidebar_position: 3
---

# Create your first VM

The console wizard has three steps: **Basics**, **Resources**, **Review**.

1. Open **Virtual Machines** and choose **Create VM** (or go to `/app/create`).
2. **Basics:** type a name, pick **Linux**, then choose an image, for example *Ubuntu 22.04 LTS (containerdisk)*.
3. Under the image list, tick the access options you want:
   - **Expose SSH** creates a NodePort Service to guest port 22. It is **on by default**; untick it if you do not want the guest reachable from outside the cluster.
   - **Expose VNC** forwards to a VNC server *inside* the guest. Stock cloud images do not run one, so leave it off unless you installed one. For a screen, use the console instead (below).
4. **Resources:** the default is 2 vCPU and 2048 MB. 
5. **Review** shows name, image, resources, root disk and networking. Choose **Create Virtual Machine**.

The VM is created in the `default` namespace and starts booting. In testing, Ubuntu 22.04 reached Running in about 3 minutes on a loaded single node.

## Disk behaviour you must know

Container-disk images show **Root disk: Image size (not persistent)**. Data on that disk is lost when the VM stops or restarts. For data that must survive, boot from an existing volume or DataVolume.

## Open the console

Open the VM, then **Console**. Use the **VNC** tab for the graphical view (it connects through Zorvia and does not need an exposed port); **Terminal** and **SSH** are the other tabs. A green **Connected** indicator means the session is live.

## If an expose fails

Zorvia reports a port that could not be exposed instead of showing plain success: the wizard shows a warning toast naming the failure (for example, missing permission to create Services). Fix the cause and add the port again from the VM.

## If the VM never starts

On hosts that run AppArmor in front of containerd, KubeVirt's compute container can be blocked and the VM instance fails to schedule or stays `Failed`. See [Troubleshooting](troubleshooting.md).
