// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { ReactNode } from 'react'
import { AlertCircle } from 'lucide-react'
import '../zorvia-login.css'

export type PremiumLoginTone = 'sky' | 'violet' | 'emerald' | 'amber' | 'orange'

export type PremiumLoginPill = {
  icon?: ReactNode
  label: string
  tone?: PremiumLoginTone
}

export type PremiumLoginShellProps = {
  logo?: ReactNode
  productName: string
  heroEyebrow?: string
  heroTitle?: ReactNode
  heroSubheadline?: ReactNode
  heroCta?: ReactNode
  pills?: PremiumLoginPill[]
  /** Identity strip under the headline (host, k8s, version). */
  instanceMeta?: ReactNode
  panelSubtitle?: ReactNode
  panelHint?: ReactNode
  footer?: ReactNode
  formClassName?: string
  className?: string
  children?: ReactNode
}

/** A quiet abstract of a cluster: nodes (VMs) joined by hairlines. Decorative; colours follow the theme. */
const GRID_COLS = 9
const GRID_ROWS = 6
const CELL_W = 150
const CELL_H = 140
const BACKDROP_NODES = Array.from({ length: GRID_COLS * GRID_ROWS }, (_, n) => {
  const col = n % GRID_COLS
  const row = Math.floor(n / GRID_COLS)
  return {
    col,
    row,
    x: 75 + col * CELL_W + (row % 2) * 40 + ((n * 37) % 23) - 11,
    y: 70 + row * CELL_H + ((n * 53) % 19) - 9,
    pulse: n % 11 === 3,
  }
})

function LoginBackdrop() {
  const at = (col: number, row: number) => BACKDROP_NODES[row * GRID_COLS + col]
  const edges: Array<[number, number, number, number]> = []
  for (const n of BACKDROP_NODES) {
    if (n.col < GRID_COLS - 1 && (n.col * 7 + n.row * 3) % 4 !== 0) edges.push([n.col, n.row, n.col + 1, n.row])
    if (n.row < GRID_ROWS - 1 && (n.col * 5 + n.row * 2) % 3 !== 0) edges.push([n.col, n.row, n.col, n.row + 1])
  }
  return (
    <svg
      className="login-backdrop"
      viewBox="0 0 1400 900"
      preserveAspectRatio="xMidYMid slice"
      aria-hidden="true"
      focusable="false"
    >
      <g className="login-backdrop-lines">
        {edges.map(([c1, r1, c2, r2]) => {
          const a = at(c1, r1)
          const b = at(c2, r2)
          return <line key={`${c1}-${r1}-${c2}-${r2}`} x1={a.x} y1={a.y} x2={b.x} y2={b.y} />
        })}
      </g>
      <g className="login-backdrop-nodes">
        {BACKDROP_NODES.map((n) => (
          <rect
            key={`${n.col}-${n.row}`}
            x={n.x - 20}
            y={n.y - 13}
            width="40"
            height="26"
            rx="7"
            className={n.pulse ? 'login-node login-node-pulse' : 'login-node'}
          />
        ))}
        <rect x={at(6, 2).x - 20} y={at(6, 2).y - 13} width="40" height="26" rx="7" className="login-node login-node-brand" />
      </g>
    </svg>
  )
}

/**
 * Single-screen sign-in: one calm centred column (wordmark, headline, a single credentials card) over a quiet
 * cluster graphic. It follows the console theme (light or dark) and has no layout shift on phones.
 */
