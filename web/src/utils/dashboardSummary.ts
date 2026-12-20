// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { VM } from '../api/vm'
import type { AuditLog } from '../api/audit'
import type { NodeUsageRow } from './nodeUsage'

const WORDS = ['No', 'One', 'Two', 'Three', 'Four', 'Five', 'Six', 'Seven', 'Eight', 'Nine', 'Ten']

/** "Four" for small counts, the digits for the rest, so a headline reads like a sentence. */
export function countWord(n: number): string {
  return n >= 0 && n < WORDS.length ? WORDS[n] : String(n)
}

const NEEDS_ATTENTION: VM['state'][] = ['failed', 'unknown', 'paused']
const ATTENTION_RANK: Partial<Record<VM['state'], number>> = { failed: 0, unknown: 1, paused: 2 }

export function needsAttention(vms: VM[]): VM[] {
  return vms
    .filter((v) => NEEDS_ATTENTION.includes(v.state))
    .sort((a, b) => (ATTENTION_RANK[a.state] ?? 9) - (ATTENTION_RANK[b.state] ?? 9))
}

export interface Headline {
  lead: string
  rest: string
}

/** The headline is the status: how many are running, and how many need the person. */
export function headline(vms: VM[]): Headline {
  if (vms.length === 0) return { lead: 'Your fleet is empty.', rest: 'Start with one VM.' }
  const running = vms.filter((v) => v.state === 'running').length
  const attention = needsAttention(vms).length
  const lead = running === 0 ? 'Nothing is running.' : `${countWord(running)} running.`
  const rest = attention === 0 ? '' : attention === 1 ? 'One needs you.' : `${countWord(attention)} need you.`
  return { lead, rest }
}

export function subline(vms: VM[], nodeCount: number): string {
  if (vms.length === 0) return 'Your private cloud control plane is ready. Create a VM to get started.'
  const n = `${countWord(vms.length).toLowerCase()} virtual machine${vms.length === 1 ? '' : 's'}`
  const across = nodeCount > 0 ? ` across ${countWord(nodeCount).toLowerCase()} node${nodeCount === 1 ? '' : 's'}` : ''
  return `${n.charAt(0).toUpperCase()}${n.slice(1)}${across}. Your private cloud, at a glance.`
}

export interface FleetTotals {
  cpuUsed: number
  cpuTotal: number
  memUsedGib: number
  memTotalGib: number
  nodes: number
  cordoned: number
}

/** Cluster-wide totals from the capacity API's nodes. Null when the cluster did not report any. */
export function fleetTotals(rows: NodeUsageRow[]): FleetTotals | null {
  if (rows.length === 0) return null
  return rows.reduce<FleetTotals>(
    (a, r) => ({
      cpuUsed: a.cpuUsed + r.cpuUsed,
      cpuTotal: a.cpuTotal + r.cpuTotal,
      memUsedGib: a.memUsedGib + r.memUsedGib,
      memTotalGib: a.memTotalGib + r.memTotalGib,
      nodes: a.nodes + 1,
      cordoned: a.cordoned + (r.unschedulable ? 1 : 0),
    }),
    { cpuUsed: 0, cpuTotal: 0, memUsedGib: 0, memTotalGib: 0, nodes: 0, cordoned: 0 },
  )
}

export const pctOf = (used: number, total: number): number =>
  total > 0 ? Math.min(100, Math.max(0, Math.round((used / total) * 100))) : 0

export interface ActivityItem {
  key: string
  time: string
  text: string
  failed: boolean
}

/** The latest audit entries as short sentences, newest first. */
export function recentActivity(logs: AuditLog[], limit = 5, fmt: (d: Date) => string = hhmm): ActivityItem[] {
  return [...logs]
    .filter((l) => !Number.isNaN(Date.parse(l.timestamp)))
    .sort((a, b) => Date.parse(b.timestamp) - Date.parse(a.timestamp))
    .slice(0, limit)
    .map((l) => ({
      key: l.id,
      time: fmt(new Date(l.timestamp)),
      text: `${l.user || 'Someone'} ${l.action.replace(/[_-]+/g, ' ')} ${l.resource_name || l.resource_type}`.trim() + (l.status === 'failed' ? ' (failed)' : ''),
      failed: l.status === 'failed',
    }))
}

function hhmm(d: Date): string {
  return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`
}
