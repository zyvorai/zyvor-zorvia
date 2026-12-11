// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useCallback, useEffect, useRef, useState, type FormEvent, type KeyboardEvent } from 'react'
import { Loader2, Send, Sparkles, X } from 'lucide-react'
import {
  assistantApprove,
  assistantChat,
  getAssistantStatus,
  type AssistantStatus,
  type AssistantStep,
  type PendingApproval,
} from '../api/assistant'
import { useFocusTrap } from '../hooks/useFocusTrap'
import {
  MAX_MESSAGE_CHARS,
  describeCall,
  isDestructiveTool,
  outcomeText,
  planCall,
  planImpact,
  secondsLeft,
  toApiMessages,
  type ChatItem,
} from './assistantModel'
import '../styles/assistant.css'

function errorText(e: unknown): string {
  return e instanceof Error && e.message ? e.message : 'Something went wrong. Try again.'
}

function Steps({ steps }: { steps: AssistantStep[] }) {
  if (steps.length === 0) return null
  return (
    <div className="assistant-steps" aria-label="Tool calls">
      {steps.map((s, i) => (
        <details key={i} className="assistant-step">
          <summary>
            <span className={`tag ${s.ok ? 'ok' : 'bad'}`}>{s.ok ? 'OK' : 'Error'}</span>
            <span>{describeCall(s.tool, s.arguments)}</span>
          </summary>
          <pre>{s.result || '(no output)'}</pre>
        </details>
      ))}
    </div>
  )
}

export function ConfirmCard({
  pending,
  state,
  onConfirm,
  onCancel,
}: {
  pending: PendingApproval
  state: ChatItem['approval']
  onConfirm: () => void
  onCancel: () => void
}) {
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    if (state !== 'open') return
    const t = window.setInterval(() => setNow(Date.now()), 5000)
    return () => window.clearInterval(t)
  }, [state])
  const left = secondsLeft(pending, now)
  const expired = left === 0
  const impact = planImpact(pending.plan)
  const call = planCall(pending.plan)
  const open = state === 'open'
  const cancelRef = useRef<HTMLButtonElement>(null)
  useEffect(() => {
    // Put focus on the safe choice when a confirmation appears.
    if (open) cancelRef.current?.focus()
  }, [open])

  return (
    <section className="assistant-confirm" aria-label={`Confirm ${pending.tool}`}>
      <h3>Confirm: {pending.tool}</h3>
      {impact && <p className="impact">{impact}</p>}
      <dl>
        <dt>Tool</dt>
        <dd>{pending.tool}</dd>
        <dt>Arguments</dt>
        <dd>{JSON.stringify(pending.arguments)}</dd>
        {call && (
          <>
            <dt>Request</dt>
            <dd>{call}</dd>
          </>
        )}
      </dl>
      <details className="assistant-step">
        <summary>
          <span>Full plan</span>
        </summary>
        <pre>{JSON.stringify(pending.plan, null, 2)}</pre>
      </details>
      <div className="actions" style={{ marginTop: '0.6rem' }}>
        {open ? (
          <>
            <button
              type="button"
              className={`zf-btn zf-btn-sm ${isDestructiveTool(pending.tool) ? 'zf-btn-danger' : 'zf-btn-primary'}`}
              onClick={onConfirm}
              disabled={expired}
            >
              Confirm
            </button>
            <button type="button" ref={cancelRef} className="zf-btn zf-btn-ghost zf-btn-sm" onClick={onCancel}>
              Cancel
            </button>
            <span className="state">
              {expired ? 'Expired. Ask again to get a new plan.' : 'Nothing has run yet.'}
            </span>
          </>
        ) : (
          <span className="state" role="status">
            {state === 'confirming' && 'Running…'}
            {state === 'confirmed' && 'Confirmed and run.'}
            {state === 'cancelled' && 'Cancelled. Nothing was changed.'}
            {state === 'failed' && 'Confirmed, but the call failed.'}
          </span>
        )}
      </div>
    </section>
  )
}

