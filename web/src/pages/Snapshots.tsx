// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useState, useEffect, useRef } from 'react'
import { Link } from 'react-router'
import { Camera, Plus, Trash2, RotateCcw, AlertTriangle, List, GitBranch } from 'lucide-react'
import {
  listSnapshots,
  listAllSnapshots,
  createSnapshotWithRetry,
  deleteSnapshot,
  revertSnapshot,
  type VMSnapshot,
} from '../api/snapshots'
import { listVMs } from '../api/vm'
import { useConfirm } from '../hooks/useConfirm'
import { useToastContext } from '../contexts/ToastContext'
import ConfirmDialog from '../components/ConfirmDialog'
import ErrorBanner from '../components/ErrorBanner'
import { formatUserError } from '../utils/apiError'
import { toastFailure } from '../utils/toastError'
import RelativeTime from '../components/RelativeTime'
import { PageHeader, EmptyState, DataTable, type DataTableColumn } from '../components/ui'
import { buildSnapshotChain, type SnapshotNode } from '../utils/snapshotChain'
import { isLocalVM, parseVmKey, vmKey, vmLabel, vmPath, type VMKey } from '../utils/vmRef'

/** The VM a listed snapshot belongs to. */
const snapshotVM = (snap: VMSnapshot) => ({
  name: snap.vm_name,
  namespace: snap.local === false ? snap.namespace : undefined,
})

