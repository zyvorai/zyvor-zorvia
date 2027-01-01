// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useEffect, useState, type ReactNode } from 'react'
import { Link } from 'react-router'
import { getMetrics, type VM, type VMMetrics } from '../../api/vm'
import { listSnapshots, type VMSnapshot } from '../../api/snapshots'
import { listAuditLogs, type AuditLog } from '../../api/audit'
import { hasUsageData } from '../../lib/metricsSource'
import { cpuCount, memoryLabel } from '../../utils/vmSize'
import { nextStep, type NextStep } from './nextStep'
import { vmKey } from '../../utils/vmRef'
import { sameNamespace, vmPath } from '../../utils/vmRef'

type OtherTab = 'metrics' | 'snapshots' | 'network' | 'ai'

interface Props {
  vm: VM
  canWrite: boolean
  onStart: () => void
  onResume: () => void
  onOpenTab: (tab: OtherTab) => void
}

export default function OverviewTab({ vm, canWrite, onStart, onResume, onOpenTab }: Props) {
  const vmId = vmKey(vm)
  const [metrics, setMetrics] = useState<VMMetrics | null>(null)
  const [snapshots, setSnapshots] = useState<VMSnapshot[] | null>(null)
  // null until the audit trail has been read; it stays null for users who may not read it.
  const [changes, setChanges] = useState<AuditLog[] | null>(null)
  const running = vm.state === 'running'

  useEffect(() => {
    if (!running) return
    let live = true
    const load = () => getMetrics(vmId).then((m) => live && setMetrics(m)).catch(() => {})
    load()
    const timer = setInterval(load, 5000)
    return () => {
      live = false
      clearInterval(timer)
    }
  }, [vmId, vm.name, vm.namespace, running])

  useEffect(() => {
    let live = true
    listSnapshots(vmId)
      .then((list) => live && setSnapshots(Array.isArray(list) ? list : null))
      .catch(() => {})
    return () => {
      live = false
    }
  }, [vmId, vm.name, vm.namespace])

  useEffect(() => {
    let live = true
    listAuditLogs({ resource_type: 'vm', resource_name: vm.name })
      .then((all) => all.filter((l) => sameNamespace(l, { namespace: vm.namespace })))
      .then((list) => {
        if (!live || !Array.isArray(list)) return
        setChanges([...list].sort((a, b) => b.timestamp.localeCompare(a.timestamp)).slice(0, 4))
      })
      .catch(() => {})
    return () => {
      live = false
    }
  }, [vmId, vm.name, vm.namespace, vm.state])

  // A reply without the numbers counts as "not measured", never as a crash.
  // Each figure stands alone: one may be measured and the other not.
  const usage = running && metrics && hasUsageData(metrics) ? metrics : null
  const cpu = usage?.cpu_usage ?? null
  const memory = usage?.memory_usage ?? null
  const noUsage = !running ? 'Shown while the VM is running' : metrics ? 'Needs the guest agent or Prometheus' : 'Loading'
  const usedMiB = memory === null ? null : memory / (1024 * 1024)
  const latestSnapshot = snapshots?.length ? snapshots.map((s) => s.created).sort().at(-1) : undefined
  const step = nextStep(vm, snapshots?.length ?? null, canWrite)

  const act: Record<NextStep['kind'], () => void> = {
    retry: onStart,
    start: onStart,
    resume: onResume,
    snapshot: () => onOpenTab('snapshots'),
  }

  return (
    <div className="vm-overview">
      {running ? (
        <Link to={vmPath(vm, '/console')} className="vm-display">
          <span>Open the live guest display</span>
        </Link>
      ) : (
        <div className="vm-display">
          <span>The display is available while the VM is running</span>
        </div>
      )}

      {step && (
        <section className="zf-panel vm-card vm-next" aria-label="One thing to do">
          <div className="min-w-0">
            <div className={`vm-kicker ${step.kind === 'retry' ? 'text-[var(--zf-danger)]' : 'text-[var(--zf-warning)]'}`}>One thing to do</div>
            <h2>{step.title}</h2>
            <p>{step.body}</p>
          </div>
          {(step.kind !== 'retry' || canWrite) && (
            <button type="button" className="zf-btn zf-btn-primary vm-pill" onClick={act[step.kind]}>
              {step.button}
            </button>
          )}
        </section>
      )}

      <section className="vm-stats" aria-label="Live usage">
        <Stat label="Processor" value={cpu === null ? null : cpu.toFixed(1)} unit="%" percent={cpu ?? undefined}>
          {cpu === null ? noUsage : `of ${cpuCount(vm)} vCPU`}
        </Stat>
        <Stat
          label="Memory"
          value={usedMiB === null ? null : usedMiB >= 1024 ? (usedMiB / 1024).toFixed(1) : usedMiB.toFixed(0)}
          unit={usedMiB !== null && usedMiB >= 1024 ? 'GB' : 'MB'}
          percent={usedMiB !== null && vm.memory > 0 ? (usedMiB / vm.memory) * 100 : undefined}
        >
          {memory === null ? noUsage : `of ${memoryLabel(vm)}`}
        </Stat>
        <Stat label="Snapshots" value={snapshots ? String(snapshots.length) : null}>
          {latestSnapshot ? `Latest ${new Date(latestSnapshot).toLocaleString()}` : snapshots ? 'None yet' : 'Not available'}
        </Stat>
      </section>

      <div className={`vm-pair ${changes ? '' : 'vm-pair-single'}`}>
        <section className="zf-panel vm-card">
          <h2>Something wrong?</h2>
          <p>Get a suggested diagnosis from this VM&apos;s status, events and launcher logs.</p>
          <button type="button" className="zf-btn zf-btn-ghost vm-pill" onClick={() => onOpenTab('ai')}>
            Check now
          </button>
          {running && !vm.ip && (
            <div className="vm-note">
              <h3>No network address yet</h3>
              <p>The address appears once the guest reports it.</p>
              <button type="button" className="zf-btn zf-btn-ghost vm-pill" onClick={() => onOpenTab('network')}>
                Open network
              </button>
            </div>
          )}
        </section>

        {changes && (
          <section className="zf-panel vm-card">
            <h2>Recent changes</h2>
            {changes.length === 0 && <p>No recorded actions for this VM.</p>}
            <ul>
              {changes.map((c) => (
                <li key={c.id}>
                  <span className="capitalize">{c.action.replace(/_/g, ' ')}</span>
                  <span className={c.status === 'failed' ? 'text-[var(--zf-danger)]' : 'text-[var(--zf-muted)]'}>
                    {c.status === 'failed' ? 'Failed · ' : ''}
                    {c.user} · {new Date(c.timestamp).toLocaleString()}
                  </span>
                </li>
              ))}
            </ul>
          </section>
        )}
      </div>

      <section className="vm-details-list">
        <h2>Details</h2>
        <dl>
          <Row label="Name" value={vm.name} />
          {vm.namespace && <Row label="Namespace" value={vm.namespace} />}
          <Row label="State" value={vm.state} />
          <Row label="Image" value={vm.image} />
          <Row label="vCPUs" value={cpuCount(vm)} />
          <Row label="Memory" value={memoryLabel(vm)} />
          <Row label="IP address" value={vm.ip || 'Not yet known'} />
          {vm.pid ? <Row label="PID" value={String(vm.pid)} /> : null}
          {vm.tags?.length ? <Row label="Tags" value={vm.tags.join(', ')} /> : null}
        </dl>
      </section>
    </div>
  )
}

function Stat({ label, value, unit, percent, children }: {
  label: string
  value: string | null
  unit?: string
  percent?: number
  children: ReactNode
}) {
  return (
    <div className="zf-panel vm-card vm-stat">
      <div className="vm-stat-label">{label}</div>
      <div className="vm-stat-value">
        {value ?? '—'}
        {value !== null && unit ? <small> {unit}</small> : null}
      </div>
      {percent !== undefined && (
        <div className="vm-meter" aria-hidden="true">
          <div style={{ width: `${Math.min(100, Math.max(0, percent))}%` }} />
        </div>
      )}
      <div className="vm-stat-sub">{children}</div>
    </div>
  )
}

function Row({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div>
      <dt>{label}</dt>
      <dd>{value}</dd>
    </div>
  )
}
