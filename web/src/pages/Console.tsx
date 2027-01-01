// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useEffect, useState } from 'react'
import { useParams, useNavigate, useSearchParams } from 'react-router'
import { ArrowLeft, Terminal as TerminalIcon, Monitor, KeyRound } from 'lucide-react'
import Terminal from '../components/Terminal'
import VNCViewer from '../components/VNCViewer'
import SshTerminal from '../components/SshTerminal'
import { getVM } from '../api/vm'
import ErrorBanner from '../components/ErrorBanner'
import { formatUserError } from '../utils/apiError'
import { errorStatus, retryWithBackoff } from '../utils/retry'
import { toastFailure } from '../utils/toastError'
import { useToastContext } from '../contexts/ToastContext'
import { inNamespace, vmKey, vmPath } from '../utils/vmRef'

export default function Console() {
  const { name } = useParams<{ name: string }>()
  const [searchParams] = useSearchParams()
  if (!name) return null
  const namespace = searchParams.get('namespace') ?? undefined
  // Keyed, so no socket or state carries over to a same-named VM in another namespace.
  return <VMConsole key={vmKey({ name, namespace })} name={name} namespace={namespace} />
}

function VMConsole({ name, namespace }: { name: string; namespace?: string }) {
  const key = vmKey({ name, namespace })
  const navigate = useNavigate()
  const toast = useToastContext()
  const [searchParams] = useSearchParams()
  const initialMode = (searchParams.get('mode') === 'vnc'
    ? 'vnc'
    : searchParams.get('mode') === 'ssh'
      ? 'ssh'
      : 'terminal') as 'terminal' | 'vnc' | 'ssh'
  const [mode, setMode] = useState<'terminal' | 'vnc' | 'ssh'>(initialMode)
  const [loadError, setLoadError] = useState<string | null>(null)
  const [notFound, setNotFound] = useState(false)

  useEffect(() => {
    const signal = { aborted: false }
    setLoadError(null)
    setNotFound(false)
    // Bounded backoff; a 404/4xx is final and is not retried.
    retryWithBackoff(() => getVM(key), { attempts: 3, signal })
      .catch((err) => {
        if (signal.aborted) return
        if (errorStatus(err) === 404) {
          setNotFound(true)
          return
        }
        setLoadError(formatUserError(err))
        toastFailure(toast, 'Could not open console', err)
      })
    return () => { signal.aborted = true }
  }, [key, toast])

  if (notFound) {
    return (
      <div role="alert" className="max-w-xl">
        <h1 className="text-2xl font-bold text-[var(--zf-ink)] mb-2">VM not found</h1>
        <p className="text-sm text-[var(--zf-muted)] mb-4">
          There is no virtual machine named <strong>{name}</strong>{inNamespace({ name, namespace })}.
        </p>
        <button type="button" onClick={() => navigate('/app/vms')} className="zf-btn zf-btn-ghost">
          Back to virtual machines
        </button>
      </div>
    )
  }

  return (
    <div>
      {loadError && (
        <ErrorBanner
          title="Console unavailable"
          headline={loadError}
        />
      )}
      <button
        onClick={() => navigate(vmPath({ name, namespace }))}
        className="flex items-center gap-2 mb-6 text-[var(--zf-muted)] hover:text-[var(--zf-ink)] transition"
      >
        <ArrowLeft className="w-4 h-4" />
        Back to VM Details
      </button>

      <div className="flex items-center justify-between gap-4 mb-6">
        <div className="flex items-center gap-3 min-w-0">
          <div className="icon-tile icon-tile-md icon-tile-blue">
            {mode === 'vnc' ? <Monitor className="w-5 h-5" /> : mode === 'ssh' ? <KeyRound className="w-5 h-5" /> : <TerminalIcon className="w-5 h-5" />}
          </div>
          <div className="min-w-0">
            <h1 className="text-2xl font-bold text-[var(--zf-ink)] truncate">Console: {name}</h1>
            {namespace && <p className="text-sm text-[var(--zf-muted)]">Namespace {namespace}</p>}
            <p className="text-sm text-[var(--zf-muted)] mt-1">Interactive access to this VM</p>
          </div>
        </div>
        <div className="flex items-center gap-1 p-1 bg-[var(--zf-canvas)] border border-[var(--zf-hairline)] rounded-xl shrink-0">
          <button
            onClick={() => setMode('terminal')}
            aria-pressed={mode === 'terminal'} className={`zf-chip ${mode === 'terminal' ? 'zf-chip-active' : ''}`}
          >
            <TerminalIcon className="w-4 h-4" />
            Terminal
          </button>
          <button
            onClick={() => setMode('vnc')}
            aria-pressed={mode === 'vnc'} className={`zf-chip ${mode === 'vnc' ? 'zf-chip-active' : ''}`}
          >
            <Monitor className="w-4 h-4" />
            VNC
          </button>
          <button
            onClick={() => setMode('ssh')}
            aria-pressed={mode === 'ssh'} className={`zf-chip ${mode === 'ssh' ? 'zf-chip-active' : ''}`}
          >
            <KeyRound className="w-4 h-4" />
            SSH
          </button>
        </div>
      </div>

      {mode === 'terminal' ? (
        <Terminal vmName={key} />
      ) : mode === 'vnc' ? (
        <VNCViewer vmName={key} />
      ) : (
        <SshTerminal vmName={key} />
      )}
    </div>
  )
}
