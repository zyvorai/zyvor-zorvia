// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useState } from 'react'
import { deleteApp, editApp, scaleApp, undoApp, type AppSummary, type VolumeChoice } from '../api/apps'
import { useToastContext } from '../contexts/ToastContext'
import { toastFailure } from '../utils/toastError'
import { formatEnv, hasMultilineEnv, parseEnv } from '../utils/apps'
import { Modal } from './ui/Modal'

interface Props {
  app: AppSummary
  onClose: () => void
  onDone: () => void
}

function useRun(onDone: () => void) {
  const toast = useToastContext()
  const [busy, setBusy] = useState(false)
  const run = async (success: string, failure: string, fn: () => Promise<unknown>) => {
    setBusy(true)
    try {
      await fn()
      toast.success(success)
      onDone()
    } catch (e) {
      toastFailure(toast, failure, e)
    } finally {
      setBusy(false)
    }
  }
  return { busy, run }
}

export function ScaleDialog({ app, onClose, onDone }: Props) {
  const { busy, run } = useRun(onDone)
  const [replicas, setReplicas] = useState(String(app.replicas))
  return (
    <Modal open onClose={onClose}>
      <form
        className="p-5 space-y-3"
        onSubmit={(e) => {
          e.preventDefault()
          void run(`Scaled ${app.name}`, `Could not scale ${app.name}`, () =>
            scaleApp(app.namespace, app.name, Number(replicas)),
          )
        }}
      >
        <h2 className="text-lg font-semibold text-[var(--zf-ink)]">Scale {app.name}</h2>
        <input
          aria-label="Replicas"
          className="input-field w-full"
          type="number"
          required
          min={0}
          max={app.max_replicas}
          value={replicas}
          onChange={(e) => setReplicas(e.target.value)}
        />
        <p className="text-xs text-[var(--zf-tertiary)]">Between 0 and {app.max_replicas}.</p>
        <div className="flex justify-end gap-2">
          <button type="button" className="zf-btn zf-btn-secondary zf-btn-sm" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className="zf-btn zf-btn-primary zf-btn-sm" disabled={busy}>
            Scale
          </button>
        </div>
      </form>
    </Modal>
  )
}

export function EditDialog({ app, onClose, onDone }: Props) {
  const { busy, run } = useRun(onDone)
  const [image, setImage] = useState(app.image)
  const [envText, setEnvText] = useState(formatEnv(app.env))
  const multiline = hasMultilineEnv(app.env)
  const parsed = parseEnv(envText)
  return (
    <Modal open onClose={onClose} className="max-w-xl">
      <form
        className="p-5 space-y-3"
        onSubmit={(e) => {
          e.preventDefault()
          if (parsed.error) return
          void run(`Updated ${app.name}`, `Could not update ${app.name}`, () =>
            editApp(app.namespace, app.name, { image, env: multiline ? undefined : parsed.env }),
          )
        }}
      >
        <h2 className="text-lg font-semibold text-[var(--zf-ink)]">Edit {app.name}</h2>
        <label className="block text-sm">
          Image
          <input className="input-field w-full mt-1" required value={image} onChange={(e) => setImage(e.target.value)} />
        </label>
        {multiline ? (
          <p className="text-sm">This app has multi-line variables, so the environment cannot be edited here.</p>
        ) : (
          <label className="block text-sm">
            Environment (KEY=value per line)
            <textarea className="input-field w-full mt-1 font-mono text-xs" rows={6} value={envText} onChange={(e) => setEnvText(e.target.value)} />
          </label>
        )}
        {parsed.error && <p className="text-sm text-[var(--zf-danger)]">{parsed.error}</p>}
        <p className="text-xs text-[var(--zf-tertiary)]">Saving rolls the pods. Secret-backed variables are kept.</p>
        <div className="flex justify-end gap-2">
          <button type="button" className="zf-btn zf-btn-secondary zf-btn-sm" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className="zf-btn zf-btn-primary zf-btn-sm" disabled={busy || !!parsed.error}>
            Save
          </button>
        </div>
      </form>
    </Modal>
  )
}

