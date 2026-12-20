// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { lazy, Suspense, useEffect, useState, useCallback } from 'react'
import { cpuCount, memoryLabel } from '../utils/vmSize'
import { retryWithBackoff } from '../utils/retry'
import { listVMs, VM } from '../api/vm'
import { getCapacityOverview } from '../api/capacity'
import { busiestNode, nodeUsageRows, type NodeUsageRow } from '../utils/nodeUsage'
import { Activity, AlertTriangle, ArrowUpRight, MemoryStick, Server } from 'lucide-react'
import { useWebSocketContext } from '../contexts/WebSocketContext'
import { useToastContext } from '../contexts/ToastContext'
import { SkeletonDashboard } from '../components/Skeleton'
import { StatusBadge, DataTable, type DataTableColumn } from '../components/ui'
import { Link } from 'react-router'
import ErrorBanner from '../components/ErrorBanner'
import { formatUserError } from '../utils/apiError'
import { toastFailure } from '../utils/toastError'
import { hintsForError } from '../utils/daemonHints'
import { GettingStarted } from '../components/GettingStarted'
import OnboardingChecklist from '../components/OnboardingChecklist'
import { useCountUp } from '../hooks/useCountUp'
import { GlowRing } from '../components/dashboard/GlowRing'
import {
  AttentionList,
  Card,
  FleetBar,
  ResourceBars,
  StatTile,
  formatMemory,
} from '../components/dashboard/DashboardWidgets'

const NodeCapacityChart = lazy(() => import('../components/charts/NodeCapacityChart'))

const recentVMColumns: DataTableColumn<VM>[] = [
  {
    key: 'name',
    header: 'Name',
    render: (vm) => (
      <Link
        to={`/app/vms/${vm.name}`}
        className="font-medium text-[var(--zf-ink)] hover:text-[var(--zf-link)] transition-colors"
      >
        {vm.name}
      </Link>
    ),
  },
  { key: 'status', header: 'Status', render: (vm) => <StatusBadge status={vm.state} /> },
  {
    key: 'cpu',
    header: 'CPU',
    render: (vm) => <span className="text-[var(--zf-muted)] tabular-nums">{cpuCount(vm)} vCPU</span>,
  },
  {
    key: 'memory',
    header: 'Memory',
    render: (vm) => (
      <span className="text-[var(--zf-muted)] tabular-nums">
        {memoryLabel(vm)}
      </span>
    ),
  },
  {
    key: 'ip',
    header: 'IP',
    render: (vm) => (
      <span className="text-[var(--zf-muted)] font-mono text-xs">{vm.ip || '—'}</span>
    ),
  },
]

