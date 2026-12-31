// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useState, useRef, useEffect, type MouseEvent as ReactMouseEvent } from 'react'
import { cpuCount, memoryLabel } from '../utils/vmSize'
import { Link, useNavigate } from 'react-router'
import { Play, Square, Trash2, Terminal, Tag, MoreVertical, ExternalLink } from 'lucide-react'
import { VM } from '../api/vm'
import { useVMActions } from '../hooks/useVMActions'
import { usePermissions } from '../hooks/usePermissions'
import { getTagColor } from './TagEditor'
import ConfirmDialog from './ConfirmDialog'
import { inNamespace, vmKey, vmPath } from '../utils/vmRef'

interface VMCardProps {
  vm: VM
  onUpdate: () => void
  onManageTags: () => void
}

export default function VMCard({ vm, onUpdate, onManageTags }: VMCardProps) {
  const [showDeleteConfirm, setShowDeleteConfirm] = useState(false)
  const [deleteDisks, setDeleteDisks] = useState(false)
  const [showMenu, setShowMenu] = useState(false)
  const menuRef = useRef<HTMLDivElement>(null)
  const { canWrite } = usePermissions()
  const { handleStart, handleStop, handleDelete, stopDialog } = useVMActions(vmKey(vm), onUpdate)
  const navigate = useNavigate()

  const handleCardDoubleClick = (e: ReactMouseEvent) => {
    if ((e.target as HTMLElement).closest('a, button')) return
    navigate(vmPath(vm, '/console'))
  }

  // Close menu on outside click
  useEffect(() => {
    if (!showMenu) return
    const handleClick = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        setShowMenu(false)
      }
    }
    document.addEventListener('mousedown', handleClick)
    return () => document.removeEventListener('mousedown', handleClick)
  }, [showMenu])

  const confirmDelete = async () => {
    setShowDeleteConfirm(false)
    await handleDelete(deleteDisks)
  }

  return (
    <>
      <div
        onDoubleClick={handleCardDoubleClick}
        title="Double-click to open console"
        className="zv-card"
        data-state={vm.state}
      >
        <p className="zv-state">
          <i aria-hidden />
          {vm.state}
        </p>
        <Link to={vmPath(vm)} className="zv-name">
          {vm.name}
        </Link>
        <p className="zv-spec">
          {vm.namespace ? `${vm.namespace} · ` : ''}{cpuCount(vm)} vCPU · {memoryLabel(vm)} · {vm.image}
        </p>
        {vm.state === 'failed' && vm.last_error ? (
          <p className="zv-error" title={vm.last_error}>
            {vm.last_error}
          </p>
        ) : (
          <p className="zv-address">{vm.ip ?? 'No address yet'}</p>
        )}

        {vm.tags && vm.tags.length > 0 && (
          <div className="flex flex-wrap gap-1.5 mt-3">
            {vm.tags.slice(0, 3).map((tag) => (
              <span key={tag} className={`px-2 py-0.5 rounded-full text-[11px] font-medium ${getTagColor(tag)}`}>
                {tag}
              </span>
            ))}
            {vm.tags.length > 3 && (
              <span className="px-2 py-0.5 rounded-full text-[11px] font-medium bg-[var(--zf-canvas-alt)] text-[var(--zf-muted)]">
                +{vm.tags.length - 3}
              </span>
            )}
          </div>
        )}

        <div className="zv-actions">
          {vm.state === 'running' && (
            <Link to={vmPath(vm, '/console')} className="zf-btn zf-btn-ghost zv-pill">
              Open console
            </Link>
          )}
          {canWrite &&
            (vm.state === 'stopped' || vm.state === 'failed' ? (
              <button type="button" onClick={handleStart} className="zf-btn zf-btn-ghost zv-pill">
                <Play className="w-3.5 h-3.5" />
                Start
              </button>
            ) : (
              <button type="button" onClick={handleStop} className="zf-btn zf-btn-ghost zv-pill zv-stop">
                <Square className="w-3.5 h-3.5" />
                Stop
              </button>
            ))}
              <div className="relative ml-auto" ref={menuRef}>
                <button
                  onClick={() => setShowMenu(!showMenu)}
                  aria-label={`Actions for ${vm.name}`}
                  aria-haspopup="menu"
                  aria-expanded={showMenu}
                  className="zv-more"
                >
                  <MoreVertical className="w-4 h-4" />
                </button>
                {showMenu && (
                  <div className="absolute right-0 bottom-full mb-1 w-44 bg-[var(--zf-surface)] border border-[var(--zf-hairline)] rounded-lg shadow-xl py-1 z-20">
                    <Link
                      to={vmPath(vm)}
                      className="flex items-center gap-2 px-3 py-2 text-sm text-[var(--zf-ink)] hover:bg-[var(--zf-hover-tint)] transition-colors"
                    >
                      <ExternalLink className="w-3.5 h-3.5" />
                      View Details
                    </Link>
                    <Link
                      to={vmPath(vm, '/console')}
                      className="flex items-center gap-2 px-3 py-2 text-sm text-[var(--zf-ink)] hover:bg-[var(--zf-hover-tint)] transition-colors"
                    >
                      <Terminal className="w-3.5 h-3.5" />
                      Open Console
                    </Link>
                    {canWrite && (
                      <>
                    <button
                      onClick={() => { setShowMenu(false); onManageTags() }}
                      className="w-full flex items-center gap-2 px-3 py-2 text-sm text-[var(--zf-ink)] hover:bg-[var(--zf-hover-tint)] transition-colors"
                    >
                      <Tag className="w-3.5 h-3.5" />
                      Manage Tags
                    </button>
                    <div className="border-t border-[var(--zf-hairline)] my-1" />
                    <button
                      onClick={() => { setShowMenu(false); setShowDeleteConfirm(true) }}
                      className="w-full flex items-center gap-2 px-3 py-2 text-sm text-[var(--zf-danger)] hover:bg-[var(--zf-danger)]/10 transition-colors"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                      Delete VM
                    </button>
                      </>
                    )}
                  </div>
                )}
              </div>
        </div>
      </div>

      {stopDialog}

      {showDeleteConfirm && (
        <ConfirmDialog
          title="Delete Virtual Machine"
          message={`Are you sure you want to delete VM '${vm.name}'${inNamespace(vm)}? This action cannot be undone. Its snapshots that hold no disk data are deleted with it; snapshots with disk data are kept.`}
          confirmLabel="Delete"
          variant="danger"
          requireText={vm.name}
          option={{ label: 'Also delete its disks and the data on them', checked: deleteDisks, onChange: setDeleteDisks }}
          onConfirm={confirmDelete}
          onCancel={() => {
            setDeleteDisks(false)
            setShowDeleteConfirm(false)
          }}
        />
      )}
    </>
  )
}
