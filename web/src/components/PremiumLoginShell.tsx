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

/**
 * Single-screen sign-in: an immersive dark stage (animated aurora, fine grid) with the
 * product story on the left and a glass credentials card on the right. It stacks on phones.
 * The stage is dark in both themes, like the product pages of apple.com.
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
      <div className="login-aurora" aria-hidden>
        <i />
        <i />
        <i />
        <span className="login-grid" />
      </div>

      <header className="login-top">{logo}</header>

      <main className="login-stage" aria-label={`Sign in to ${productName}`}>
        <section className="login-hero" aria-label={productName}>
          {heroEyebrow ? <p className="login-eyebrow">{heroEyebrow}</p> : null}
          <h1 className="login-hero-title">{heroTitle}</h1>
          {heroSubheadline ? <p className="login-tagline">{heroSubheadline}</p> : null}
          {pills?.length ? (
            <ul className="login-pill-row" aria-label="Built on">
              {pills.map((pill) => (
                <li key={pill.label} data-tone={pill.tone ?? 'sky'} className="login-pill">
                  <span className="login-pill-dot" aria-hidden />
                  {pill.icon}
                  {pill.label}
                </li>
              ))}
            </ul>
          ) : null}
          {heroCta ? <div className="login-cta">{heroCta}</div> : null}
          {instanceMeta ? <div className="login-instance-meta">{instanceMeta}</div> : null}
        </section>

        <section id="login-sign-in" className="login-panel" aria-label="Credentials">
          <p className="login-form-heading">{panelSubtitle}</p>
          <div className={`login-card ${formClassName}`.trim()}>{children}</div>
          {panelHint ? <p className="login-hint">{panelHint}</p> : null}
        </section>
      </main>

      {footer ? <footer className="login-footer">{footer}</footer> : null}
    </div>
  )
}

export function LoginError({ message, title = 'Unable to sign in' }: { message: string; title?: string }) {
  return (
    <div
      className="zf-tint-danger flex items-start gap-2.5 border rounded-xl p-3 mb-6 login-shake"
      role="alert"
      aria-live="assertive"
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
  label = 'Remember me on this device',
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
