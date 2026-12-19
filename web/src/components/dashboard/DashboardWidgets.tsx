// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { ReactNode } from 'react'
import { Link } from 'react-router'
import { AlertTriangle, CheckCircle2 } from 'lucide-react'
import type { VM } from '../../api/vm'
import { FleetDonut } from '../charts/FleetDonut'
import '../../styles/dashboard.css'

type VMState = VM['state']

export const STATE_META: Record<VMState, { label: string; color: string }> = {
  running: { label: 'Running', color: 'var(--zs-ok)' },
  starting: { label: 'Starting', color: 'var(--zs-info)' },
  stopping: { label: 'Stopping', color: 'var(--zs-info)' },
  paused: { label: 'Paused', color: 'var(--zs-warn)' },
  stopped: { label: 'Stopped', color: 'var(--zs-idle)' },
  failed: { label: 'Failed', color: 'var(--zs-bad)' },
  unknown: { label: 'Unknown', color: 'var(--zs-idle)' },
}

const STATE_ORDER: VMState[] = ['running', 'starting', 'stopping', 'paused', 'stopped', 'failed', 'unknown']

export function formatMemory(mb: number): string {
  return mb >= 1024 ? `${+(mb / 1024).toFixed(1)} GB` : `${mb} MB`
}

export function Card({
  title,
  action,
  children,
  className = '',
}: {
  title?: string
  action?: ReactNode
  children: ReactNode
  className?: string
}) {
  return (
    <section className={`zd-card ${className}`.trim()}>
      {title ? (
        <header className="zd-card-head">
          <h2>{title}</h2>
          {action}
        </header>
      ) : null}
      {children}
    </section>
  )
}

export function StatTile({
  label,
  value,
  unit,
  hint,
  tone,
  icon,
}: {
  label: string
  value: ReactNode
  unit?: string
  hint?: ReactNode
  tone?: 'ok' | 'warn' | 'bad' | 'info'
  icon: ReactNode
}) {
  return (
    <div className="zd-tile" data-tone={tone}>
      <div className="zd-tile-top">
        <span className="zd-tile-label">{label}</span>
        <span className="zd-tile-icon" aria-hidden>
          {icon}
        </span>
      </div>
      <div className="zd-tile-value">
        {value}
        {unit ? <small>{unit}</small> : null}
      </div>
      {hint ? <div className="zd-tile-hint">{hint}</div> : null}
    </div>
  )
}

/** One bar split by VM state, with a legend. Counts come straight from the VM list. */
export function FleetBar({ vms }: { vms: VM[] }) {
  const counts = STATE_ORDER.map((s) => ({ state: s, n: vms.filter((v) => v.state === s).length })).filter((c) => c.n > 0)
  const total = vms.length || 1
  const summary = counts.map((c) => `${c.n} ${STATE_META[c.state].label.toLowerCase()}`).join(', ')
  return (
    <div>
      <div className="zd-donut-row">
        <FleetDonut
          slices={counts.map((c) => ({ key: c.state, label: STATE_META[c.state].label, value: c.n, color: STATE_META[c.state].color }))}
          centreLabel={vms.length === 1 ? 'VM' : 'VMs'}
        />
      </div>
      <div className="zd-bar" role="img" aria-label={`Fleet by state: ${summary || 'no VMs'}`}>
        {counts.map((c) => (
          <span
            key={c.state}
            style={{ width: `${(c.n / total) * 100}%`, background: STATE_META[c.state].color }}
            title={`${STATE_META[c.state].label}: ${c.n}`}
          />
        ))}
      </div>
      <ul className="zd-legend">
        {counts.map((c) => (
          <li key={c.state}>
            <i style={{ background: STATE_META[c.state].color }} aria-hidden />
            <span>{STATE_META[c.state].label}</span>
            <b>{c.n}</b>
          </li>
        ))}
      </ul>
    </div>
  )
}

/** Horizontal bars for the VMs that hold the most of a resource. */
export function ResourceBars({
  vms,
  pick,
  format,
  label,
}: {
  vms: VM[]
  pick: (v: VM) => number
  format: (n: number) => string
  label: string
}) {
  const top = [...vms].sort((a, b) => pick(b) - pick(a)).slice(0, 5)
  const max = Math.max(1, ...top.map(pick))
  return (
    <div>
      <h3 className="zd-sub">{label}</h3>
      <ul className="zd-rows">
        {top.map((v) => (
          <li key={v.name}>
            <Link to={`/app/vms/${v.name}`} className="zd-row-name">
              {v.name}
            </Link>
            <span className="zd-meter" aria-hidden>
              <span style={{ width: `${(pick(v) / max) * 100}%` }} />
            </span>
            <span className="zd-row-val">{format(pick(v))}</span>
          </li>
        ))}
      </ul>
    </div>
  )
}

/** VMs that are not running cleanly, failed first. */
export function AttentionList({ vms }: { vms: VM[] }) {
  const rank: Partial<Record<VMState, number>> = { failed: 0, unknown: 1, paused: 2, stopping: 3, starting: 4, stopped: 5 }
  const items = vms
    .filter((v) => v.state !== 'running')
    .sort((a, b) => (rank[a.state] ?? 9) - (rank[b.state] ?? 9))
    .slice(0, 6)
  if (items.length === 0) {
    return (
      <div className="zd-empty">
        <CheckCircle2 aria-hidden />
        <p>Every VM is running.</p>
      </div>
    )
  }
  return (
    <ul className="zd-attn">
      {items.map((v) => (
        <li key={v.name}>
          <i style={{ background: STATE_META[v.state].color }} aria-hidden />
          <div>
            <Link to={`/app/vms/${v.name}`}>{v.name}</Link>
            <p>{v.last_error ?? STATE_META[v.state].label}</p>
          </div>
          {v.state === 'failed' ? <AlertTriangle aria-label="Failed" className="zd-attn-icon" /> : null}
          <span className="zd-attn-state">{STATE_META[v.state].label}</span>
        </li>
      ))}
    </ul>
  )
}
