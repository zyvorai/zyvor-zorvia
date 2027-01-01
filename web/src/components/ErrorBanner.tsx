// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { ReactNode } from 'react'
import { AlertTriangle } from 'lucide-react'

type Tone = 'amber' | 'red'

type Props = {
  title: string
  headline: string
  hints?: string[]
  technicalDetail?: string
  tone?: Tone
  onDismiss?: () => void
  onRetry?: () => void
  retryLabel?: string
  actions?: ReactNode
}

const toneStyles: Record<Tone, string> = {
  amber: 'zf-tint-warning',
  red: 'zf-tint-danger',
}

/** Actionable error panel with optional hints and technical details. */
export default function ErrorBanner({
  title,
  headline,
  hints,
  technicalDetail,
  tone = 'amber',
  onDismiss,
  onRetry,
  retryLabel = 'Retry',
  actions,
}: Props) {
  const tint = toneStyles[tone]
  return (
    <div className={`rounded-[12px] border ${tint} p-4 mb-4`} role="alert">
      <div className="flex gap-3">
        <AlertTriangle className="w-5 h-5 shrink-0 mt-0.5" />
        <div className="min-w-0 flex-1">
          <div className="text-sm font-semibold">{title}</div>
          <p className="text-sm mt-1">{headline}</p>
          {hints && hints.length > 0 && (
            <ul className="mt-2 text-sm list-disc pl-4 space-y-1">
              {hints.map((h) => (
                <li key={h}>{h}</li>
              ))}
            </ul>
          )}
          {technicalDetail && (
            <pre className="mt-2 text-xs overflow-x-auto opacity-80 font-mono whitespace-pre-wrap">
              {technicalDetail}
            </pre>
          )}
          <div className="mt-3 flex flex-wrap gap-2">
            {onRetry && (
              <button type="button" className="zf-btn zf-btn-ghost zf-btn-sm" onClick={onRetry}>
                {retryLabel}
              </button>
            )}
            {onDismiss && (
              <button type="button" className="zf-btn zf-btn-secondary zf-btn-sm" onClick={onDismiss}>
                Dismiss
              </button>
            )}
            {actions}
          </div>
        </div>
      </div>
    </div>
  )
}
