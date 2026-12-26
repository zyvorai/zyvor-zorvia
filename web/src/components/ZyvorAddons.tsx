// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useCallback, useEffect, useState } from 'react'
import { listAddons, installAddon, uninstallAddon, type Addon, type AddonList } from '../api/addons'
import { usePermissions } from '../hooks/usePermissions'
import { useToastContext } from '../contexts/ToastContext'
import { toastFailure } from '../utils/toastError'
import { StatusBadge } from './ui'
import AddonDialog from './AddonDialog'

const REFRESH_MS = 10_000
type Pending = { id: string; kind: 'install' | 'uninstall' }

export function addonStatus(a: Addon): { badge: string; label: string } {
  switch (a.state) {
    case 'installed':
      return a.ready ? { badge: 'running', label: 'Installed, ready' } : { badge: 'pending', label: 'Installed, not ready' }
    case 'partial':
      return { badge: 'pending', label: 'Partly installed' }
    case 'conflict':
      return { badge: 'paused', label: 'Installed outside Zorvia' }
    case 'not_installed':
      return { badge: 'stopped', label: 'Not installed' }
    default:
      return { badge: 'paused', label: 'Status unknown' }
  }
}

export function AddonCards({ list, onPick }: { list: AddonList; onPick: (p: Pending) => void }) {
  return (
    <section aria-label="Zyvor add-ons" className="space-y-3">
      <h2 className="text-base font-semibold text-[var(--zf-ink)]">Zyvor add-ons</h2>
      {!list.enabled && (
        <div role="status" className="rounded-xl border px-4 py-3 text-sm bg-[var(--zf-warning-bg)] border-[var(--zf-warning-border)] text-[var(--zf-warning-text)]">
          <strong>Add-ons are turned off.</strong> With Helm, set <code>addons.enabled=true</code>; with the plain
          manifests, follow <code>deploy/addons-rbac.yaml</code>. This gives Zorvia what amounts to cluster
          administrator rights.
        </div>
      )}
      <div className="grid gap-3 md:grid-cols-2">
        {list.addons.map((a) => {
          const s = addonStatus(a)
          const present = a.state === 'installed' || a.state === 'partial'
          return (
            <div key={a.id} className="rounded-xl border border-[var(--zf-hairline)] p-4 space-y-2">
              <div className="flex items-center justify-between gap-2">
                <div className="font-medium text-[var(--zf-ink)]">
                  {a.name} <span className="text-xs text-[var(--zf-tertiary)]">{a.version}</span>
                </div>
                {list.enabled && <StatusBadge status={s.badge} label={s.label} />}
              </div>
              <p className="text-sm text-[var(--zf-secondary)]">{a.description}</p>
              {a.components.length > 0 && (
                <p className="text-xs text-[var(--zf-tertiary)] tabular-nums">
                  {a.components.map((c) => `${c.name} ${c.ready}/${c.desired}`).join(' · ')}
                </p>
              )}
              {a.detail && <p className="text-xs text-[var(--zf-warning-text)] break-words">{a.detail}</p>}
              {a.state === 'installed' && <p className="text-xs text-[var(--zf-tertiary)] break-words">{a.after_install}</p>}
              <div className="flex gap-2">
                {a.state !== 'installed' && (
                  <button
                    type="button"
                    className="zf-btn zf-btn-primary zf-btn-sm"
                    disabled={!list.enabled || a.state === 'conflict'}
                    onClick={() => onPick({ id: a.id, kind: 'install' })}
                  >
                    {a.state === 'partial' ? 'Finish install' : 'Install'}
                  </button>
                )}
                {present && (
                  <button type="button" className="zf-btn zf-btn-secondary zf-btn-sm" disabled={!list.enabled} onClick={() => onPick({ id: a.id, kind: 'uninstall' })}>
                    Uninstall
                  </button>
                )}
              </div>
            </div>
          )
        })}
      </div>
    </section>
  )
}

/** Other Zyvor products, installable by admins. */
export default function ZyvorAddons() {
  const toast = useToastContext()
  const { canAdmin } = usePermissions()
  const [list, setList] = useState<AddonList | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [pending, setPending] = useState<Pending | null>(null)

  const load = useCallback(async () => {
    try {
      setList(await listAddons())
      setError(null)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    }
  }, [])

  useEffect(() => {
    if (!canAdmin) return
    void load()
    const t = window.setInterval(() => void load(), REFRESH_MS)
    return () => window.clearInterval(t)
  }, [load, canAdmin])

  if (!canAdmin) return null
  if (error && !list) return <p className="text-sm text-[var(--zf-warning-text)]">Could not load Zyvor add-ons: {error}</p>
  if (!list) return null

  const addon = pending && list.addons.find((a) => a.id === pending.id)
  const run = async (a: Addon, kind: Pending['kind']) => {
    try {
      await (kind === 'install' ? installAddon(a.id) : uninstallAddon(a.id))
      toast.success(kind === 'install' ? `Installing ${a.name}` : `${a.name} uninstalled`)
      setPending(null)
    } catch (e) {
      toastFailure(toast, `Could not ${kind} ${a.name}`, e)
    }
    await load()
  }

  return (
    <>
      <AddonCards list={list} onPick={setPending} />
      {pending && addon && (
        <AddonDialog addon={addon} kind={pending.kind} onClose={() => setPending(null)} onConfirm={() => run(addon, pending.kind)} />
      )}
    </>
  )
}