export default function Snapshots() {
  const { confirmState, confirm, cancel } = useConfirm()
  const toast = useToastContext()
  // Empty means every VM.
  const [vmName, setVmName] = useState<VMKey | ''>('')
  const [vmChoices, setVmChoices] = useState<{ key: VMKey; label: string }[]>([])
  const [vmsError, setVmsError] = useState<string | null>(null)
  const [snapshots, setSnapshots] = useState<VMSnapshot[]>([])
  const [loading, setLoading] = useState(true)
  const [loadError, setLoadError] = useState<string | null>(null)
  const [showCreateDialog, setShowCreateDialog] = useState(false)
  const [view, setView] = useState<'table' | 'chain'>('table')
  const latestLoad = useRef(0)

  const loadVMs = async () => {
    setVmsError(null)
    try {
      const vms = await listVMs()
      setVmChoices(vms.map((vm) => ({ key: vmKey(vm), label: vmLabel(vm) })).sort((a, b) => a.label.localeCompare(b.label)))
    } catch (error) {
      setVmsError(formatUserError(error))
    }
  }

  // One request either way: the all-VMs list, or the selected VM's list.
  const loadSnapshots = async () => {
    const load = ++latestLoad.current
    setLoading(true)
    setLoadError(null)
    try {
      const data = vmName ? await listSnapshots(vmName) : await listAllSnapshots()
      if (load === latestLoad.current) setSnapshots(data)
    } catch (error) {
      if (load !== latestLoad.current) return
      setSnapshots([])
      setLoadError(formatUserError(error))
      toastFailure(toast, 'Failed to load snapshots', error)
    } finally {
      if (load === latestLoad.current) setLoading(false)
    }
  }

  useEffect(() => {
    void loadVMs()
  }, [])

  useEffect(() => {
    void loadSnapshots()
  }, [vmName])

  const selectVM = (name: VMKey | '') => {
    setSnapshots([])
    setShowCreateDialog(false)
    setVmName(name)
  }

  const handleDelete = async (snap: VMSnapshot) => {
    if (!await confirm('Delete Snapshot', `Delete snapshot "${snap.name}" of ${snap.vm_name}? Reverting to it will no longer be possible.`, { variant: 'danger', confirmLabel: 'Delete' })) return
    try {
      await deleteSnapshot(vmName || vmKey(snapshotVM(snap)), snap.id)
      toast.success('Snapshot deleted')
      await loadSnapshots()
    } catch (error) {
      toastFailure(toast, 'Failed to delete snapshot', error)
    }
  }

  const handleRevert = async (snap: VMSnapshot) => {
    if (!await confirm('Revert Snapshot', `Revert ${snap.vm_name} to snapshot "${snap.name}"? The VM must be stopped.`, { confirmLabel: 'Revert', variant: 'warning' })) return
    try {
      await revertSnapshot(vmName || vmKey(snapshotVM(snap)), snap.id)
      toast.success('Successfully reverted to snapshot')
    } catch (error) {
      toastFailure(toast, 'Failed to revert snapshot', error)
    }
  }

  const byId = (id: string) => snapshots.find((s) => s.id === id)
  // A chain only makes sense within one VM.
  const shownView = vmName ? view : 'table'

  const vmColumn: DataTableColumn<VMSnapshot> = {
    key: 'vm',
    header: 'VM',
    sortable: true,
    sortValue: (snap) => snap.vm_name,
    render: (snap) => (
      <Link to={vmPath(snapshotVM(snap))} className="text-sm text-[var(--zf-link)] hover:underline">
        {vmLabel({ ...snapshotVM(snap), local: isLocalVM(snap) })}
      </Link>
    ),
  }

  const snapshotColumns: DataTableColumn<VMSnapshot>[] = [
    {
      key: 'name',
      header: 'Name',
      sortable: true,
      sortValue: (snap) => snap.name,
      render: (snap) => (
        <div className="flex items-center gap-2">
          <Camera className="w-4 h-4 text-[var(--zf-link)]" />
          <span className="font-medium">{snap.name}</span>
          {snap.warning && (
            <span title={snap.warning}>
              <AlertTriangle className="w-3.5 h-3.5 text-[var(--zf-warning)] shrink-0" />
            </span>
          )}
        </div>
      ),
    },
    { key: 'type', header: 'Type', sortable: true, sortValue: (snap) => snap.snapshot_type, render: (snap) => <span className="text-sm text-[var(--zf-muted)]">{snap.snapshot_type}</span> },
    { key: 'description', header: 'Description', render: (snap) => <span className="text-sm text-[var(--zf-muted)]">{snap.description || '-'}</span> },
    {
      key: 'created',
      header: 'Created',
      sortable: true,
      sortValue: (snap) => (snap.created ? Date.parse(snap.created) || 0 : 0),
      render: (snap) => (
        <span className="text-sm text-[var(--zf-muted)]">
          <RelativeTime date={snap.created} />
        </span>
      ),
    },
    {
      key: 'actions',
      header: 'Actions',
      render: (snap) => (
        <div className="flex items-center gap-2">
          <button type="button" onClick={() => void handleRevert(snap)} className="p-2 hover:bg-[var(--zf-hover-tint)] rounded transition" title="Revert to snapshot" aria-label={`Revert to snapshot ${snap.name}`}>
            <RotateCcw className="w-4 h-4 text-[var(--zf-warning)]" />
          </button>
          <button type="button" onClick={() => void handleDelete(snap)} className="p-2 hover:bg-[var(--zf-hover-tint)] rounded transition" title="Delete snapshot" aria-label={`Delete snapshot ${snap.name}`}>
            <Trash2 className="w-4 h-4 text-[var(--zf-danger)]" />
          </button>
        </div>
      ),
    },
  ]

  const createButton = (
    <button type="button" className="zf-btn zf-btn-primary zf-btn-sm" onClick={() => setShowCreateDialog(true)}>
      Create snapshot
    </button>
  )

  return (
    <div>
      {loadError && (
        <ErrorBanner
          title="Could not load snapshots"
          headline={loadError}
          onRetry={loadSnapshots}
        />
      )}
      {vmsError && (
        <ErrorBanner
          title="Could not load the VM list"
          headline={vmsError}
          onRetry={loadVMs}
        />
      )}
      <PageHeader title="VM Snapshots" description="Create and manage VM snapshots" />

      <div className="zf-panel p-6 mb-8">
        <div className="flex items-center gap-4">
          <div className="flex-1">
            <label htmlFor="snapshot-vm-name" className="block text-sm font-medium mb-2">Virtual machine</label>
            <select
              id="snapshot-vm-name"
              value={vmName}
              onChange={(e) => selectVM(e.target.value as VMKey | '')}
              className="w-full bg-[var(--zf-surface)] border border-[var(--zf-hairline)] rounded px-4 py-2"
            >
              <option value="">All VMs</option>
              {vmChoices.map(({ key, label }) => (
                <option key={key} value={key}>{label}</option>
              ))}
            </select>
          </div>
          <button type="button" onClick={() => void loadSnapshots()} disabled={loading} className="zf-btn zf-btn-ghost mt-7">
            Refresh
          </button>
          <button type="button" onClick={() => setShowCreateDialog(true)} disabled={!vmName} title={vmName ? undefined : 'Choose a VM first'} className="zf-btn zf-btn-primary mt-7">
            <Plus className="w-4 h-4" />
            Create
          </button>
        </div>
        {!vmName && <p className="text-xs text-[var(--zf-muted)] mt-2">Choose a VM to create a snapshot or see its chain.</p>}
      </div>

      {showCreateDialog && vmName && (
        <div className="mb-8">
          <CreateSnapshotDialog
            vmName={vmName}
            onClose={() => setShowCreateDialog(false)}
            onCreated={loadSnapshots}
          />
        </div>
      )}

      {vmName && (
        <div className="flex justify-end mb-3" role="group" aria-label="Snapshot view">
          <button
            type="button"
            className={`zf-btn zf-btn-sm ${view === 'table' ? 'zf-btn-primary' : 'zf-btn-ghost'}`}
            aria-pressed={view === 'table'}
            onClick={() => setView('table')}
          >
            <List className="w-4 h-4" /> Table
          </button>
          <button
            type="button"
            className={`zf-btn zf-btn-sm ml-2 ${view === 'chain' ? 'zf-btn-primary' : 'zf-btn-ghost'}`}
            aria-pressed={view === 'chain'}
            onClick={() => setView('chain')}
          >
            <GitBranch className="w-4 h-4" /> Chain
          </button>
        </div>
      )}

      {shownView === 'chain' && !loadError && (
        <div className="zf-panel p-6">
          {snapshots.length === 0 ? (
            <div className="text-center text-[var(--zf-muted)]">
              {loading ? 'Loading snapshots…' : 'No snapshots found for this VM.'}
            </div>
          ) : (
            <SnapshotChainView
              nodes={buildSnapshotChain(snapshots)}
              onRevert={(id) => { const snap = byId(id); if (snap) void handleRevert(snap) }}
              onDelete={(id) => { const snap = byId(id); if (snap) void handleDelete(snap) }}
            />
          )}
        </div>
      )}

      {shownView === 'table' && !loadError && (
        <div className="zf-panel overflow-hidden">
          <DataTable
            columns={vmName ? snapshotColumns : [vmColumn, ...snapshotColumns]}
            rows={snapshots}
            getRowKey={(snap) => `${snap.namespace ?? ''}/${snap.vm_name}/${snap.id}`}
            filterText={(snap) => [snap.vm_name, snap.name, snap.description, snap.snapshot_type]}
            filterPlaceholder="Filter snapshots…"
            loading={loading}
            bordered={false}
            emptyState={
              <EmptyState
                icon={<Camera className="w-8 h-8" />}
                title={vmName ? `No snapshots for ${parseVmKey(vmName).name} yet` : 'No snapshots yet'}
                description="A snapshot captures the VM's disk state so you can revert to it later."
                action={vmName ? createButton : undefined}
              />
            }
          />
        </div>
      )}

      {confirmState && (
        <ConfirmDialog
          title={confirmState.title}
          message={confirmState.message}
          confirmLabel={confirmState.confirmLabel ?? 'Delete'}
          variant={confirmState.variant ?? 'danger'}
          requireText={confirmState.requireText}
          onConfirm={confirmState.onConfirm}
          onCancel={cancel}
        />
      )}
    </div>
  )
}

