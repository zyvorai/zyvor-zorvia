// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { CapacityOverview } from '../api/capacity'

export interface NodeUsageRow {
  name: string
  cpuPct: number
  memPct: number
  cpuUsed: number
  cpuTotal: number
  memUsedGib: number
  memTotalGib: number
  vmCount: number
  unschedulable: boolean
}

const pct = (used: number, total: number) => (total > 0 ? Math.min(100, Math.max(0, Math.round((used / total) * 100))) : 0)

/** One row per node for the capacity chart: percent of allocatable used, by name. */
export function nodeUsageRows(o: Pick<CapacityOverview, 'nodes'> | null | undefined): NodeUsageRow[] {
  return (o?.nodes ?? [])
    .map((n) => ({
      name: n.name,
      cpuPct: pct(n.used_cpu, n.allocatable_cpu),
      memPct: pct(n.used_memory_gib, n.allocatable_memory_gib),
      cpuUsed: n.used_cpu,
      cpuTotal: n.allocatable_cpu,
      memUsedGib: n.used_memory_gib,
      memTotalGib: n.allocatable_memory_gib,
      vmCount: n.vm_count,
      unschedulable: n.unschedulable,
    }))
    .sort((a, b) => a.name.localeCompare(b.name))
}

/** The busiest resource on the busiest node, for a one-line text summary next to the chart. */
export function busiestNode(rows: NodeUsageRow[]): { name: string; resource: 'CPU' | 'memory'; pct: number } | null {
  let best: { name: string; resource: 'CPU' | 'memory'; pct: number } | null = null
  for (const r of rows) {
    for (const [resource, p] of [['CPU', r.cpuPct], ['memory', r.memPct]] as const) {
      if (!best || p > best.pct) best = { name: r.name, resource, pct: p }
    }
  }
  return best
}
