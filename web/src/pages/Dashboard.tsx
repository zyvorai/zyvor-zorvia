// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useEffect, useState, useCallback } from 'react'
import { Link } from 'react-router'
import { retryWithBackoff } from '../utils/retry'
import { listVMs, VM } from '../api/vm'
import { getCapacityOverview } from '../api/capacity'
import { listAuditLogs } from '../api/audit'
import { nodeUsageRows, type NodeUsageRow } from '../utils/nodeUsage'
import {
  fleetTotals,
  headline,
  needsAttention,
  pctOf,
  recentActivity,
  subline,
  type ActivityItem,
} from '../utils/dashboardSummary'
import { memoryLabel, cpuCount } from '../utils/vmSize'
import { useWebSocketContext } from '../contexts/WebSocketContext'
import { useToastContext } from '../contexts/ToastContext'
import { SkeletonDashboard } from '../components/Skeleton'
import ErrorBanner from '../components/ErrorBanner'
import { formatUserError } from '../utils/apiError'
import { toastFailure } from '../utils/toastError'
import { hintsForError } from '../utils/daemonHints'
import { GettingStarted } from '../components/GettingStarted'
import OnboardingChecklist from '../components/OnboardingChecklist'
import '../styles/dashboard.css'
import { isLocalVM, vmKey, vmLabel, vmPath } from '../utils/vmRef'

type Resource = 'memory' | 'cpu'

const STATE_LABEL: Record<VM['state'], string> = {
  running: 'Running',
  starting: 'Starting',
  stopping: 'Stopping',
  paused: 'Paused',
  stopped: 'Stopped',
  failed: 'Failed',
  unknown: 'Unknown',
}
const STATE_TONE: Record<VM['state'], 'ok' | 'info' | 'warn' | 'bad' | 'idle'> = {
  running: 'ok',
  starting: 'info',
  stopping: 'info',
  paused: 'warn',
  stopped: 'idle',
  failed: 'bad',
  unknown: 'idle',
}

const gb = (n: number) => `${+n.toFixed(n >= 10 ? 0 : 1)}`

