// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useEffect, useRef, useState } from 'react'
import { AlertTriangle, Loader2 } from 'lucide-react'
import { useFocusTrap } from '../hooks/useFocusTrap'

interface ConfirmDialogProps {
  title: string
  message: string
  confirmLabel?: string
  cancelLabel?: string
  variant?: 'danger' | 'warning' | 'info'
  /** Irreversible actions: the confirm button stays disabled until this exact text is typed. */
  requireText?: string
  /** An extra choice the person can tick before confirming. */
  option?: { label: string; checked: boolean; onChange: (checked: boolean) => void }
  /** May return a promise; the dialog stays open and disabled until it settles. */
  onConfirm: () => void | Promise<unknown>
  onCancel: () => void
}

/** Typed-confirmation match: exact after trimming surrounding whitespace. */
export function confirmTextMatches(required: string | undefined, typed: string): boolean {
  return !required || typed.trim() === required
}

export default function ConfirmDialog({
  title,
  message,
  confirmLabel = 'Confirm',
  cancelLabel = 'Cancel',
  variant = 'danger',
  requireText,
  option,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const cancelRef = useRef<HTMLButtonElement>(null)
  const dialogRef = useRef<HTMLDivElement>(null)
  const [typed, setTyped] = useState('')
  const [busy, setBusy] = useState(false)
  const matches = confirmTextMatches(requireText, typed)
  useFocusTrap(dialogRef, true)

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onCancel()
    }
    window.addEventListener('keydown', handleKeyDown)
    if (!requireText) cancelRef.current?.focus()
    return () => window.removeEventListener('keydown', handleKeyDown)
  }, [onCancel, requireText])

  const submit = async () => {
    if (!matches || busy) return
    setBusy(true)
    try {
      await onConfirm()
    } finally {
      setBusy(false)
    }
  }

  const confirmClass = {
    danger: 'zf-btn zf-btn-danger zf-btn-sm',
    warning: 'zf-btn zf-btn-primary zf-btn-sm',
    info: 'zf-btn zf-btn-primary zf-btn-sm',
  }[variant]

  const iconBg = {
    danger: 'bg-[var(--zf-danger)]/10',
    warning: 'bg-[var(--zf-warning)]/10',
    info: 'bg-[var(--zf-cta)]/10',
  }[variant]

  const iconColor = {
    danger: 'text-[var(--zf-danger)]',
    warning: 'text-[var(--zf-warning)]',
    info: 'text-[var(--zf-cta)]',
  }[variant]

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm animate-fade-in"
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="confirm-title"
      aria-describedby="confirm-message"
      onClick={() => {
        if (!busy) onCancel()
      }}
    >
      <div
        ref={dialogRef}
        className="bg-[var(--zf-canvas)] rounded-xl shadow-2xl border border-[var(--zf-hairline)] w-full max-w-md p-6"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-start gap-4 mb-5">
          <div className={`p-2 rounded-lg shrink-0 ${iconBg}`}>
            <AlertTriangle className={`w-5 h-5 ${iconColor}`} />
          </div>
          <div>
            <h3 id="confirm-title" className="text-base font-semibold text-[var(--zf-ink)]">
              {title}
            </h3>
            <p id="confirm-message" className="text-sm text-[var(--zf-muted)] mt-1 leading-relaxed">
              {message}
            </p>
          </div>
        </div>
        {option ? (
          <label className="flex items-start gap-2 mb-5 text-sm text-[var(--zf-ink)]">
            <input
              type="checkbox"
              className="mt-0.5"
              checked={option.checked}
              disabled={busy}
              onChange={(e) => option.onChange(e.target.checked)}
            />
            <span>{option.label}</span>
          </label>
        ) : null}
        {requireText ? (
          <form
            className="mb-5"
            onSubmit={(e) => {
              e.preventDefault()
              void submit()
            }}
          >
            <label htmlFor="confirm-typed" className="block text-xs text-[var(--zf-muted)] mb-1.5">
              This cannot be undone. Type <strong className="font-mono text-[var(--zf-ink)] select-all">{requireText}</strong> to confirm.
            </label>
            <input
              id="confirm-typed"
              value={typed}
              onChange={(e) => setTyped(e.target.value)}
              autoComplete="off"
              autoCapitalize="off"
              spellCheck={false}
              disabled={busy}
              className="input-field w-full font-mono text-sm"
            />
          </form>
        ) : null}
        <div className="flex justify-end gap-2">
          <button ref={cancelRef} onClick={onCancel} disabled={busy} className="zf-btn zf-btn-ghost zf-btn-sm">
            {cancelLabel}
          </button>
          <button
            onClick={() => void submit()}
            disabled={!matches || busy}
            aria-busy={busy}
            className={`${confirmClass} disabled:opacity-50 disabled:cursor-not-allowed`}
          >
            {busy ? <Loader2 className="w-3.5 h-3.5 animate-spin" aria-hidden /> : null}
            {confirmLabel}
          </button>
        </div>
      </div>
    </div>
  )
}
