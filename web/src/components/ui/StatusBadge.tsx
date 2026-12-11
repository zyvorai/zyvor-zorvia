// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

interface StatusBadgeProps {
  status: string | undefined
  variant?: 'dot' | 'pill'
  title?: string
  /** Text to show instead of `status` (which still picks the color). */
  label?: string
}

/** One palette everywhere (src/styles/tokens.css): green is healthy, blue is changing, amber needs a look, grey is idle, red failed. */
type Tone = 'ok' | 'info' | 'warn' | 'bad' | 'idle'

const TONE_OF: Record<string, Tone> = {
  running: 'ok',
  active: 'ok',
  enabled: 'ok',
  healthy: 'ok',
  completed: 'ok',
  success: 'ok',
  starting: 'info',
  stopping: 'info',
  paused: 'warn',
  warning: 'warn',
  pending: 'warn',
  in_progress: 'warn',
  stopped: 'idle',
  disabled: 'idle',
  unknown: 'idle',
  failed: 'bad',
  error: 'bad',
}

// A missing status (an API that omits the field) shows as unknown instead of crashing the page.
const toneOf = (s?: string): Tone => TONE_OF[(s ?? '').toLowerCase()] ?? 'idle'
const isBusy = (s?: string) => ['starting', 'stopping', 'pending', 'in_progress'].includes((s ?? '').toLowerCase())

export function StatusBadge({ status: rawStatus, variant = 'pill', title, label }: StatusBadgeProps) {
  const status = rawStatus ?? 'unknown'
  const tone = toneOf(status)
  const pulse = isBusy(status)
  const dot = (
    <span className="relative flex h-1.5 w-1.5">
      {pulse && <span className="absolute inset-0 rounded-full opacity-40 animate-ping" style={{ background: `var(--zs-${tone})` }} />}
      <span className="relative w-1.5 h-1.5 rounded-full" style={{ background: `var(--zs-${tone})` }} />
    </span>
  )

  if (variant === 'dot') {
    return (
      <span className="flex items-center gap-2" title={title}>
        {dot}
        <span className="capitalize text-[var(--zf-ink)]">{label ?? status}</span>
      </span>
    )
  }

  return (
    <span
      title={title}
      className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-medium capitalize border border-[var(--zf-hairline)] text-[var(--zf-ink)]"
      style={{ background: `color-mix(in srgb, var(--zs-${tone}) 13%, transparent)` }}
    >
      {dot}
      {label ?? status}
    </span>
  )
}