function CreateSnapshotDialog({
  vmName,
  onClose,
  onCreated,
}: {
  vmName: VMKey
  onClose: () => void
  onCreated: () => void
}) {
  const toast = useToastContext()
  const [name, setName] = useState('')
  const [description, setDescription] = useState('')
  const [snapshotType, setSnapshotType] = useState<'Disk' | 'Full'>('Disk')
  const [submitting, setSubmitting] = useState(false)

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    setSubmitting(true)
    try {
      await createSnapshotWithRetry(vmName, {
        name,
        description: description || undefined,
        snapshot_type: snapshotType,
      })
      toast.success(
        snapshotType === 'Full'
          ? `Full snapshot '${name}' created`
          : `Snapshot '${name}' created`,
      )
      onCreated()
      onClose()
    } catch (error) {
      toastFailure(toast, 'Failed to create snapshot', error)
    } finally {
      setSubmitting(false)
    }
  }

  return (
    <div className="bg-[var(--zf-surface)] border border-[var(--zf-hairline)] rounded-xl p-5 space-y-4">
      <h3 className="text-sm font-semibold text-[var(--zf-ink)]">Create Snapshot</h3>
      <form onSubmit={(e) => void handleSubmit(e)} className="space-y-4">
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          <div>
            <label className="block text-xs font-medium text-[var(--zf-muted)] mb-1.5">Snapshot Name</label>
            <input
              type="text"
              value={name}
              onChange={(e) => setName(e.target.value)}
              className="input-field text-sm"
              required
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-[var(--zf-muted)] mb-1.5">Description</label>
            <input
              type="text"
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              className="input-field text-sm"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-[var(--zf-muted)] mb-1.5">Type</label>
            <select
              value={snapshotType}
              onChange={(e) => setSnapshotType(e.target.value as 'Disk' | 'Full')}
              className="input-field text-sm"
            >
              <option value="Disk">Disk</option>
              <option value="Full">Full</option>
            </select>
          </div>
        </div>
        <div className="flex gap-2">
          <button type="submit" disabled={submitting || !name} className="zf-btn zf-btn-primary zf-btn-sm">
            {submitting ? 'Creating…' : 'Create'}
          </button>
          <button type="button" onClick={onClose} className="zf-btn zf-btn-ghost zf-btn-sm">Cancel</button>
        </div>
      </form>
    </div>
  )
}

