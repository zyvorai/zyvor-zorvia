// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useEffect, useState, useMemo, useCallback } from 'react'
import { cpuCount, memoryLabel } from '../utils/vmSize'
import { retryWithBackoff } from '../utils/retry'
import { Link, useNavigate } from 'react-router'
import { listVMs, startVM, stopVM, deleteVM, disksLeftNote, VM } from '../api/vm'
import { createBackup } from '../api/backup'
import { Search, X, Tag, Layers, Monitor, LayoutGrid, List, Play, Square, MoreVertical, CheckSquare, Trash2, Archive, Plus, Upload, BookOpen } from 'lucide-react'
import VMCard from '../components/VMCard'
import TagEditor, { getTagColor } from '../components/TagEditor'
import { PageHeader, EmptyState, StatusBadge, DataTable, type DataTableColumn } from '../components/ui'
import ErrorBanner from '../components/ErrorBanner'
import { formatUserError } from '../utils/apiError'
import { toastFailure } from '../utils/toastError'
import { hintsForError } from '../utils/daemonHints'
import { SkeletonCard } from '../components/Skeleton'
import { useVMActions } from '../hooks/useVMActions'
import { useStopConfirm } from '../hooks/useStopConfirm'
import { useToastContext } from '../contexts/ToastContext'
import ReadOnlyNotice from '../components/ReadOnlyNotice'
import { usePermissions } from '../hooks/usePermissions'
import ConfirmDialog from '../components/ConfirmDialog'
import CopyButton from '../components/CopyButton'
import { Sparkline } from '../components/charts/Sparkline'
import { useCpuTrends } from '../hooks/useCpuTrends'
import '../styles/vmlist.css'
import { inNamespace, isLocalVM, vmKey, vmLabel, vmPath, type VMKey } from '../utils/vmRef'

type ViewMode = 'grid' | 'table'
type StateFilter = 'all' | VM['state']

const STATE_CHIPS: { state: VM['state']; label: string }[] = [
  { state: 'running', label: 'Running' },
  { state: 'starting', label: 'Starting' },
  { state: 'stopping', label: 'Stopping' },
  { state: 'paused', label: 'Paused' },
  { state: 'stopped', label: 'Stopped' },
  { state: 'failed', label: 'Failed' },
  { state: 'unknown', label: 'Unknown' },
]

function VMRowActions({ vm, onUpdate, canWrite }: { vm: VM; onUpdate: () => void; canWrite: boolean }) {
  const { handleStart, handleStop, stopDialog } = useVMActions(vmKey(vm), onUpdate)

  if (!canWrite) {
    return (
      <Link to={vmPath(vm)} className="text-xs text-[var(--zf-link)] hover:text-[var(--zf-link-hover)]">
        View
      </Link>
    )
  }

  return (
    <div className="flex items-center gap-1 opacity-0 group-hover:opacity-100 focus-within:opacity-100 [@media(hover:none)]:opacity-100 transition-opacity">
      {vm.state === 'stopped' || vm.state === 'failed' ? (
        <button onClick={handleStart} className="p-1.5 rounded-md text-[var(--zf-success-text)] hover:bg-[var(--zf-success-bg)] transition-colors" title="Start" aria-label={`Start ${vmLabel(vm)}`}>
          <Play className="w-3.5 h-3.5" />
        </button>
      ) : (
        <button onClick={handleStop} className="p-1.5 rounded-md text-[var(--zf-danger)] hover:bg-[var(--zf-danger-bg)] transition-colors" title="Stop" aria-label={`Stop ${vmLabel(vm)}`}>
          <Square className="w-3.5 h-3.5" />
        </button>
      )}
      <Link to={vmPath(vm)} className="p-1.5 rounded-md text-[var(--zf-muted)] hover:text-[var(--zf-ink)] hover:bg-[var(--zf-hover-tint)] transition-colors" title="Details" aria-label={`Details for ${vmLabel(vm)}`}>
        <MoreVertical className="w-3.5 h-3.5" />
      </Link>
      {stopDialog}
    </div>
  )
}