export default function Dashboard() {
  const [vms, setVMs] = useState<VM[]>([])
  const [loading, setLoading] = useState(true)
  const [nodeRows, setNodeRows] = useState<NodeUsageRow[]>([])
  const [activity, setActivity] = useState<ActivityItem[]>([])
  const [resource, setResource] = useState<Resource>('memory')
  const [loadError, setLoadError] = useState<string | null>(null)
  const [refreshError, setRefreshError] = useState<string | null>(null)
  const { subscribe, vmUpdates } = useWebSocketContext()
  const toast = useToastContext()

  const loadVMs = useCallback(async () => {
    try {
      setVMs(await retryWithBackoff(() => listVMs(), { attempts: 3 }))
      setLoadError(null)
      setRefreshError(null)
    } catch (err) {
      const msg = formatUserError(err)
      setVMs((prev) => {
        if (prev.length === 0) {
          setLoadError(msg)
          toastFailure(toast, 'Failed to load virtual machines', err)
        } else {
          setRefreshError(msg)
        }
        return prev
      })
    } finally {
      setLoading(false)
    }
  }, [toast])

  useEffect(() => {
    void loadVMs()
  }, [loadVMs])
  // Capacity and activity are extras: when the cluster or the audit log will not answer, the tile is left out.
  useEffect(() => {
    getCapacityOverview().then((o) => setNodeRows(nodeUsageRows(o))).catch(() => setNodeRows([]))
    listAuditLogs().then((l) => setActivity(recentActivity(l))).catch(() => setActivity([]))
  }, [])
  useEffect(() => {
    const unsub = subscribe((msg) => {
      if (['vm_state_changed', 'vm_created', 'vm_deleted'].includes(msg.type)) loadVMs()
    })
    return unsub
  }, [subscribe, loadVMs])
  useEffect(() => {
    if (vmUpdates.size > 0) {
      setVMs((prev) =>
        prev.map((vm) => {
          // Live events come from the server's own namespace only.
          const u = isLocalVM(vm) ? vmUpdates.get(vm.name) : undefined
          return u ? { ...vm, ...u } : vm
        }),
      )
    }
  }, [vmUpdates])

  if (loading) return <SkeletonDashboard />

  const totals = fleetTotals(nodeRows)
  const head = headline(vms)
  const attention = needsAttention(vms)
  const worst = attention[0]
  const allocCpu = vms.reduce((a, v) => a + v.cpus, 0)
  const allocMemGb = vms.reduce((a, v) => a + v.memory, 0) / 1024
  const hour = new Date().getHours()
  const greeting = hour < 5 ? 'Good night' : hour < 12 ? 'Good morning' : hour < 18 ? 'Good afternoon' : 'Good evening'

  return (
    <div className="zb-page">
      <header className="zb-hero">
        <p className="zb-greeting">{greeting}</p>
        <h1 className="zb-headline">
          {head.lead}
          {head.rest && <> <span>{head.rest}</span></>}
        </h1>
        <p className="zb-sub">{subline(vms, totals?.nodes ?? 0)}</p>
        <div className="zb-cta">
          <Link to="/app/create" className="zb-btn">
            Create VM
          </Link>
          {worst ? (
            <Link to={vmPath(worst)} className="zb-link">
              Review {vmLabel(worst)} ›
            </Link>
          ) : (
            <button type="button" className="zb-link" onClick={() => void loadVMs()}>
              Refresh
            </button>
          )}
        </div>
      </header>

      {loadError && <ErrorBanner title="Could not load dashboard" headline={loadError} hints={hintsForError(loadError)} onRetry={loadVMs} />}
      {!loadError && refreshError && <ErrorBanner title="Could not refresh dashboard" headline={refreshError} onRetry={loadVMs} tone="amber" />}

      {vms.length === 0 ? (
        <GettingStarted />
      ) : (
        <div className="zb-grid">
          <section className="zb-tile zb-dark zb-s2 zb-r2" aria-label="Virtual machines">
            <div>
              <p className="zb-label">Virtual machines</p>
              <h2 className="zb-h2">Every machine,<br />one look.</h2>
            </div>
            <ul className="zb-vmgrid">
              {vms.slice(0, 6).map((v) => (
                <li key={vmKey(v)}>
                  <Link to={vmPath(v)} className="zb-vm">
                    <span className="zb-vm-name">{vmLabel(v)}</span>
                    <span className="zb-vm-spec">
                      {cpuCount(v)} vCPU · {memoryLabel(v)}
                    </span>
                    <span className="zb-state" data-tone={STATE_TONE[v.state]}>
                      <i aria-hidden /> {STATE_LABEL[v.state]}
                    </span>
                  </Link>
                </li>
              ))}
            </ul>
            <Link to="/app/vms" className="zb-more">
              See all {vms.length} virtual machine{vms.length === 1 ? '' : 's'} ›
            </Link>
          </section>

          <section className="zb-tile" aria-label="Memory allocated">
            <p className="zb-label">Memory allocated</p>
            <p className="zb-big">
              {gb(totals ? totals.memUsedGib : allocMemGb)}
              <small> GB</small>
            </p>
            <p className="zb-note">{totals ? `of ${gb(totals.memTotalGib)} GB across the cluster` : 'across the fleet'}</p>
            {totals && <Meter pct={pctOf(totals.memUsedGib, totals.memTotalGib)} />}
          </section>

          <section className="zb-tile" aria-label="vCPU allocated">
            <p className="zb-label">vCPU allocated</p>
            <p className="zb-big">
              {+(totals ? totals.cpuUsed : allocCpu).toFixed(1)}
              {totals && <small> of {+totals.cpuTotal.toFixed(1)}</small>}
            </p>
            <p className="zb-note">{totals ? `${+Math.max(0, totals.cpuTotal - totals.cpuUsed).toFixed(1)} cores still free` : 'across the fleet'}</p>
            {totals && <Meter pct={pctOf(totals.cpuUsed, totals.cpuTotal)} />}
          </section>

          {totals && (
            <section className="zb-tile" aria-label="Nodes">
              <p className="zb-label">Nodes</p>
              <p className="zb-big">{totals.nodes}</p>
              <p className="zb-state" data-tone={totals.cordoned > 0 ? 'warn' : 'ok'}>
                <i aria-hidden /> {totals.cordoned > 0 ? `${totals.cordoned} not accepting VMs` : 'All ready'}
              </p>
            </section>
          )}

          <section className={`zb-tile zb-attn${worst ? '' : ' zb-clear'}`} data-tone={worst?.state === 'failed' ? 'bad' : worst ? 'warn' : 'ok'} aria-label="Needs attention">
            <p className="zb-label">Needs attention</p>
            <p className="zb-big">{attention.length}</p>
            {worst ? (
              <>
                <p className="zb-note">
                  {vmLabel(worst)} is {STATE_LABEL[worst.state].toLowerCase()}
                  {worst.last_error ? `: ${worst.last_error}` : '.'}
                </p>
                <Link to={vmPath(worst)} className="zb-act">
                  Open {vmLabel(worst)} ›
                </Link>
              </>
            ) : (
              <p className="zb-note">Nothing to fix.</p>
            )}
          </section>

          {totals && (
            <section className={`zb-tile ${activity.length > 0 ? 'zb-s2' : 'zb-s4'}`} aria-label="Capacity by node">
              <div className="zb-row">
                <div>
                  <p className="zb-label">Capacity</p>
                  <h2 className="zb-h2 zb-h2--sm">Room to grow.</h2>
                </div>
                <div className="zb-seg" role="group" aria-label="Resource">
                  {(['memory', 'cpu'] as const).map((r) => (
                    <button key={r} type="button" aria-pressed={resource === r} onClick={() => setResource(r)}>
                      {r === 'memory' ? 'Memory' : 'CPU'}
                    </button>
                  ))}
                </div>
              </div>
              <ul className="zb-nodes">
                {nodeRows.map((n) => {
                  const used = resource === 'memory' ? n.memUsedGib : n.cpuUsed
                  const total = resource === 'memory' ? n.memTotalGib : n.cpuTotal
                  const pct = pctOf(used, total)
                  return (
                    <li key={n.name}>
                      <div className="zb-row zb-nodehead">
                        <span>{n.name}</span>
                        <span>
                          {resource === 'memory' ? `${gb(used)} of ${gb(total)} GB` : `${+used.toFixed(1)} of ${+total.toFixed(1)} vCPU`}
                          {pct >= 100 ? ' · full' : ''}
                        </span>
                      </div>
                      <Meter pct={pct} hot={pct >= 90} />
                    </li>
                  )
                })}
              </ul>
            </section>
          )}

          {activity.length > 0 && (
            <section className="zb-tile zb-s2" aria-label="Recent activity">
              <div>
                <p className="zb-label">Today</p>
                <h2 className="zb-h2 zb-h2--sm">What changed.</h2>
              </div>
              <ul className="zb-feed">
                {activity.map((e) => (
                  <li key={e.key}>
                    <time>{e.time}</time>
                    <span>{e.text}</span>
                  </li>
                ))}
              </ul>
              <Link to="/app/events" className="zb-more zb-more--light">
                Open the full activity log ›
              </Link>
            </section>
          )}
        </div>
      )}

      {vms.length > 0 && (
        <section className="zb-tile zb-actions" aria-label="Quick actions">
          <h2>Do more with your fleet.</h2>
          <nav>
            <Link to="/app/disk-images">Import an image ›</Link>
            <Link to="/app/snapshots">Take a snapshot ›</Link>
            <Link to="/app/templates">Browse templates ›</Link>
            <Link to="/app/capacity">Plan capacity ›</Link>
          </nav>
        </section>
      )}

      {!loading && !loadError && <OnboardingChecklist hasVMs={vms.length > 0} />}
    </div>
  )
}

function Meter({ pct, hot = false }: { pct: number; hot?: boolean }) {
  return (
    <div className="zb-meter" role="img" aria-label={`${pct}% used`}>
      <span style={{ width: `${pct}%` }} data-hot={hot || undefined} />
    </div>
  )
}