function SnapshotChainView({
  nodes,
  onRevert,
  onDelete,
}: {
  nodes: SnapshotNode[]
  onRevert: (id: string) => void
  onDelete: (id: string) => void
}) {
  return (
    <ol className="space-y-3" aria-label="Snapshot chain">
      {nodes.map((node) => (
        <li key={node.snapshot.id}>
          <div
            className="flex items-center gap-3 rounded-lg border border-[var(--zf-hairline)] bg-[var(--zf-surface)] px-4 py-3"
            style={{ marginLeft: `${node.depth * 1.5}rem` }}
          >
            <Camera className="w-4 h-4 text-[var(--zf-link)] shrink-0" aria-hidden="true" />
            <div className="min-w-0 flex-1">
              <div className="font-medium truncate">
                {node.snapshot.name}
                <span className="ml-2 text-xs text-[var(--zf-muted)]">{node.snapshot.snapshot_type}</span>
              </div>
              <div className="text-xs text-[var(--zf-muted)]">
                <RelativeTime date={node.snapshot.created} />
                {node.snapshot.description ? ` · ${node.snapshot.description}` : ''}
              </div>
            </div>
            <button type="button" onClick={() => onRevert(node.snapshot.id)} className="p-2 hover:bg-[var(--zf-hover-tint)] rounded transition" aria-label={`Revert to ${node.snapshot.name}`}>
              <RotateCcw className="w-4 h-4 text-[var(--zf-warning)]" />
            </button>
            <button type="button" onClick={() => onDelete(node.snapshot.id)} className="p-2 hover:bg-[var(--zf-hover-tint)] rounded transition" aria-label={`Delete ${node.snapshot.name}`}>
              <Trash2 className="w-4 h-4 text-[var(--zf-danger)]" />
            </button>
          </div>
          {node.children.length > 0 && (
            <div className="mt-3 border-l border-[var(--zf-hairline)]" style={{ marginLeft: `${node.depth * 1.5 + 0.75}rem`, paddingLeft: '0.75rem' }}>
              <SnapshotChainView nodes={node.children} onRevert={onRevert} onDelete={onDelete} />
            </div>
          )}
        </li>
      ))}
    </ol>
  )
}
