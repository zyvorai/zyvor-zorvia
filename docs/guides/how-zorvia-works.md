---
title: How Zorvia works
sidebar_position: 5
---

# How Zorvia works

Three pictures: what runs where, what happens when you click a button, and which states a VM moves through.

## What runs where

![Zorvia architecture: clients reach one Zorvia pod; Zorvia talks to the Kubernetes API, KubeVirt and CDI in your cluster, keeps state on a volume or in PostgreSQL, and can send backups to an S3 store](../diagrams/architecture.svg)

- Zorvia is one pod with one port. The console, the REST API, the WebSocket proxies for VNC, serial and SSH, and the background jobs all run in it.
- Zorvia does not run VMs itself. It asks Kubernetes, and KubeVirt starts each VM as a pod on one of your nodes. CDI imports the disk images.
- State (users, tokens, audit trail, schedules) lives on one volume by default. With PostgreSQL configured, two replicas can run: see [HA](../HA.md) and [PostgreSQL](../POSTGRES.md).
- Backups to an object store are optional: see [Off-cluster backup](../OFFCLUSTER_BACKUP.md).

## What happens when you click Start

![Seven steps from the Start button to a running VM: console request, token check, role check, audit entry, Kubernetes patch, KubeVirt creates the VM pod, console shows the new state](../diagrams/request-flow.svg)

The CLI, Terraform and MCP assistants take the same path from step 2, because they call the same API. A VM action that the console refuses is refused for them too.

## VM states

![The states a VM moves through: Stopped, Starting, Running, Paused, Stopping and Failed](../diagrams/vm-states.svg)

These are the states shown on the Dashboard, the VM list and the VM page. [Connect to a VM and control its power](connect-and-power.md) lists the buttons that cause each change.