export function PremiumLoginShell({
  logo,
  productName,
  heroEyebrow = 'Private cloud control plane',
  heroTitle = 'Run VMs like a platform.',
  heroSubheadline,
  heroCta,
  pills,
  instanceMeta,
  panelSubtitle = 'Sign in',
  panelHint,
  footer,
  formClassName = '',
  className = '',
  children,
}: PremiumLoginShellProps) {
  return (
    <div className={['login-page', className].filter(Boolean).join(' ')}>
      <LoginBackdrop />

      <main className="login-stage" aria-label={`Sign in to ${productName}`}>
        <header className="login-top">{logo}</header>

        <section className="login-hero" aria-label={productName}>
          {heroEyebrow ? <p className="login-eyebrow">{heroEyebrow}</p> : null}
          <h1 className="login-hero-title">{heroTitle}</h1>
          {heroSubheadline ? <p className="login-tagline">{heroSubheadline}</p> : null}
        </section>

        <section id="login-sign-in" className="login-panel" aria-label="Credentials">
          <div className={`login-card ${formClassName}`.trim()}>
            <h2 className="login-form-heading">{panelSubtitle}</h2>
            {children}
          </div>
          {panelHint ? <p className="login-hint">{panelHint}</p> : null}
        </section>

        <section className="login-meta" aria-label="About this instance">
          {pills?.length ? (
            <ul className="login-pill-row" aria-label="Built on">
              {pills.map((pill) => (
                <li key={pill.label} data-tone={pill.tone ?? 'sky'} className="login-pill">
                  {pill.icon}
                  {pill.label}
                </li>
              ))}
            </ul>
          ) : null}
          {heroCta ? <div className="login-cta">{heroCta}</div> : null}
          {instanceMeta ? <div className="login-instance-meta">{instanceMeta}</div> : null}
        </section>
      </main>

      {footer ? <footer className="login-footer">{footer}</footer> : null}
    </div>
  )
}

export function LoginError({ message, title = 'Unable to sign in' }: { message: string; title?: string }) {
  return (
    <div
      className="zf-tint-danger flex items-start gap-2.5 border rounded-xl p-3 mb-5 login-shake"
      role="alert"
      aria-live="assertive"
      data-testid="login-error"
    >
      <AlertCircle className="h-4 w-4 shrink-0 mt-0.5" aria-hidden />
      <div>
        <p className="text-sm font-medium">{title}</p>
        <p className="text-sm opacity-90 mt-0.5">{message}</p>
      </div>
    </div>
  )
}

export function LoginField({
  label,
  id,
  children,
}: {
  label: string
  id: string
  children: ReactNode
}) {
  return (
    <div className="mb-4">
      <label htmlFor={id} className="block text-xs font-medium text-[var(--zf-muted)] mb-1.5">
        {label}
      </label>
      <div className="relative group">{children}</div>
    </div>
  )
}

export function LoginSubmit({
  loading,
  disabled,
  children,
  className = '',
}: {
  loading?: boolean
  disabled?: boolean
  children: ReactNode
  className?: string
}) {
  return (
    <button type="submit" disabled={disabled || loading} className={`login-btn-primary ${className}`.trim()}>
      {children}
    </button>
  )
}

export function LoginRemember({
  checked,
  onChange,
  label = 'Remember my username on this device',
  hint,
}: {
  checked: boolean
  onChange: (checked: boolean) => void
  label?: string
  hint?: string
}) {
  return (
    <div className="mt-5">
      <label className="flex items-center gap-2.5 cursor-pointer select-none">
        <input
          type="checkbox"
          checked={checked}
          onChange={(e) => onChange(e.target.checked)}
          className="w-4 h-4 rounded accent-[var(--zf-cta)]"
        />
        <span className="text-sm text-[var(--zf-muted)]">{label}</span>
      </label>
      {hint ? <p className="text-xs text-[var(--zf-tertiary)] mt-1.5 ml-[1.625rem]">{hint}</p> : null}
    </div>
  )
}

export function LoginDivider({ label = 'or' }: { label?: string }) {
  return (
    <div className="relative py-3 mt-2 text-center text-xs uppercase tracking-[0.18em] text-[var(--zf-tertiary)]">
      <span className="relative z-[1] px-3 bg-[var(--zf-tile)]">{label}</span>
      <div className="absolute inset-x-0 top-1/2 -translate-y-1/2 border-t border-[var(--zf-hairline)]" />
    </div>
  )
}

/** @deprecated typo guard — use PremiumLoginShell */
export const PremumLoginShell = PremiumLoginShell
