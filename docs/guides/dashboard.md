---
title: The Dashboard and its charts
sidebar_position: 8
---

# The Dashboard and its charts

The Dashboard (`/app`) answers one question: is the fleet healthy, and is there room for more? This page explains each piece. Screenshots use made-up demo data against the console's mock API.

The headline at the top is the status in words: how many VMs are running, and how many need you (Failed, Unknown or Paused). With an empty fleet the page shows a **Get started** panel instead of the tiles.

## The tiles

![Dashboard tiles: a Virtual machines tile listing web-server as running and db-01 as stopped, tiles for memory and vCPU allocated, nodes and needs attention, and capacity bars for three nodes](../screenshots/guide-dashboard-fleet.jpg)

- **Virtual machines** shows up to six VMs with their size and state. Follow the link under them for the full list.
- **Memory allocated** and **vCPU allocated** show how much of the cluster's allocatable capacity is held. If the cluster returns no capacity data, they add up the VMs instead.
- **Nodes** counts nodes and says how many are not accepting VMs.
- **Needs attention** counts Failed, Unknown and Paused VMs and links to the worst one, with its last error when there is one.

## Capacity by node

The **Capacity** tile has one bar per node; switch between **Memory** and **CPU**. A bar at 90% or more is highlighted. The tile appears only when the cluster returns capacity data, which is the same data the Capacity page uses.

## Recent activity

When the audit log can be read and has entries, **What changed** lists the latest five, with a link to the event page. Below the tiles are shortcuts to disk images, snapshots, templates and capacity.

## CPU trend in the VM list

![The Virtual Machines list in table view: the running VM has a small CPU trend line next to its vCPU count](../screenshots/guide-vms-sparkline.jpg)

The VM list opens as cards. In the table view (the toggle at the right of the filter bar), each running VM shows a small line beside its vCPU count. It is that VM's recent CPU usage, so a busy VM stands out without opening it.

- Only running VMs get a line, and only the first 24 running VMs are fetched, to keep the page light on large fleets.
- CPU figures need the [guest agent](../GUEST_AGENT.md) or Prometheus. Without either there may be no line or a flat one.
- A VM that has just started has no line until it has some history. Refresh the page after a minute or two.
- If the metrics cannot be read, the line is left out and the rest of the row is unchanged.
