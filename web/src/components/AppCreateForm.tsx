// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useState, type FormEvent, type ReactNode } from 'react'
import { createApp, type AppTemplate } from '../api/apps'
import { useToastContext } from '../contexts/ToastContext'
import { toastFailure } from '../utils/toastError'
import { hoursLabel, KEEP_HOURS, parseEnv, TEMPLATES } from '../utils/apps'
import { Modal } from './ui/Modal'

interface Props {
  namespaces: string[]
  initialNamespace: string
  onClose: () => void
  onCreated: () => void
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <label className="block text-sm">
      <span className="text-[var(--zf-secondary)]">{label}</span>
      <span className="block mt-1">{children}</span>
    </label>
  )
}

export default function AppCreateForm({ namespaces, initialNamespace, onClose, onCreated }: Props) {
  const toast = useToastContext()
  const [template, setTemplate] = useState<AppTemplate>('nginx')
  const [name, setName] = useState('')
  const [namespace, setNamespace] = useState(initialNamespace || (namespaces.includes('default') ? 'default' : namespaces[0] ?? ''))
  const [image, setImage] = useState(TEMPLATES.nginx.image)
  const [port, setPort] = useState<string>(String(TEMPLATES.nginx.port))
  const [replicas, setReplicas] = useState('1')
  const [volumeGb, setVolumeGb] = useState(String(TEMPLATES.nginx.volumeGb))
  const [mountPath, setMountPath] = useState('/data')
  const [envText, setEnvText] = useState('')
  const [keepHours, setKeepHours] = useState('')
  const [busy, setBusy] = useState(false)
  const preset = TEMPLATES[template]
  const parsed = parseEnv(envText)

  const pick = (t: AppTemplate) => {
    setTemplate(t)
    setImage(TEMPLATES[t].image)
    setPort(String(TEMPLATES[t].port))
    setVolumeGb(String(TEMPLATES[t].volumeGb))
    setReplicas('1')
  }

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    if (parsed.error) return
    setBusy(true)
    try {
      const res = await createApp({
        name,
        namespace,
        template,
        image,
        port: Number(port),
        env: parsed.env,
        replicas: Number(replicas),
        volume_gb: Number(volumeGb),
        mount_path: template === 'custom' ? mountPath : undefined,
        keep_hours: keepHours ? Number(keepHours) : undefined,
      })
      toast.success(
        res.secret ? `Created ${name}. Its password is in Secret ${namespace}/${res.secret}.` : `Created ${name}`,
      )
      onCreated()
    } catch (err) {
      toastFailure(toast, `Could not create ${name}`, err)
    } finally {
      setBusy(false)
    }
  }

  return (
    <Modal open onClose={onClose} className="max-w-xl">
      <form onSubmit={(e) => void submit(e)} className="p-5 space-y-3 max-h-[85vh] overflow-auto">
        <h2 className="text-lg font-semibold text-[var(--zf-ink)]">Deploy an app</h2>
        <div className="flex gap-2 flex-wrap" role="group" aria-label="Template">
          {(Object.keys(TEMPLATES) as AppTemplate[]).map((t) => (
            <button
              key={t}
              type="button"
              className={`zf-chip ${template === t ? 'zf-chip-active' : ''}`}
              aria-pressed={template === t}
              onClick={() => pick(t)}
            >
              {TEMPLATES[t].label}
            </button>
          ))}
        </div>
        <p className="text-xs text-[var(--zf-tertiary)]">{preset.note}</p>
        <div className="grid grid-cols-2 gap-3">
          <Field label="Name">
            <input
              className="input-field w-full"
              required
              maxLength={40}
              pattern="[a-z]([a-z0-9\-]*[a-z0-9])?"
              value={name}
              onChange={(e) => setName(e.target.value)}
            />
          </Field>
          <Field label="Namespace">
            <select className="input-field w-full" required value={namespace} onChange={(e) => setNamespace(e.target.value)}>
              {namespaces.map((n) => (
                <option key={n} value={n}>
                  {n}
                </option>
              ))}
            </select>
          </Field>
          <Field label="Image">
            <input className="input-field w-full" required value={image} onChange={(e) => setImage(e.target.value)} />
          </Field>
          <Field label="Port">
            <input className="input-field w-full" type="number" required min={1} max={65535} value={port} onChange={(e) => setPort(e.target.value)} />
          </Field>
          <Field label="Replicas">
            <input className="input-field w-full" type="number" required min={1} max={preset.maxReplicas} value={replicas} onChange={(e) => setReplicas(e.target.value)} />
          </Field>
          <Field label="Volume size (GiB, 0 = none)">
            <input className="input-field w-full" type="number" required min={template === 'postgres' ? 1 : 0} max={2048} value={volumeGb} onChange={(e) => setVolumeGb(e.target.value)} />
          </Field>
          {template === 'custom' && Number(volumeGb) > 0 && (
            <Field label="Mount path">
              <input className="input-field w-full" required value={mountPath} onChange={(e) => setMountPath(e.target.value)} />
            </Field>
          )}
          <Field label="Keep for">
            <select className="input-field w-full" value={keepHours} onChange={(e) => setKeepHours(e.target.value)}>
              <option value="">Forever</option>
              {KEEP_HOURS.map((h) => (
                <option key={h} value={h}>
                  {hoursLabel(h)}
                </option>
              ))}
            </select>
          </Field>
        </div>
        {keepHours && (
          <p className="text-xs text-[var(--zf-warning-text)]">
            After {hoursLabel(Number(keepHours))} the app and its Service are deleted automatically. A volume is kept,
            together with the password Secret that opens it; without a volume the data is lost.
          </p>
        )}
        <Field label="Environment (KEY=value per line)">
          <textarea className="input-field w-full font-mono text-xs" rows={4} value={envText} onChange={(e) => setEnvText(e.target.value)} />
        </Field>
        {parsed.error && <p className="text-sm text-[var(--zf-danger)]">{parsed.error}</p>}
        <p className="text-xs text-[var(--zf-tertiary)]">
          Environment values are stored in the workload as plain text. Database passwords are generated by the server.
        </p>
        <div className="flex justify-end gap-2">
          <button type="button" className="zf-btn zf-btn-secondary zf-btn-sm" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className="zf-btn zf-btn-primary zf-btn-sm" disabled={busy || !!parsed.error}>
            {busy ? 'Deploying…' : 'Deploy'}
          </button>
        </div>
      </form>
    </Modal>
  )
}