export function UndoDialog({ app, onClose, onDone }: Props) {
  const { busy, run } = useRun(onDone)
  // Held from opening, so a refresh cannot swap what is being confirmed.
  const [undo] = useState(app.undo)
  if (!undo) return null
  return (
    <Modal open onClose={onClose}>
      <form
        className="p-5 space-y-3"
        onSubmit={(e) => {
          e.preventDefault()
          void run(`Undid the last ${undo.action} of ${app.name}`, `Could not undo on ${app.name}`, () =>
            undoApp(app.namespace, app.name, undo.id),
          )
        }}
      >
        <h2 className="text-lg font-semibold text-[var(--zf-ink)]">
          Undo the last {undo.action} of {app.name}?
        </h2>
        <p className="text-sm text-[var(--zf-secondary)]">This restores:</p>
        <ul className="list-disc pl-5 text-sm break-all">
          {undo.restores.map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
        {undo.keeps.length > 0 && (
          <ul className="list-disc pl-5 text-sm text-[var(--zf-warning-text)]">
            {undo.keeps.map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ul>
        )}
        <div className="flex justify-end gap-2">
          <button type="button" className="zf-btn zf-btn-secondary zf-btn-sm" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className="zf-btn zf-btn-primary zf-btn-sm" disabled={busy}>
            Undo
          </button>
        </div>
      </form>
    </Modal>
  )
}

export function DeleteDialog({ app, onClose, onDone }: Props) {
  const { busy, run } = useRun(onDone)
  const hasData = !!app.volume_size || !!app.secret_name
  const [volumes, setVolumes] = useState<VolumeChoice | null>(hasData ? null : 'keep')
  const [typed, setTyped] = useState('')
  const blocked = busy || !volumes || (volumes === 'delete' && hasData && typed.trim() !== app.name)
  return (
    <Modal open onClose={onClose}>
      <form
        className="p-5 space-y-3"
        onSubmit={(e) => {
          e.preventDefault()
          if (!volumes || blocked) return
          void run(`Deleted ${app.name}`, `Could not delete ${app.name}`, () =>
            deleteApp(app.namespace, app.name, volumes),
          )
        }}
      >
        <h2 className="text-lg font-semibold text-[var(--zf-ink)]">
          Delete {app.namespace}/{app.name}?
        </h2>
        <p className="text-sm text-[var(--zf-secondary)]">The {app.kind} and its Service are removed.</p>
        {hasData && (
          <fieldset className="space-y-2 text-sm">
            <legend className="font-medium">What about its data?</legend>
            <label className="flex gap-2">
              <input type="radio" name="volumes" checked={volumes === 'keep'} onChange={() => setVolumes('keep')} />
              <span>
                Keep the volume{app.secret_name ? ' and password Secret' : ''}. Deploying the same name and template again
                reuses them.
              </span>
            </label>
            <label className="flex gap-2">
              <input type="radio" name="volumes" checked={volumes === 'delete'} onChange={() => setVolumes('delete')} />
              <span>Delete the volume{app.secret_name ? ' and password Secret' : ''}. The data cannot be recovered here.</span>
            </label>
          </fieldset>
        )}
        {hasData && volumes === 'delete' && (
          <label className="block text-sm">
            Type {app.name} to confirm
            <input className="input-field w-full mt-1" value={typed} onChange={(e) => setTyped(e.target.value)} />
          </label>
        )}
        <div className="flex justify-end gap-2">
          <button type="button" className="zf-btn zf-btn-secondary zf-btn-sm" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className="zf-btn zf-btn-danger zf-btn-sm" disabled={blocked}>
            Delete app
          </button>
        </div>
      </form>
    </Modal>
  )
}
