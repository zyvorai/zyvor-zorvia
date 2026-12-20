---
title: The Dashboard and its charts
sidebar_position: 8
---

# The Dashboard and its charts

The Dashboard (`/app`) answers one question: is the fleet healthy, and is there room for more? This page explains each piece. Screenshots are from a real install with two VMs, one running and one stopped.

## Fleet health

![The Fleet health card: a donut with 2 VMs, a bar split into 1 running and 1 stopped, and the Not running list showing db-01](../screenshots/guide-dashboard-fleet.jpg)

- The donut and the bar below it show the same counts: one slice per VM state. The number in the middle is the total.
- Hover a slice to see its state and count.
- **Not running** (right) lists every VM that is not in the Running state, with its state. If all VMs run, it says so.
- The four tiles above the card count all VMs, running VMs, VMs that need attention (Failed, Paused or Unknown) and the memory given to VMs.

## Node capacity

The **Node capacity** card shows, for each node, how much of its allocatable CPU and memory the VMs on it hold, as a percentage. A line of text under the title names the busiest node and resource. Hover a bar for the exact figures, for example cores used of cores available.

The card appears only when the cluster returns capacity data. It uses the same data as the Capacity page. With several nodes you get one pair of bars per node, so an uneven spread is easy to see.

## Where the capacity goes

Two lists at the foot of the page show the five VMs holding the most memory and the most vCPUs. Click a name to open the VM.

## CPU trend in the VM list

![The Virtual Machines list: the running VM has a small CPU trend line next to its vCPU count](../screenshots/guide-vms-sparkline.jpg)

In the VM list, each running VM shows a small line beside its vCPU count. It is that VM's recent CPU usage, so a busy VM stands out without opening it.

- Only running VMs get a line, and only the first 24 running VMs are fetched, to keep the page light on large fleets.
- A flat line means the VM is idle, or it reports no CPU figures. Without the [guest agent](../GUEST_AGENT.md) the platform can report only what Kubernetes sees, so an idle line is common on a new VM.
- A VM that has just started has no line until it has some history. Refresh the page after a minute or two.
- If the metrics cannot be read, the line is left out and the rest of the row is unchanged.
