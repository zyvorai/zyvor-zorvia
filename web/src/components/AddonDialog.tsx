// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useState } from 'react'
import { Modal } from './ui/Modal'
import type { Addon } from '../api/addons'

interface Props {
  addon: Addon
  kind: 'install' | 'uninstall'
  onClose: () => void
  onConfirm: () => Promise<unknown>
}

/** What will be created, shown before anything is. */
export function AddonSummary({ addon, kind }: Pick<Props, 'addon' | 'kind'>) {
  if (kind === 'uninstall') {
    return (
      <div className="space-y-2 text-sm">
        <p>Removes the objects Zorvia created for {addon.name}. CRDs and the namespace {addon.namespace} are kept.</p>
        <p className="text-[var(--zf-warning-text)]">{addon.on_uninstall}</p>
      </div>
    )
  }
  return (
    <div className="space-y-3 text-sm">
      <p>
        Installs {addon.name} {addon.version} in namespace <code>{addon.namespace}</code>.
      </p>
      <ul className="list-disc pl-5 text-[var(--zf-warning-text)]" aria-label="Privileges">
        {addon.warnings.map((w) => (
          <li key={w}>{w}</li>
        ))}
      </ul>
      <details>
        <summary>{addon.creates.length} objects will be created</summary>
        <ul className="list-disc pl-5 mt-1 font-mono text-xs break-all">
          {addon.creates.map((c) => (
            <li key={c}>{c}</li>
          ))}
        </ul>
      </details>
      <p>{addon.after_install}</p>
    </div>
  )
}

export default function AddonDialog({ addon, kind, onClose, onConfirm }: Props) {
  const [busy, setBusy] = useState(false)
  const verb = kind === 'install' ? 'Install' : 'Uninstall'
  const submit = async () => {
    setBusy(true)
    try {
      await onConfirm()
    } finally {
      setBusy(false)
    }
  }
  return (
    <Modal open onClose={busy ? () => {} : onClose} className="max-w-lg">
      <div className="p-5 space-y-3 max-h-[80vh] overflow-y-auto">
        <h2 className="text-lg font-semibold text-[var(--zf-ink)]">
          {verb} {addon.name}?
        </h2>
        <AddonSummary addon={addon} kind={kind} />
        <div className="flex justify-end gap-2">
          <button type="button" className="zf-btn zf-btn-secondary zf-btn-sm" onClick={onClose} disabled={busy}>
            Cancel
          </button>
          <button
            type="button"
            className={`zf-btn zf-btn-sm ${kind === 'install' ? 'zf-btn-primary' : 'zf-btn-danger'}`}
            onClick={() => void submit()}
            disabled={busy}
            aria-busy={busy}
          >
            {busy ? `${verb}ing…` : verb}
          </button>
        </div>
      </div>
    </Modal>
  )
}
