// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useCallback, useEffect, useState } from 'react'
import { Pencil, Play, Plus, RotateCw, Scaling, ScrollText, Square, Trash2, Undo2 } from 'lucide-react'
import { DataTable, EmptyState, PageHeader, StatusBadge, type DataTableColumn } from '../components/ui'
import ErrorBanner from '../components/ErrorBanner'
import ConfirmDialog from '../components/ConfirmDialog'
import AppCreateForm from '../components/AppCreateForm'
import AppPanel, { type PanelMode } from '../components/AppPanel'
import ZyvorAddons from '../components/ZyvorAddons'
import { DeleteDialog, EditDialog, ScaleDialog, UndoDialog } from '../components/AppDialogs'
import { useConfirm } from '../hooks/useConfirm'
import { useToastContext } from '../contexts/ToastContext'
import { toastFailure } from '../utils/toastError'
import { listNamespaces } from '../api/pods'
import { hoursLabel, KEEP_HOURS, timeLeft } from '../utils/apps'
import { appAction, appCapabilities, exposeApp, listApps, setAppExpiry, type AppSummary, type ExposeType } from '../api/apps'

const REFRESH_MS = 10_000
type Dialog = { kind: 'scale' | 'edit' | 'delete' | 'undo'; app: AppSummary }

const appKey = (a: AppSummary) => `${a.namespace}/${a.name}`

function status(a: AppSummary): { badge: string; label: string } {
  if (a.replicas === 0) return { badge: 'paused', label: 'Stopped' }
  if (a.ready >= a.replicas) return { badge: 'running', label: 'Running' }
  return { badge: 'pending', label: 'Starting' }
}

