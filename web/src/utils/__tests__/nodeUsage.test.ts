// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { busiestNode, nodeUsageRows } from '../nodeUsage'

const node = (name: string, cpu: [number, number], mem: [number, number]) => ({
  name,
  used_cpu: cpu[0],
  allocatable_cpu: cpu[1],
  used_memory_gib: mem[0],
  allocatable_memory_gib: mem[1],
  vm_count: 2,
  unschedulable: false,
})

describe('node usage rows', () => {
  it('turns used and allocatable into percentages, sorted by name', () => {
    const rows = nodeUsageRows({ nodes: [node('b', [2, 8], [8, 16]), node('a', [6, 8], [4, 16])] })
    expect(rows.map((r) => r.name)).toEqual(['a', 'b'])
    expect(rows[0]).toMatchObject({ cpuPct: 75, memPct: 25 })
    expect(rows[1]).toMatchObject({ cpuPct: 25, memPct: 50 })
  })

  it('clamps overcommit to 100 and guards a zero-capacity node', () => {
    const rows = nodeUsageRows({ nodes: [node('x', [12, 8], [1, 0])] })
    expect(rows[0]).toMatchObject({ cpuPct: 100, memPct: 0 })
  })

  it('handles no data', () => {
    expect(nodeUsageRows(null)).toEqual([])
    expect(nodeUsageRows({ nodes: [] })).toEqual([])
    expect(busiestNode([])).toBeNull()
  })

  it('finds the busiest resource across nodes', () => {
    const rows = nodeUsageRows({ nodes: [node('a', [6, 8], [4, 16]), node('b', [2, 8], [15, 16])] })
    expect(busiestNode(rows)).toEqual({ name: 'b', resource: 'memory', pct: 94 })
  })
})
