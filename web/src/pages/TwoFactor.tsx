// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { FormEvent, useCallback, useEffect, useState } from 'react'
import { useNavigate } from 'react-router'
import { getMe } from '../api/auth'
import { disableTotp, setupTotp, verifyTotp, TotpEnrollment } from '../api/twoFactor'
import { useAuth } from '../contexts/AuthContext'
import { useToastContext } from '../contexts/ToastContext'
import CopyButton from '../components/CopyButton'
import ErrorBanner from '../components/ErrorBanner'
import { PageHeader } from '../components/ui'
import { formatUserError } from '../utils/apiError'

const inputCls = 'w-full bg-[var(--zf-surface)] border border-[var(--zf-hairline)] rounded px-3 py-1.5 text-sm'
const labelCls = 'block text-xs font-medium text-[var(--zf-muted)] mb-1'
const cardCls = 'bg-[var(--zf-surface)] rounded-xl border border-[var(--zf-hairline)] p-5 space-y-4 max-w-xl'

export default function TwoFactor() {
  const { logout } = useAuth()
  const navigate = useNavigate()
  const toast = useToastContext()
  // null while unknown, so neither form is offered on a guess.
  const [enabled, setEnabled] = useState<boolean | null>(null)
  const [loadError, setLoadError] = useState<string | null>(null)
  const [enrollment, setEnrollment] = useState<TotpEnrollment | null>(null)
  const [code, setCode] = useState('')
  const [password, setPassword] = useState('')
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)

  const load = useCallback(async () => {
    setLoadError(null)
    try {
      setEnabled(!!(await getMe()).totp_enabled)
    } catch (e) {
      setLoadError(formatUserError(e))
    }
  }, [])

  useEffect(() => { void load() }, [load])

  const run = async (action: () => Promise<void>) => {
    setBusy(true)
    setError(null)
    try {
      await action()
    } catch (e) {
      setError(formatUserError(e))
    } finally {
      setBusy(false)
    }
  }

  const start = () => run(async () => {
    setEnrollment(await setupTotp())
    setCode('')
  })

  const confirm = (e: FormEvent) => {
    e.preventDefault()
    void run(async () => {
      await verifyTotp(code.trim())
      toast.success('Two-factor sign-in is on')
      setEnrollment(null)
      setCode('')
      setEnabled(true)
    })
  }

  const turnOff = (e: FormEvent) => {
    e.preventDefault()
    void run(async () => {
      const res = await disableTotp(password, code.trim())
      toast.success('Two-factor sign-in is off')
      setPassword('')
      setCode('')
      setEnabled(false)
      if (res.sessions_revoked) {
        logout()
        navigate('/sign-in', { replace: true })
      }
    })
  }

  const codeField = (
    <div>
      <label htmlFor="totp-code" className={labelCls}>6-digit code from your authenticator app</label>
      <input
        id="totp-code"
        inputMode="numeric"
        autoComplete="one-time-code"
        maxLength={6}
        className={inputCls}
        value={code}
        onChange={(e) => setCode(e.target.value.replace(/\D/g, ''))}
      />
    </div>
  )

  return (
    <div className="space-y-6">
      <PageHeader
        title="Two-factor sign-in"
        description="Ask for a code from an authenticator app as well as your password"
      />

      {loadError && <ErrorBanner title="Could not load your account" headline={loadError} onRetry={() => void load()} />}
      {error && <ErrorBanner title="Two-factor sign-in" headline={error} />}

      {enabled === false && !enrollment && (
        <div className={cardCls}>
          <p className="text-sm text-[var(--zf-ink)]">Two-factor sign-in is <strong>off</strong> for your account.</p>
          <button type="button" className="zf-btn zf-btn-primary zf-btn-sm" disabled={busy} onClick={() => void start()}>
            Set up two-factor sign-in
          </button>
        </div>
      )}

      {enrollment && (
        <form className={cardCls} onSubmit={confirm}>
          <p className="text-sm text-[var(--zf-ink)]">
            In your authenticator app, add an account and enter this key (time-based, 6 digits):
          </p>
          <div className="flex flex-wrap items-center gap-2">
            <code className="font-mono text-sm text-[var(--zf-ink)] break-all">{enrollment.secret}</code>
            <CopyButton text={enrollment.secret} label="Copy key" />
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <a className="text-sm text-[var(--zf-link)]" href={enrollment.otpauth_url}>Open in an authenticator on this device</a>
            <CopyButton text={enrollment.otpauth_url} label="Copy setup link" />
          </div>
          {codeField}
          <div className="flex gap-2">
            <button type="submit" className="zf-btn zf-btn-primary zf-btn-sm" disabled={busy || code.length !== 6}>Turn on</button>
            <button type="button" className="zf-btn zf-btn-ghost zf-btn-sm" onClick={() => { setEnrollment(null); setError(null) }}>Cancel</button>
          </div>
        </form>
      )}

      {enabled === true && (
        <form className={cardCls} onSubmit={turnOff}>
          <p className="text-sm text-[var(--zf-ink)]">Two-factor sign-in is <strong>on</strong> for your account.</p>
          <p className="text-sm text-[var(--zf-muted)]">To turn it off, enter your password and a current code.</p>
          <div>
            <label htmlFor="totp-password" className={labelCls}>Password</label>
            <input id="totp-password" type="password" autoComplete="current-password" className={inputCls} value={password} onChange={(e) => setPassword(e.target.value)} />
          </div>
          {codeField}
          <button type="submit" className="zf-btn zf-btn-danger zf-btn-sm" disabled={busy || !password || code.length !== 6}>Turn off</button>
        </form>
      )}
    </div>
  )
}