/** Slide-over assistant. Rendered only when the server reports it enabled. */
function AssistantPanel({
  status,
  onClose,
}: {
  status: AssistantStatus
  onClose: () => void
}) {
  const [items, setItems] = useState<ChatItem[]>([])
  const [draft, setDraft] = useState('')
  const [busy, setBusy] = useState(false)
  const nextId = useRef(1)
  const dialogRef = useRef<HTMLDivElement>(null)
  const inputRef = useRef<HTMLTextAreaElement>(null)
  const logRef = useRef<HTMLDivElement>(null)
  useFocusTrap(dialogRef, true)

  useEffect(() => {
    const onKey = (e: globalThis.KeyboardEvent) => {
      if (e.key === 'Escape') onClose()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [onClose])

  useEffect(() => {
    const el = logRef.current
    if (el) el.scrollTop = el.scrollHeight
  }, [items, busy])

  const add = useCallback((it: Omit<ChatItem, 'id'>) => {
    const id = nextId.current++
    setItems((prev) => [...prev, { ...it, id }])
    return id
  }, [])

  const patch = (id: number, p: Partial<ChatItem>) =>
    setItems((prev) => prev.map((it) => (it.id === id ? { ...it, ...p } : it)))

  const send = async (text: string) => {
    const clean = text.trim()
    if (!clean || busy) return
    setDraft('')
    const history: ChatItem[] = [...items, { id: -1, role: 'user', text: clean.slice(0, MAX_MESSAGE_CHARS) }]
    add({ role: 'user', text: clean.slice(0, MAX_MESSAGE_CHARS) })
    setBusy(true)
    try {
      const res = await assistantChat(toApiMessages(history))
      if (res.status === 'needs_approval') {
        add({ role: 'assistant', text: res.reply, steps: res.steps, pending: res.pending, approval: 'open' })
      } else {
        add({ role: 'assistant', text: res.reply, steps: res.steps })
      }
    } catch (e) {
      add({ role: 'assistant', text: errorText(e), error: true })
    } finally {
      setBusy(false)
      inputRef.current?.focus()
    }
  }

  const confirm = async (item: ChatItem) => {
    const p = item.pending
    if (!p || item.approval !== 'open') return
    patch(item.id, { approval: 'confirming' })
    try {
      const res = await assistantApprove(p)
      patch(item.id, { approval: res.ok ? 'confirmed' : 'failed' })
      add({
        role: 'assistant',
        text: outcomeText(res.ok ? 'confirmed' : 'failed', p.tool, res.result),
        steps: [res.step],
      })
    } catch (e) {
      patch(item.id, { approval: 'failed' })
      add({ role: 'assistant', text: outcomeText('failed', p.tool, errorText(e)), error: false })
    }
  }

  const cancel = (item: ChatItem) => {
    if (!item.pending || item.approval !== 'open') return
    patch(item.id, { approval: 'cancelled' })
    add({ role: 'assistant', text: outcomeText('cancelled', item.pending.tool) })
  }

  const onSubmit = (e: FormEvent) => {
    e.preventDefault()
    void send(draft)
  }
  const onKeyDown = (e: KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === 'Enter' && !e.shiftKey && !e.nativeEvent.isComposing) {
      e.preventDefault()
      void send(draft)
    }
  }

  return (
    <>
      <div className="assistant-scrim" onClick={onClose} aria-hidden />
      <div ref={dialogRef} className="assistant-panel" role="dialog" aria-modal="true" aria-label="Assistant">
        <div className="assistant-head">
          <Sparkles className="w-4 h-4" aria-hidden />
          <h2>Assistant</h2>
          <span className="assistant-model" title="Model">{status.model}</span>
          <button type="button" className="console-icon-btn" onClick={onClose} aria-label="Close assistant">
            <X className="w-4 h-4" />
          </button>
        </div>

        <div ref={logRef} className="assistant-log" role="log" aria-live="polite" aria-relevant="additions" aria-label="Conversation">
          {items.length === 0 && (
            <div className="assistant-empty">
              Ask about your VMs. It uses your own permissions, and asks you to confirm before it changes anything.
              <ul>
                {['Which VMs are stopped or failed?', 'Show recent events for web-01', 'Why is legacy-crm failing?'].map((q) => (
                  <li key={q}>
                    <button type="button" className="zf-btn zf-btn-ghost zf-btn-sm" onClick={() => void send(q)}>
                      {q}
                    </button>
                  </li>
                ))}
              </ul>
            </div>
          )}
          {items.map((it) => (
            <div key={it.id} style={{ display: 'contents' }}>
              {it.steps && <Steps steps={it.steps} />}
              {it.text && (
                <div className={`assistant-msg ${it.role}${it.error ? ' error' : ''}`}>
                  <span className="sr-only">{it.role === 'user' ? 'You: ' : 'Assistant: '}</span>
                  {it.text}
                </div>
              )}
              {it.pending && (
                <ConfirmCard
                  pending={it.pending}
                  state={it.approval}
                  onConfirm={() => void confirm(it)}
                  onCancel={() => cancel(it)}
                />
              )}
            </div>
          ))}
          {busy && (
            <div className="assistant-busy" role="status">
              <Loader2 className="w-3.5 h-3.5 animate-spin inline mr-1" aria-hidden />
              Thinking…
            </div>
          )}
        </div>

        <form className="assistant-form" onSubmit={onSubmit}>
          <label htmlFor="assistant-input" className="sr-only">
            Message the assistant
          </label>
          <textarea
            id="assistant-input"
            ref={inputRef}
            rows={1}
            value={draft}
            maxLength={MAX_MESSAGE_CHARS}
            placeholder="Ask about your VMs…"
            onChange={(e) => setDraft(e.target.value)}
            onKeyDown={onKeyDown}
            disabled={busy}
          />
          <button type="submit" className="zf-btn zf-btn-primary zf-btn-sm" disabled={busy || !draft.trim()} aria-label="Send">
            <Send className="w-3.5 h-3.5" />
          </button>
        </form>
        <p className="assistant-note">AI can be wrong. Changes always need your confirmation.</p>
      </div>
    </>
  )
}

/** Top-bar button plus panel. Renders nothing unless the server has the assistant enabled. */
export default function AssistantLauncher() {
  const [status, setStatus] = useState<AssistantStatus | null>(null)
  const [open, setOpen] = useState(false)
  const buttonRef = useRef<HTMLButtonElement>(null)

  useEffect(() => {
    let live = true
    void getAssistantStatus().then((s) => {
      if (live) setStatus(s)
    })
    return () => {
      live = false
    }
  }, [])

  const close = useCallback(() => {
    setOpen(false)
    buttonRef.current?.focus()
  }, [])

  if (!status) return null
  return (
    <>
      <button
        type="button"
        ref={buttonRef}
        className="console-icon-btn assistant-btn"
        aria-label="Assistant"
        aria-haspopup="dialog"
        aria-expanded={open}
        title="Assistant"
        onClick={() => setOpen((v) => !v)}
      >
        <Sparkles className="w-4 h-4" />
      </button>
      {open && <AssistantPanel status={status} onClose={close} />}
    </>
  )
}
