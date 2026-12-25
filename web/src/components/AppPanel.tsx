// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { lazy, Suspense, useCallback, useEffect, useState } from 'react'
import { X } from 'lucide-react'
import { appEvents, appPods, type AppEvent, type AppSummary } from '../api/apps'
import type { PodSummary } from '../api/pods'

const PodLogs = lazy(() => import('./PodLogs'))
const PodExec = lazy(() => import('./PodExec'))

export type PanelMode = 'logs' | 'exec' | 'events'
const LABELS: Record<PanelMode, string> = { logs: 'Logs', exec: 'Console', events: 'Events' }
const REFRESH_MS = 5_000

interface Props {
  app: AppSummary
  mode: PanelMode
  onModeChange: (m: PanelMode) => void
  onClose: () => void
}

/** Logs and console of one of the app's pods, or the app's events. */
export default function AppPanel({ app, mode, onModeChange, onClose }: Props) {
  const [pods, setPods] = useState<PodSummary[]>([])
  const [events, setEvents] = useState<AppEvent[]>([])
  const [picked, setPicked] = useState('')
  const [error, setError] = useState<string | null>(null)

  const load = useCallback(async () => {
    try {
      const [p, e] = await Promise.all([appPods(app.namespace, app.name), appEvents(app.namespace, app.name)])
      setPods(p)
      setEvents(e)
      setError(null)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    }
  }, [app.namespace, app.name])

  useEffect(() => {
    void load()
    const t = window.setInterval(() => void load(), REFRESH_MS)
    return () => window.clearInterval(t)
  }, [load])

  const pod = pods.find((p) => p.name === picked) ?? pods[0]

  return (
    <div className="flex flex-col" style={{ height: 460 }} data-testid="app-panel">
      <div className="flex items-center gap-2 mb-2 flex-wrap">
        {(Object.keys(LABELS) as PanelMode[]).map((m) => (
          <button key={m} type="button" className={`zf-chip ${mode === m ? 'zf-chip-active' : ''}`} aria-pressed={mode === m} onClick={() => onModeChange(m)}>
            {LABELS[m]}
          </button>
        ))}
        <span className="ml-2 text-sm text-[var(--zf-secondary)]">
          {app.namespace}/{app.name}
        </span>
        {mode !== 'events' && pods.length > 0 && (
          <select aria-label="Pod" className="input-field" style={{ width: 'auto', minHeight: 32, padding: '4px 10px' }} value={pod?.name} onChange={(e) => setPicked(e.target.value)}>
            {pods.map((p) => (
              <option key={p.name} value={p.name}>
                {p.name} ({p.status})
              </option>
            ))}
          </select>
        )}
        <button type="button" className="console-icon-btn ml-auto" onClick={onClose} aria-label="Close panel">
          <X className="w-4 h-4" />
        </button>
      </div>
      {error && <p className="text-sm text-[var(--zf-danger)]">{error}</p>}
      <div className="flex-1 min-h-0 overflow-auto">
        {mode === 'events' ? (
          events.length === 0 ? (
            <p className="text-sm text-[var(--zf-tertiary)]">No events (Kubernetes keeps them for about an hour).</p>
          ) : (
            <table className="w-full text-sm">
              <thead className="text-left text-[var(--zf-tertiary)]">
                <tr>
                  <th>Last seen</th>
                  <th>Type</th>
                  <th>Object</th>
                  <th>Reason</th>
                  <th>Message</th>
                </tr>
              </thead>
              <tbody>
                {events.map((e, i) => (
                  <tr key={`${e.object}-${e.reason}-${i}`} className="align-top border-t border-[var(--zf-hairline)]">
                    <td className="pr-3 whitespace-nowrap">{e.last_seen ? new Date(e.last_seen).toLocaleTimeString() : '—'}</td>
                    <td className={`pr-3 ${e.type === 'Warning' ? 'text-[var(--zf-warning-text)]' : ''}`}>{e.type}</td>
                    <td className="pr-3">{e.object}</td>
                    <td className="pr-3">
                      {e.reason}
                      {e.count > 1 && ` ×${e.count}`}
                    </td>
                    <td>{e.message}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )
        ) : !pod ? (
          <p className="text-sm text-[var(--zf-tertiary)]">No pods. The app is stopped or still starting.</p>
        ) : (
          <Suspense fallback={<div className="zf-terminal zf-terminal-pro rounded-xl h-full" />}>
            {mode === 'logs' ? (
              <PodLogs namespace={app.namespace} pod={pod.name} containers={['app']} container="app" onContainerChange={() => {}} />
            ) : (
              <PodExec namespace={app.namespace} pod={pod.name} containers={['app']} container="app" onContainerChange={() => {}} />
            )}
          </Suspense>
        )}
      </div>
    </div>
  )
}