export default function Apps() {
  const toast = useToastContext()
  const { confirmState, confirm, cancel } = useConfirm()
  const [apps, setApps] = useState<AppSummary[]>([])
  const [namespaces, setNamespaces] = useState<string[]>([])
  const [namespace, setNamespace] = useState('')
  const [manage, setManage] = useState(true)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState<string | null>(null)
  const [creating, setCreating] = useState(false)
  const [dialog, setDialog] = useState<Dialog | null>(null)
  const [panel, setPanel] = useState<{ key: string; mode: PanelMode } | null>(null)

  const load = useCallback(async () => {
    try {
      setApps(await listApps(namespace || undefined))
      setError(null)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setLoading(false)
    }
  }, [namespace])

  useEffect(() => {
    void load()
    const t = window.setInterval(() => void load(), REFRESH_MS)
    return () => window.clearInterval(t)
  }, [load])

  useEffect(() => {
    listNamespaces().then(setNamespaces).catch(() => setNamespaces([]))
  }, [])

  useEffect(() => {
    appCapabilities(namespace || undefined)
      .then((c) => setManage(c.manage))
      .catch(() => setManage(true))
  }, [namespace])

  const act = async (a: AppSummary, failure: string, success: string, fn: () => Promise<unknown>) => {
    setBusy(appKey(a))
    try {
      await fn()
      toast.success(success)
      await load()
    } catch (e) {
      toastFailure(toast, failure, e)
    } finally {
      setBusy(null)
    }
  }

  const stopStart = async (a: AppSummary) => {
    if (a.replicas === 0) {
      return act(a, `Could not start ${a.name}`, `Starting ${a.name}`, () => appAction(a.namespace, a.name, 'start'))
    }
    const ok = await confirm(`Stop ${a.name}?`, 'All its pods are removed. Volumes and settings are kept.', {
      confirmLabel: 'Stop',
      variant: 'warning',
    })
    if (ok) await act(a, `Could not stop ${a.name}`, `Stopping ${a.name}`, () => appAction(a.namespace, a.name, 'stop'))
  }

  const restart = async (a: AppSummary) => {
    const ok = await confirm(`Restart ${a.name}?`, 'Its pods are replaced one by one (rollout restart).', {
      confirmLabel: 'Restart',
      variant: 'warning',
    })
    if (ok) await act(a, `Could not restart ${a.name}`, `Restarting ${a.name}`, () => appAction(a.namespace, a.name, 'restart'))
  }

  const expose = async (a: AppSummary, type: ExposeType) => {
    if (type === 'NodePort') {
      const ok = await confirm(
        `Expose ${a.name} outside the cluster?`,
        'A NodePort opens the app on every node to anyone who can reach the node.',
        { confirmLabel: 'Expose', variant: 'warning' },
      )
      if (!ok) return
    }
    await act(a, `Could not expose ${a.name}`, `${a.name} is now ${type}`, () => exposeApp(a.namespace, a.name, type))
  }

  const keep = (a: AppSummary) =>
    act(a, `Could not keep ${a.name}`, `${a.name} is now kept forever`, () => setAppExpiry(a.namespace, a.name, null))

  const extend = (a: AppSummary, hours: number) =>
    act(a, `Could not extend ${a.name}`, `${a.name} extended by ${hoursLabel(hours)}`, () =>
      setAppExpiry(a.namespace, a.name, hours),
    )

  const columns: DataTableColumn<AppSummary>[] = [
    {
      key: 'name',
      header: 'Name',
      sortable: true,
      sortValue: (a) => a.name,
      render: (a) => (
        <div>
          <div className="font-medium text-[var(--zf-ink)]">{a.name}</div>
          <div className="text-xs text-[var(--zf-tertiary)]">{a.namespace}</div>
        </div>
      ),
    },
    {
      key: 'image',
      header: 'Image',
      render: (a) => (
        <div className="text-[var(--zf-secondary)] break-all">
          {a.image}
          {a.volume_size && <div className="text-xs">Volume {a.volume_size}</div>}
          {a.secret_name && <div className="text-xs">Password: Secret {a.secret_name}</div>}
        </div>
      ),
    },
    {
      key: 'status',
      header: 'Status',
      render: (a) => (
        <div onClick={(e) => e.stopPropagation()}>
          <StatusBadge status={status(a).badge} label={status(a).label} />
          {a.expires_at && (
            <div className="mt-1 text-xs text-[var(--zf-warning-text)]">
              {a.removing ? 'Expired, being removed' : `Removed in ${timeLeft(a.expires_at)}`}
              {!a.removing && manage && (
                <span className="flex gap-1 mt-1">
                  <button
                    type="button"
                    className="zf-btn zf-btn-secondary zf-btn-sm"
                    aria-label={`Keep ${a.name} forever`}
                    disabled={busy === appKey(a)}
                    onClick={() => void keep(a)}
                  >
                    Keep
                  </button>
                  <select
                    aria-label={`Extend ${a.name}`}
                    className="input-field"
                    style={{ width: 'auto', minHeight: 30, padding: '2px 8px' }}
                    value=""
                    disabled={busy === appKey(a)}
                    onChange={(e) => void extend(a, Number(e.target.value))}
                  >
                    <option value="" disabled>
                      Extend
                    </option>
                    {KEEP_HOURS.map((h) => (
                      <option key={h} value={h}>
                        +{hoursLabel(h)}
                      </option>
                    ))}
                  </select>
                </span>
              )}
            </div>
          )}
        </div>
      ),
    },
    { key: 'ready', header: 'Ready', render: (a) => <span className="tabular-nums">{`${a.ready}/${a.replicas}`}</span> },
    {
      key: 'expose',
      header: 'Access',
      render: (a) => (
        <div onClick={(e) => e.stopPropagation()}>
          <select
            aria-label={`Exposure of ${a.name}`}
            className="input-field"
            style={{ width: 'auto', minHeight: 30, padding: '2px 8px' }}
            value={a.service_type ?? ''}
            disabled={!manage || busy === appKey(a)}
            onChange={(e) => void expose(a, e.target.value as ExposeType)}
          >
            {!a.service_type && <option value="">No Service</option>}
            <option value="ClusterIP">ClusterIP</option>
            <option value="NodePort">NodePort</option>
          </select>
          <div className="text-xs text-[var(--zf-tertiary)]">
            {a.node_port ? `node port ${a.node_port}` : a.cluster_ip ? `${a.cluster_ip}:${a.port}` : ''}
          </div>
        </div>
      ),
    },
    {
      key: 'actions',
      header: '',
      className: 'text-right whitespace-nowrap',
      render: (a) => {
        const off = !manage || busy === appKey(a)
        const button = (label: string, Icon: typeof Play, onClick: () => void, disabled = off) => (
          <button type="button" className="console-icon-btn" aria-label={`${label} ${a.name}`} title={label} onClick={onClick} disabled={disabled}>
            <Icon className="w-4 h-4" />
          </button>
        )
        return (
          <div className="inline-flex gap-1" onClick={(e) => e.stopPropagation()}>
            {button('Logs and console', ScrollText, () => setPanel({ key: appKey(a), mode: 'logs' }), false)}
            {button(a.replicas === 0 ? 'Start' : 'Stop', a.replicas === 0 ? Play : Square, () => void stopStart(a))}
            {button('Restart', RotateCw, () => void restart(a), off || a.replicas === 0)}
            {button('Scale', Scaling, () => setDialog({ kind: 'scale', app: a }))}
            {button('Edit', Pencil, () => setDialog({ kind: 'edit', app: a }))}
            {a.undo && (
              <button
                type="button"
                className="console-icon-btn"
                aria-label={`Undo last ${a.undo.action} of ${a.name}`}
                title={`Undo ${a.undo.action}:\n${a.undo.restores.join('\n')}`}
                onClick={() => setDialog({ kind: 'undo', app: a })}
                disabled={off}
              >
                <Undo2 className="w-4 h-4" />
              </button>
            )}
            {button('Delete', Trash2, () => setDialog({ kind: 'delete', app: a }))}
          </div>
        )
      },
    },
  ]

  const panelApp = panel ? apps.find((a) => appKey(a) === panel.key) : undefined
  const done = () => {
    setDialog(null)
    setCreating(false)
    void load()
  }

  return (
    <div className="space-y-6">
      <PageHeader
        eyebrow="Ops"
        title="Apps"
        description="Deploy ready-made apps or your own image, then operate them."
        onRefresh={() => void load()}
        primaryAction={
          <button type="button" className="zf-btn zf-btn-primary zf-btn-sm" onClick={() => setCreating(true)} disabled={!manage || !namespaces.length}>
            <Plus className="w-3.5 h-3.5" />
            Deploy app
          </button>
        }
      />

      {error && <ErrorBanner title="Could not load apps" headline={error} hints={['Apps needs the permissions below.']} onRetry={() => void load()} />}

      {(!manage || error) && (
        <div role="status" className="rounded-xl border px-4 py-3 text-sm bg-[var(--zf-warning-bg)] border-[var(--zf-warning-border)] text-[var(--zf-warning-text)]">
          <strong>Deploying apps is not enabled.</strong> It is off by default. With Helm, set <code>rbac.apps=true</code>;
          with the plain manifests, run <code>kubectl apply -f deploy/apps-rbac.yaml</code>.
        </div>
      )}

      <select aria-label="Namespace" className="input-field" style={{ width: 220 }} value={namespace} onChange={(e) => setNamespace(e.target.value)}>
        <option value="">All namespaces</option>
        {namespaces.map((n) => (
          <option key={n} value={n}>
            {n}
          </option>
        ))}
      </select>

      <DataTable
        columns={columns}
        rows={apps}
        getRowKey={appKey}
        loading={loading}
        onRowClick={(a) => setPanel({ key: appKey(a), mode: 'logs' })}
        emptyState={<EmptyState title="No apps" description="Apps deployed from this page appear here." />}
      />

      <ZyvorAddons />

      {panel && panelApp && (
        <AppPanel
          key={panel.key}
          app={panelApp}
          mode={panel.mode}
          onModeChange={(mode) => setPanel({ ...panel, mode })}
          onClose={() => setPanel(null)}
        />
      )}

      {creating && <AppCreateForm namespaces={namespaces} initialNamespace={namespace} onClose={() => setCreating(false)} onCreated={done} />}
      {dialog?.kind === 'scale' && <ScaleDialog app={dialog.app} onClose={() => setDialog(null)} onDone={done} />}
      {dialog?.kind === 'edit' && <EditDialog app={dialog.app} onClose={() => setDialog(null)} onDone={done} />}
      {dialog?.kind === 'undo' && <UndoDialog app={dialog.app} onClose={() => setDialog(null)} onDone={done} />}
      {dialog?.kind === 'delete' && <DeleteDialog app={dialog.app} onClose={() => setDialog(null)} onDone={done} />}

      {confirmState && (
        <ConfirmDialog
          title={confirmState.title}
          message={confirmState.message}
          confirmLabel={confirmState.confirmLabel ?? 'Confirm'}
          variant={confirmState.variant ?? 'danger'}
          onConfirm={confirmState.onConfirm}
          onCancel={cancel}
        />
      )}
    </div>
  )
}