export default function VMList() {
  const [vms, setVMs] = useState<VM[]>([])
  const [loading, setLoading] = useState(true)
  const [loadError, setLoadError] = useState<string | null>(null)
  const [refreshError, setRefreshError] = useState<string | null>(null)
  const [searchQuery, setSearchQuery] = useState('')
  const [selectedTags, setSelectedTags] = useState<string[]>([])
  const [stateFilter, setStateFilter] = useState<StateFilter>('all')
  const [namespaceFilter, setNamespaceFilter] = useState('')
  const [groupByTags, setGroupByTags] = useState(false)
  const [selectedVMs, setSelectedVMs] = useState<Set<VMKey>>(new Set())
  const [bulkAction, setBulkAction] = useState<'delete' | null>(null)
  const [deleteDisks, setDeleteDisks] = useState(false)
  const [bulkLoading, setBulkLoading] = useState(false)
  const [tagEditorVM, setTagEditorVM] = useState<VM | null>(null)
  const toast = useToastContext()
  const { confirmStop, stopDialog } = useStopConfirm()
  const { canWrite, canAdmin } = usePermissions()
  const [viewMode, setViewMode] = useState<ViewMode>(() => {
    return (localStorage.getItem('vm-view-mode') as ViewMode) || 'grid'
  })

  useEffect(() => { loadVMs() }, [])
  useEffect(() => { localStorage.setItem('vm-view-mode', viewMode) }, [viewMode])

  const loadVMs = async () => {
    try {
      const data = await retryWithBackoff(() => listVMs(), { attempts: 3 })
      setVMs(data)
      setLoadError(null)
      setRefreshError(null)
    } catch (error) {
      const msg = formatUserError(error)
      setVMs((prev) => {
        if (prev.length === 0) {
          setLoadError(msg)
          toastFailure(toast, 'Failed to load virtual machines', error)
        } else {
          setRefreshError(msg)
        }
        return prev
      })
    } finally {
      setLoading(false)
    }
  }

  const allTags = useMemo(
    () => Array.from(new Set(vms.flatMap((vm) => vm.tags || []))).sort(),
    [vms]
  )

  const namespaces = useMemo(
    () => Array.from(new Set(vms.flatMap((vm) => (vm.namespace ? [vm.namespace] : [])))).sort(),
    [vms]
  )
  // A namespace whose last VM went away must not leave the list silently empty.
  const activeNamespace = namespaces.includes(namespaceFilter) ? namespaceFilter : ''

  const filteredVMs = useMemo(() => {
    return vms.filter((vm) => {
      const q = searchQuery.toLowerCase()
      const matchesSearch =
        !q ||
        vm.name.toLowerCase().includes(q) ||
        (vm.namespace ?? '').includes(q) ||
        vm.image.toLowerCase().includes(q) ||
        vm.state.toLowerCase().includes(q) ||
        (vm.tags && vm.tags.some(tag => tag.toLowerCase().includes(q)))
      const matchesTags =
        selectedTags.length === 0 ||
        (vm.tags && selectedTags.every(tag => vm.tags!.includes(tag)))
      const matchesState = stateFilter === 'all' || vm.state === stateFilter
      const matchesNamespace = !activeNamespace || vm.namespace === activeNamespace
      return matchesSearch && matchesTags && matchesState && matchesNamespace
    })
  }, [vms, searchQuery, selectedTags, stateFilter, activeNamespace])

  const groupedVMs = useMemo(() => {
    if (!groupByTags) return {}
    const groups: Record<string, VM[]> = {}
    filteredVMs.forEach((vm) => {
      if (vm.tags && vm.tags.length > 0) {
        vm.tags.forEach((tag) => {
          if (!groups[tag]) groups[tag] = []
          groups[tag].push(vm)
        })
      } else {
        if (!groups['Untagged']) groups['Untagged'] = []
        groups['Untagged'].push(vm)
      }
    })
    return groups
  }, [filteredVMs, groupByTags])

  const toggleTag = (tag: string) => {
    setSelectedTags((prev) =>
      prev.includes(tag) ? prev.filter((t) => t !== tag) : [...prev, tag]
    )
  }

  const toggleSelect = useCallback((name: VMKey) => {
    setSelectedVMs((prev) => {
      const next = new Set(prev)
      if (next.has(name)) next.delete(name)
      else next.add(name)
      return next
    })
  }, [])

  const selectAll = () => {
    if (selectedVMs.size === filteredVMs.length) {
      setSelectedVMs(new Set())
    } else {
      setSelectedVMs(new Set(filteredVMs.map(vmKey)))
    }
  }

  const clearSelection = () => setSelectedVMs(new Set())

  const bulkStart = async () => {
    setBulkLoading(true)
    const stopped = vms.filter((vm) => selectedVMs.has(vmKey(vm)) && vm.state === 'stopped')
    const results = await Promise.allSettled(stopped.map((vm) => startVM(vmKey(vm))))
    const ok = results.filter((r) => r.status === 'fulfilled').length
    toast.success(`Started ${ok} VM${ok !== 1 ? 's' : ''}`)
    clearSelection()
    setBulkLoading(false)
    loadVMs()
  }

  const bulkStop = async () => {
    const running = vms.filter((vm) => selectedVMs.has(vmKey(vm)) && vm.state === 'running')
    if (running.length && !(await confirmStop(running.map(vmLabel)))) return
    setBulkLoading(true)
    const results = await Promise.allSettled(running.map((vm) => stopVM(vmKey(vm))))
    const ok = results.filter((r) => r.status === 'fulfilled').length
    toast.success(`Stopped ${ok} VM${ok !== 1 ? 's' : ''}`)
    clearSelection()
    setBulkLoading(false)
    loadVMs()
  }

  const bulkBackup = async () => {
    setBulkLoading(true)
    // Backups exist only in the server's own namespace; a same-named VM there is a different one.
    const chosen = vms.filter((vm) => selectedVMs.has(vmKey(vm)))
    const local = chosen.filter(isLocalVM)
    const results = await Promise.allSettled(local.map((vm) => createBackup({ vm_name: vm.name, backup_type: 'full' })))
    const ok = results.filter((r) => r.status === 'fulfilled').length
    const skipped = chosen.length - local.length
    toast.success(`Backup started for ${ok} VM${ok !== 1 ? 's' : ''}${skipped ? `; ${skipped} outside the server's namespace skipped` : ''}`)
    clearSelection()
    setBulkLoading(false)
  }

  const bulkDelete = async () => {
    const withDisks = deleteDisks
    setDeleteDisks(false)
    setBulkAction(null)
    setBulkLoading(true)
    const names = Array.from(selectedVMs)
    const results = await Promise.allSettled(names.map((n) => deleteVM(n, withDisks)))
    const note = disksLeftNote(results.flatMap((r) => (r.status === 'fulfilled' ? [r.value] : [])))
    const ok = results.filter((r) => r.status === 'fulfilled').length
    const failed = names.length - ok
    if (failed > 0) {
      toast.error(`Deleted ${ok} of ${names.length} VMs; ${failed} failed. They stay selected so you can retry.${note}`)
      setSelectedVMs(new Set(names.filter((_, i) => results[i].status === 'rejected')))
      setBulkLoading(false)
      return
    }
    toast.success(`Deleted ${ok} VM${ok !== 1 ? 's' : ''}.${note}`)
    clearSelection()
    setBulkLoading(false)
    loadVMs()
  }

  const selectedCount = selectedVMs.size
  const selectedRunning = vms.filter((vm) => selectedVMs.has(vmKey(vm)) && vm.state === 'running').length
  const selectedStopped = vms.filter((vm) => selectedVMs.has(vmKey(vm)) && vm.state === 'stopped').length

  const stateCounts = useMemo(() => {
    const counts: Partial<Record<VM['state'], number>> = {}
    vms.forEach((vm) => { counts[vm.state] = (counts[vm.state] ?? 0) + 1 })
    return counts
  }, [vms])

  const failed = vms.filter((vm) => vm.state === 'failed')
  // A lone selection is confirmed by typing its name, with the namespace when it is elsewhere.
  const only = vms.find((vm) => selectedVMs.has(vmKey(vm)))
  const onlyText = only && (isLocalVM(only) ? only.name : `${only.namespace}/${only.name}`)
  const summary = [
    `${vms.length} ${vms.length === 1 ? 'machine' : 'machines'}`,
    `${stateCounts.running ?? 0} running`,
    ...(failed.length ? [`${failed.length} failed`] : []),
  ].join(' · ')

  if (loading) {
    return (
      <div>
        <PageHeader title="Virtual Machines" />
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {Array.from({ length: 6 }).map((_, i) => (<SkeletonCard key={i} />))}
        </div>
      </div>
    )
  }

  return (
    <div>
      {loadError && (
        <ErrorBanner
          title="Could not load virtual machines"
          headline={loadError}
          hints={hintsForError(loadError, 'vm')}
          onRetry={() => { setLoading(true); void loadVMs() }}
          tone="red"
        />
      )}
      {!loadError && refreshError && (
        <ErrorBanner
          title="Could not refresh virtual machines"
          headline={refreshError}
          onRetry={() => void loadVMs()}
          tone="amber"
        />
      )}
      {!canWrite && <ReadOnlyNotice />}
      <PageHeader
        title="Virtual Machines"
        eyebrow="Compute"
        description={vms.length > 0 ? summary : 'List, start, stop, and manage the fleet.'}
        onRefresh={() => { setLoading(true); void loadVMs() }}
        refreshing={loading}
        actions={
          canWrite ? (
            <Link to="/app/create" className="zf-btn zf-btn-primary">
              <Plus className="w-4 h-4" />
              Create VM
            </Link>
          ) : undefined
        }
      />

      {failed.length > 0 && (
        <section className="zf-panel zv-attention" aria-label="One thing to do">
          <div>
            <div className="zv-kicker">One thing to do</div>
            <h2>{failed.length === 1 ? `${vmLabel(failed[0])} has failed` : `${failed.length} machines have failed`}</h2>
            <p>
              {failed.length === 1
                ? failed[0].last_error || 'Open it to see what happened.'
                : failed.map(vmLabel).join(', ')}
            </p>
          </div>
          {failed.length === 1 ? (
            <Link to={vmPath(failed[0])} className="zf-btn zf-btn-primary">
              Open machine
            </Link>
          ) : (
            <button type="button" className="zf-btn zf-btn-primary" onClick={() => { setSearchQuery(''); setSelectedTags([]); setNamespaceFilter(''); setStateFilter('failed') }}>
              Show them
            </button>
          )}
        </section>
      )}

      {vms.length > 0 && (
        <div className="zv-toolbar">
          <div className="zv-search">
            <Search className="zv-search-icon" aria-hidden />
            <input
              type="text"
              placeholder="Search by name, image, state or tag"
              aria-label="Search virtual machines"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              className="zv-search-input"
            />
            {searchQuery && (
              <button type="button" onClick={() => setSearchQuery('')} className="zv-search-clear" aria-label="Clear search">
                <X className="w-3.5 h-3.5" />
              </button>
            )}
          </div>

          <div className="zv-chips" role="group" aria-label="Filter by state">
            <button type="button" className="zv-chip" aria-pressed={stateFilter === 'all'} onClick={() => setStateFilter('all')}>
              All <b>{vms.length}</b>
            </button>
            {STATE_CHIPS.filter((c) => stateCounts[c.state]).map((c) => (
              <button
                key={c.state}
                type="button"
                className="zv-chip"
                data-state={c.state}
                aria-pressed={stateFilter === c.state}
                onClick={() => setStateFilter(stateFilter === c.state ? 'all' : c.state)}
              >
                <i aria-hidden /> {c.label} <b>{stateCounts[c.state]}</b>
              </button>
            ))}
          </div>

          <div className="zv-tools">
            {namespaces.length > 1 && (
              <select
                value={activeNamespace}
                onChange={(e) => setNamespaceFilter(e.target.value)}
                aria-label="Filter by namespace"
                className="input-field text-sm w-auto py-1.5"
              >
                <option value="">All namespaces</option>
                {namespaces.map((ns) => (<option key={ns} value={ns}>{ns}</option>))}
              </select>
            )}
            {filteredVMs.length > 1 && (
              <button
                type="button"
                onClick={selectAll}
                className="zv-tool"
                aria-label={selectedVMs.size === filteredVMs.length ? 'Deselect all' : 'Select all'}
                aria-pressed={selectedVMs.size === filteredVMs.length}
              >
                <CheckSquare className="w-4 h-4" />
                <span>{selectedVMs.size === filteredVMs.length ? 'Deselect all' : 'Select all'}</span>
              </button>
            )}
            <button type="button" onClick={() => setGroupByTags(!groupByTags)} className="zv-tool" aria-label="Group by tag" aria-pressed={groupByTags}>
              <Layers className="w-4 h-4" />
              <span>Group</span>
            </button>
            <div className="zv-seg" role="group" aria-label="View">
              <button type="button" onClick={() => setViewMode('grid')} aria-pressed={viewMode === 'grid'} title="Grid view" aria-label="Grid view">
                <LayoutGrid className="w-4 h-4" />
              </button>
              <button type="button" onClick={() => setViewMode('table')} aria-pressed={viewMode === 'table'} title="Table view" aria-label="Table view">
                <List className="w-4 h-4" />
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Tag Filter */}
      {allTags.length > 0 && (
        <div className="mb-5">
          <div className="flex items-center gap-2 flex-wrap">
            <Tag className="w-3.5 h-3.5 text-[var(--zf-muted)]" />
            {allTags.map((tag) => {
              const isSelected = selectedTags.includes(tag)
              const vmCount = vms.filter((vm) => vm.tags?.includes(tag)).length
              return (
                <button
                  key={tag}
                  onClick={() => toggleTag(tag)}
                  aria-pressed={isSelected}
                  className={`zf-chip ${isSelected ? 'zf-chip-active' : ''}`}
                >
                  {tag}<span className={isSelected ? 'ml-1 text-[var(--zf-ink)]/60' : 'ml-1 text-[var(--zf-muted)]'}>{vmCount}</span>
                </button>
              )
            })}
            {selectedTags.length > 0 && (
              <button onClick={() => setSelectedTags([])} className="text-xs text-[var(--zf-link)] hover:text-[var(--zf-link-hover)] ml-1 transition-colors">Clear</button>
            )}
          </div>
        </div>
      )}

      {/* Content */}
      {vms.length === 0 ? (
        <div className="bg-[var(--zf-canvas)] rounded-xl border border-[var(--zf-hairline)]">
          <EmptyState
            icon={<Monitor className="w-16 h-16" />}
            title="Welcome to your fleet"
            description="No virtual machines in the namespace Zorvia manages; VMs in other namespaces are not listed. Create one, bring existing machines over, or read the quick start."
            action={
              <div className="zv-firstrun">
                <Link to="/app/create" className="zf-btn zf-btn-primary">
                  <Plus className="w-4 h-4" />
                  Create VM
                </Link>
                <Link to="/app/batch-import" className="zf-btn zf-btn-ghost">
                  <Upload className="w-4 h-4" />
                  Import VMs
                </Link>
                <a href="https://zyvorai.github.io/zyvor-zorvia/docs/LAB" target="_blank" rel="noopener noreferrer" className="zf-btn zf-btn-ghost">
                  <BookOpen className="w-4 h-4" />
                  Docs
                </a>
              </div>
            }
          />
        </div>
      ) : filteredVMs.length === 0 ? (
        <div className="bg-[var(--zf-canvas)] rounded-xl border border-[var(--zf-hairline)]">
          <EmptyState icon={<Search className="w-12 h-12" />} title="No matching VMs" description="Try adjusting your search or filters" />
        </div>
      ) : groupByTags ? (
        <div className="space-y-8">
          {Object.entries(groupedVMs).map(([tag, vmsInGroup]) => (
            <div key={tag}>
              <div className="flex items-center gap-3 mb-3">
                <span className={`px-3 py-1.5 rounded-md text-sm font-medium ${getTagColor(tag)} text-[var(--zf-ink)]/90`}>{tag}</span>
                <span className="text-sm text-[var(--zf-muted)]">{vmsInGroup.length} {vmsInGroup.length === 1 ? 'VM' : 'VMs'}</span>
              </div>
              {viewMode === 'grid' ? (
                <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-5">
                  {vmsInGroup.map((vm) => (<VMCard key={`${tag}-${vmKey(vm)}`} vm={vm} onUpdate={loadVMs} onManageTags={() => setTagEditorVM(vm)} />))}
                </div>
              ) : (
                <VMTable vms={vmsInGroup} onUpdate={loadVMs} selectedVMs={selectedVMs} onSelect={toggleSelect} canWrite={canWrite} />
              )}
            </div>
          ))}
        </div>
      ) : viewMode === 'grid' ? (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-5">
          {filteredVMs.map((vm) => (<VMCard key={vmKey(vm)} vm={vm} onUpdate={loadVMs} onManageTags={() => setTagEditorVM(vm)} />))}
        </div>
      ) : (
        <VMTable vms={filteredVMs} onUpdate={loadVMs} selectedVMs={selectedVMs} onSelect={toggleSelect} canWrite={canWrite} />
      )}

      {tagEditorVM && (
        <TagEditor
          vmName={vmKey(tagEditorVM)}
          currentTags={tagEditorVM.tags || []}
          onClose={() => setTagEditorVM(null)}
          onSuccess={loadVMs}
        />
      )}

      {/* Bulk Action Bar */}
      {canWrite && selectedCount > 0 && (
        <div className="fixed bottom-6 left-1/2 -translate-x-1/2 z-40 animate-slide-in">
          <div className="flex items-center gap-3 bg-[var(--zf-canvas)] border border-[var(--zf-hairline)] rounded-xl px-5 py-3">
            <span className="text-sm font-medium text-[var(--zf-ink)] tabular-nums">{selectedCount} selected</span>
            <div className="w-px h-5 bg-[var(--zf-hairline)]" />
            {selectedStopped > 0 && (
              <button
                onClick={bulkStart}
                disabled={bulkLoading}
                className="zf-btn zf-btn-success zf-btn-sm"
              >
                <Play className="w-3.5 h-3.5" />
                Start {selectedStopped}
              </button>
            )}
            {selectedRunning > 0 && (
              <button
                onClick={bulkStop}
                disabled={bulkLoading}
                className="zf-btn zf-btn-danger zf-btn-sm"
              >
                <Square className="w-3.5 h-3.5" />
                Stop {selectedRunning}
              </button>
            )}
            <button
              onClick={bulkBackup}
              disabled={bulkLoading}
              className="zf-btn zf-btn-soft zf-btn-sm"
            >
              <Archive className="w-3.5 h-3.5" />
              Backup {selectedCount}
            </button>
            {canAdmin && (
            <button
              onClick={() => setBulkAction('delete')}
              disabled={bulkLoading}
              className="zf-btn zf-btn-danger zf-btn-sm"
            >
              <Trash2 className="w-3.5 h-3.5" />
              Delete
            </button>
            )}
            <div className="w-px h-5 bg-[var(--zf-hairline)]" />
            <button
              onClick={clearSelection}
              className="text-xs text-[var(--zf-muted)] hover:text-[var(--zf-ink)] transition-colors"
            >
              Cancel
            </button>
          </div>
        </div>
      )}

      {stopDialog}

      {bulkAction === 'delete' && (
        <ConfirmDialog
          title={`Delete ${selectedCount} Virtual Machine${selectedCount !== 1 ? 's' : ''}`}
          message={`Are you sure you want to delete ${selectedCount === 1 && only ? `VM '${only.name}'${inNamespace(only)}` : `${selectedCount} VM${selectedCount !== 1 ? 's' : ''}`}? This action cannot be undone.`}
          confirmLabel={`Delete ${selectedCount} VM${selectedCount !== 1 ? 's' : ''}`}
          variant="danger"
          requireText={selectedCount === 1 ? onlyText : `delete ${selectedCount} VMs`}
          option={{ label: 'Also delete their disks and the data on them', checked: deleteDisks, onChange: setDeleteDisks }}
          onConfirm={bulkDelete}
          onCancel={() => {
            setDeleteDisks(false)
            setBulkAction(null)
          }}
        />
      )}
    </div>
  )
}

function VMTable({ vms, onUpdate, selectedVMs, onSelect, canWrite }: { vms: VM[]; onUpdate: () => void; selectedVMs: Set<VMKey>; onSelect: (name: VMKey) => void; canWrite: boolean }) {
  const navigate = useNavigate()
  const trends = useCpuTrends(vms)

  const columns = useMemo<DataTableColumn<VM>[]>(
    () => [
      {
        key: 'name',
        header: 'Name',
        sortable: true,
        sortValue: (vm) => vm.name.toLowerCase(),
        render: (vm) => (
          <div className="group/name min-w-0">
            <div className="flex items-center gap-1">
              <Link to={vmPath(vm)} className="font-semibold text-[var(--zf-ink)] hover:text-[var(--zf-link)] transition-colors">
                {vm.name}
              </Link>
              <CopyButton text={vm.name} iconOnly className="opacity-0 group-hover/name:opacity-100 focus-visible:opacity-100" successMessage="VM name copied" />
            </div>
            <p className="text-xs text-[var(--zf-muted)] truncate max-w-[16rem]">{vm.image}</p>
          </div>
        ),
      },
      {
        key: 'namespace',
        header: 'Namespace',
        sortable: true,
        sortValue: (vm) => vm.namespace ?? '',
        render: (vm) => <span className="text-sm text-[var(--zf-muted)]">{vm.namespace || '—'}</span>,
      },
      {
        key: 'status',
        header: 'Status',
        sortable: true,
        sortValue: (vm) => vm.state,
        render: (vm) => <StatusBadge status={vm.state} title={vm.state === 'failed' ? vm.last_error : undefined} />,
      },
      {
        key: 'cpu',
        header: 'vCPU',
        sortable: true,
        sortValue: (vm) => vm.cpus,
        render: (vm) => (
          <span className="inline-flex items-center gap-2">
            <span className="text-sm text-[var(--zf-ink)] tabular-nums">{cpuCount(vm)}</span>
            <Sparkline values={trends[vmKey(vm)] ?? []} width={64} height={20} label={`CPU usage trend for ${vmLabel(vm)}`} />
          </span>
        ),
      },
      {
        key: 'memory',
        header: 'Memory',
        sortable: true,
        sortValue: (vm) => vm.memory,
        render: (vm) => (
          <span className="text-sm text-[var(--zf-ink)] tabular-nums">
            {memoryLabel(vm)}
          </span>
        ),
      },
      {
        key: 'ip',
        header: 'IP',
        render: (vm) => <span className="font-mono text-xs text-[var(--zf-muted)]">{vm.ip || '—'}</span>,
      },
      {
        key: 'tags',
        header: 'Tags',
        render: (vm) =>
          vm.tags && vm.tags.length > 0 ? (
            <div className="flex flex-wrap gap-1">
              {vm.tags.slice(0, 2).map((tag) => (
                <span key={tag} className={`px-1.5 py-0.5 rounded text-[11px] font-medium ${getTagColor(tag)} text-[var(--zf-ink)]/90`}>
                  {tag}
                </span>
              ))}
              {vm.tags.length > 2 && <span className="text-[11px] text-[var(--zf-muted)]">+{vm.tags.length - 2}</span>}
            </div>
          ) : (
            <span className="text-[var(--zf-muted)] text-sm">—</span>
          ),
      },
      {
        key: 'actions',
        header: 'Actions',
        className: 'w-[140px]',
        render: (vm) => <VMRowActions vm={vm} onUpdate={onUpdate} canWrite={canWrite} />,
      },
    ],
    [onUpdate, canWrite, trends],
  )

  const toggleAll = () => {
    const allSelected = vms.length > 0 && vms.every((vm) => selectedVMs.has(vmKey(vm)))
    vms.forEach((vm) => {
      const isSelected = selectedVMs.has(vmKey(vm))
      if (allSelected === isSelected) onSelect(vmKey(vm))
    })
  }

  return (
    <DataTable
      columns={columns}
      rows={vms}
      getRowKey={(vm) => vmKey(vm)}
      selectedKeys={selectedVMs}
      onToggleRow={(key) => onSelect(key as VMKey)}
      onToggleAll={toggleAll}
      onRowDoubleClick={(vm, e) => {
        if ((e.target as HTMLElement).closest('a, button, input')) return
        navigate(vmPath(vm))
      }}
    />
  )
}