export default function Dashboard() {
  const [vms, setVMs] = useState<VM[]>([])
  const [loading, setLoading] = useState(true)
  const [nodeRows, setNodeRows] = useState<NodeUsageRow[]>([])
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
  // Node capacity is a bonus card: if the cluster will not say, the card is simply not shown.
  useEffect(() => {
    getCapacityOverview().then((o) => setNodeRows(nodeUsageRows(o))).catch(() => setNodeRows([]))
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
          const u = vmUpdates.get(vm.name)
          return u ? { ...vm, ...u } : vm
        }),
      )
    }
  }, [vmUpdates])

  const stats = {
    total: vms.length,
    running: vms.filter((v) => v.state === 'running').length,
    stopped: vms.filter((v) => v.state === 'stopped').length,
    totalCPU: vms.reduce((a, v) => a + v.cpus, 0),
    totalMem: vms.reduce((a, v) => a + v.memory, 0),
  }

  const totalCount = useCountUp(stats.total)
  const runningCount = useCountUp(stats.running)
  const memCount = useCountUp(
    Math.round(stats.totalMem >= 1024 ? stats.totalMem / 1024 : stats.totalMem),
  )

  if (loading) return <SkeletonDashboard />

  const greeting = (() => {
    const h = new Date().getHours()
    return h < 5
      ? 'Good night'
      : h < 12
        ? 'Good morning'
        : h < 18
          ? 'Good afternoon'
          : 'Good evening'
  })()

  const attention = vms.filter((v) => v.state === 'failed' || v.state === 'unknown' || v.state === 'paused').length
  const runningPct = stats.total > 0 ? Math.round((stats.running / stats.total) * 100) : 0
  const memGb = stats.totalMem / 1024
  const nodeTotals = nodeRows.length > 0 ? sumNodes(nodeRows) : null

  return (
    <div className="apple-section apple-section--tight">
      <div className="zd-page">
        <header className="zd-hero">
          <div className="zd-hero-copy">
            <p className="zd-eyebrow">{greeting}</p>
            <h1 className="zd-title">Fleet overview</h1>
            <p className="zd-lede">
              {stats.total === 0
                ? 'Your private cloud control plane is ready. Create a VM to get started.'
                : `${stats.running} of ${stats.total} VM${stats.total === 1 ? '' : 's'} running.`}
            </p>
            <div className="zd-actions">
              <Link to="/app/create" className="zf-btn zf-btn-primary">
                Create VM
              </Link>
              <button type="button" onClick={() => void loadVMs()} className="zf-btn zf-btn-ghost">
                Refresh
              </button>
            </div>
          </div>
          {stats.total > 0 && (
            <div className="zd-rings">
              <GlowRing
                percent={runningPct}
                label="Running"
                value={`${runningPct}%`}
                sub={`${stats.running} of ${stats.total} VMs`}
                from="var(--zs-ok)"
                to="color-mix(in srgb, var(--zs-ok) 55%, white)"
              />
              {nodeTotals && (
                <>
                  <GlowRing
                    percent={nodeTotals.cpuPct}
                    label="CPU allocated"
                    value={`${nodeTotals.cpuPct}%`}
                    sub={`${+nodeTotals.cpuUsed.toFixed(1)} of ${+nodeTotals.cpuTotal.toFixed(1)} cores`}
                    from="var(--zb-brand)"
                    to="var(--zb-brand-soft)"
                  />
                  <GlowRing
                    percent={nodeTotals.memPct}
                    label="Memory allocated"
                    value={`${nodeTotals.memPct}%`}
                    sub={`${+nodeTotals.memUsed.toFixed(0)} of ${+nodeTotals.memTotal.toFixed(0)} GiB`}
                    from="var(--zs-info)"
                    to="color-mix(in srgb, var(--zs-info) 50%, white)"
                  />
                </>
              )}
            </div>
          )}
        </header>

        {loadError && (
          <ErrorBanner
            title="Could not load dashboard"
            headline={loadError}
            hints={hintsForError(loadError)}
            onRetry={loadVMs}
          />
        )}
        {!loadError && refreshError && (
          <ErrorBanner
            title="Could not refresh dashboard"
            headline={refreshError}
            onRetry={loadVMs}
            tone="amber"
          />
        )}

        <div className="zd-kpis" aria-label="Fleet summary">
          <StatTile label="Total VMs" value={totalCount} icon={<Server />} hint={`${stats.totalCPU} vCPU allocated`} />
          <StatTile
            label="Running"
            value={runningCount}
            icon={<Activity />}
            tone={stats.total > 0 && stats.running === 0 ? 'bad' : 'ok'}
            hint={stats.total > 0 ? `${runningPct}% of the fleet` : 'No VMs yet'}
          />
          <StatTile
            label="Need attention"
            value={attention}
            icon={<AlertTriangle />}
            tone={attention > 0 ? 'bad' : 'ok'}
            hint={attention > 0 ? 'Failed, paused or unknown' : 'Nothing to fix'}
          />
          <StatTile
            label="Memory allocated"
            value={memCount}
            unit={stats.totalMem >= 1024 ? 'GB' : 'MB'}
            icon={<MemoryStick />}
            hint={`${stats.stopped} stopped · ${memGb >= 1 ? `${memGb.toFixed(0)} GB` : `${stats.totalMem} MB`} total`}
          />
        </div>

        {vms.length === 0 ? (
          <GettingStarted />
        ) : (
          <>
            <div className="zd-grid">
              <div className="zd-stack">
                <Card title="Fleet health">
                  <FleetBar vms={vms} />
                </Card>
                {nodeRows.length > 0 && (
                  <Card title="Node capacity">
                    <NodeCapacityChartSection rows={nodeRows} />
                  </Card>
                )}
                <Card title="Where the capacity goes">
                  <div className="zd-split">
                    <ResourceBars vms={vms} pick={(v) => v.memory} format={formatMemory} label="Memory" />
                    <ResourceBars vms={vms} pick={(v) => v.cpus} format={(n) => `${n} vCPU`} label="vCPU" />
                  </div>
                </Card>
              </div>
              <Card
                title="Not running"
                action={
                  <Link to="/app/vms" className="apple-text-link text-[14px]">
                    All VMs
                  </Link>
                }
              >
                <AttentionList vms={vms} />
              </Card>
            </div>

            <div className="zd-section-title">
              <h2>Virtual machines</h2>
              <Link to="/app/vms" className="apple-text-link inline-flex items-center gap-1 text-[15px]">
                View all <ArrowUpRight className="w-3.5 h-3.5" />
              </Link>
            </div>
            <DataTable columns={recentVMColumns} rows={vms.slice(0, 8)} getRowKey={(vm) => vm.name} />
          </>
        )}

        {!loading && !loadError && <OnboardingChecklist hasVMs={vms.length > 0} />}
      </div>
    </div>
  )
}

/** Cluster-wide CPU and memory use, summed over the nodes the capacity API reports. */
function sumNodes(rows: NodeUsageRow[]) {
  const t = rows.reduce(
    (a, r) => ({
      cpuUsed: a.cpuUsed + r.cpuUsed,
      cpuTotal: a.cpuTotal + r.cpuTotal,
      memUsed: a.memUsed + r.memUsedGib,
      memTotal: a.memTotal + r.memTotalGib,
    }),
    { cpuUsed: 0, cpuTotal: 0, memUsed: 0, memTotal: 0 },
  )
  const pct = (u: number, n: number) => (n > 0 ? Math.min(100, Math.round((u / n) * 100)) : 0)
  return { ...t, cpuPct: pct(t.cpuUsed, t.cpuTotal), memPct: pct(t.memUsed, t.memTotal) }
}

function NodeCapacityChartSection({ rows }: { rows: NodeUsageRow[] }) {
  const busiest = busiestNode(rows)
  return (
    <>
      {busiest && (
        <p className="text-[13px] text-[var(--zf-muted)] mb-2">
          Busiest: {busiest.resource} on {busiest.name} at {busiest.pct}% of what it can allocate.
        </p>
      )}
      <Suspense fallback={<div className="h-40" aria-busy="true" />}>
        <NodeCapacityChart rows={rows} />
      </Suspense>
    </>
  )
}
