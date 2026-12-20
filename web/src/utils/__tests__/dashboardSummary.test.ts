// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import type { VM } from '../../api/vm'
import type { AuditLog } from '../../api/audit'
import type { NodeUsageRow } from '../nodeUsage'
import { countWord, fleetTotals, headline, needsAttention, pctOf, recentActivity, subline } from '../dashboardSummary'

const vm = (name: string, state: VM['state']): VM => ({ name, state, cpus: 1, memory: 1024, image: 'x' })
const row = (name: string, cpuUsed: number, cpuTotal: number, memUsedGib: number, memTotalGib: number, unschedulable = false): NodeUsageRow => ({
  name, cpuPct: 0, memPct: 0, cpuUsed, cpuTotal, memUsedGib, memTotalGib, vmCount: 0, unschedulable,
})
const log = (id: string, timestamp: string, over: Partial<AuditLog> = {}): AuditLog => ({
  id, timestamp, user: 'admin', action: 'vm_start', resource_type: 'vm', resource_name: 'web-1', status: 'success', ...over,
})

describe('headline', () => {
  it('states how many run and how many need the person', () => {
    const vms = [vm('a', 'running'), vm('b', 'running'), vm('c', 'running'), vm('d', 'running'), vm('e', 'paused'), vm('f', 'stopped')]
    expect(headline(vms)).toEqual({ lead: 'Four running.', rest: 'One needs you.' })
    expect(headline([vm('a', 'running'), vm('b', 'failed'), vm('c', 'paused')]).rest).toBe('Two need you.')
  })
  it('says nothing about attention when all is well, and handles empty and idle fleets', () => {
    expect(headline([vm('a', 'running'), vm('b', 'stopped')])).toEqual({ lead: 'One running.', rest: '' })
    expect(headline([vm('a', 'stopped')]).lead).toBe('Nothing is running.')
    expect(headline([]).lead).toBe('Your fleet is empty.')
  })
  it('uses digits past ten', () => {
    expect(countWord(7)).toBe('Seven')
    expect(countWord(12)).toBe('12')
  })
})

describe('needsAttention and subline', () => {
  it('lists failed before unknown before paused, and ignores stopped', () => {
    const list = needsAttention([vm('p', 'paused'), vm('s', 'stopped'), vm('f', 'failed'), vm('u', 'unknown')])
    expect(list.map((v) => v.name)).toEqual(['f', 'u', 'p'])
  })
  it('names the VM and node counts', () => {
    expect(subline([vm('a', 'running'), vm('b', 'running')], 3)).toBe('Two virtual machines across three nodes. Your private cloud, at a glance.')
    expect(subline([vm('a', 'running')], 0)).toBe('One virtual machine. Your private cloud, at a glance.')
  })
})

describe('fleetTotals', () => {
  it('sums nodes and counts cordoned ones', () => {
    const t = fleetTotals([row('a', 2, 4, 8, 32), row('b', 3, 4, 12, 32, true)])!
    expect(t).toMatchObject({ cpuUsed: 5, cpuTotal: 8, memUsedGib: 20, memTotalGib: 64, nodes: 2, cordoned: 1 })
    expect(fleetTotals([])).toBeNull()
    expect(pctOf(20, 64)).toBe(31)
    expect(pctOf(1, 0)).toBe(0)
  })
})

describe('recentActivity', () => {
  it('shows the newest first, as sentences, capped', () => {
    const items = recentActivity(
      [log('1', '2026-12-20T10:00:00Z'), log('2', '2026-12-20T12:00:00Z', { action: 'snapshot_create', resource_name: 'db' }), log('3', 'not a date')],
      5,
      (d) => d.toISOString().slice(11, 16),
    )
    expect(items.map((i) => i.key)).toEqual(['2', '1'])
    expect(items[0]).toMatchObject({ time: '12:00', text: 'admin snapshot create db', failed: false })
    expect(recentActivity([log('1', '2026-12-20T10:00:00Z', { status: 'failed' })])[0].text).toContain('(failed)')
    expect(recentActivity(Array.from({ length: 9 }, (_, i) => log(String(i), `2026-12-20T1${i}:00:00Z`)), 3)).toHaveLength(3)
  })
})
