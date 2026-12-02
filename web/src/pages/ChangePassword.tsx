// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { FormEvent, useState } from 'react'
import { useNavigate } from 'react-router'
import { changePassword } from '../api/auth'
import { useAuth } from '../contexts/AuthContext'
import { formatUserError } from '../utils/apiError'

const MIN_LENGTH = 8
const MAX_LENGTH = 72

/** Shown instead of the console while the account still has its generated bootstrap password. */
export default function ChangePassword() {
  const { user, logout } = useAuth()
  const navigate = useNavigate()
  const [current, setCurrent] = useState('')
  const [next, setNext] = useState('')
  const [confirm, setConfirm] = useState('')
  const [error, setError] = useState<string | null>(null)
  const [submitting, setSubmitting] = useState(false)

  const onSubmit = async (e: FormEvent) => {
    e.preventDefault()
    setError(null)
    if (next.length < MIN_LENGTH || next.length > MAX_LENGTH) {
      setError(`The new password must be ${MIN_LENGTH} to ${MAX_LENGTH} characters.`)
      return
    }
    if (next !== confirm) {
      setError('The new passwords do not match.')
      return
    }
    if (next === current) {
      setError('Choose a password different from the generated one.')
      return
    }
    setSubmitting(true)
    try {
      await changePassword(current, next)
      // The server revoked every session, this one included: sign in again.
      logout()
      navigate('/sign-in', { replace: true })
    } catch (err) {
      setError(formatUserError(err))
    } finally {
      setSubmitting(false)
    }
  }

  return (
    <div className="min-h-screen flex items-center justify-center bg-[var(--zf-canvas)] p-4">
      <form
        onSubmit={onSubmit}
        aria-labelledby="change-password-title"
        className="w-full max-w-md rounded-2xl border border-[var(--zf-hairline)] bg-[var(--zf-canvas)] p-6 space-y-4"
      >
        <div>
          <h1 id="change-password-title" className="text-lg font-semibold text-[var(--zf-ink)]">
            Choose a new password
          </h1>
          <p className="mt-1 text-sm text-[var(--zf-muted)]">
            {user?.username ? <><span className="font-mono">{user.username}</span> is using a generated bootstrap password. </> : null}
            Set your own to continue. You will be signed out and can sign in again with it.
          </p>
        </div>
        {error ? (
          <p role="alert" className="text-sm text-[var(--zf-danger)]">
            {error}
          </p>
        ) : null}
        {/* Lets password managers attach the new password to the right account. */}
        <input type="text" name="username" value={user?.username ?? ''} autoComplete="username" readOnly hidden />
        <label className="block text-sm text-[var(--zf-ink)]">
          Current (generated) password
          <input
            type="password"
            name="current-password"
            autoComplete="current-password"
            value={current}
            onChange={(e) => setCurrent(e.target.value)}
            disabled={submitting}
            required
            autoFocus
            className="mt-1 w-full rounded-lg border border-[var(--zf-hairline)] bg-transparent px-3 py-2"
          />
        </label>
        <label className="block text-sm text-[var(--zf-ink)]">
          New password
          <input
            type="password"
            name="new-password"
            autoComplete="new-password"
            value={next}
            onChange={(e) => setNext(e.target.value)}
            disabled={submitting}
            required
            minLength={MIN_LENGTH}
            maxLength={MAX_LENGTH}
            className="mt-1 w-full rounded-lg border border-[var(--zf-hairline)] bg-transparent px-3 py-2"
          />
        </label>
        <label className="block text-sm text-[var(--zf-ink)]">
          Confirm new password
          <input
            type="password"
            name="confirm-password"
            autoComplete="new-password"
            value={confirm}
            onChange={(e) => setConfirm(e.target.value)}
            disabled={submitting}
            required
            className="mt-1 w-full rounded-lg border border-[var(--zf-hairline)] bg-transparent px-3 py-2"
          />
        </label>
        <div className="flex items-center justify-between gap-3">
          <button
            type="button"
            onClick={() => {
              logout()
              navigate('/sign-in', { replace: true })
            }}
            className="text-sm text-[var(--zf-muted)] underline"
          >
            Sign out
          </button>
          <button
            type="submit"
            disabled={submitting || !current || !next || !confirm}
            className="rounded-lg bg-[var(--zf-ink)] px-4 py-2 text-sm font-medium text-[var(--zf-canvas)] disabled:opacity-50"
          >
            {submitting ? 'Saving…' : 'Change password'}
          </button>
        </div>
      </form>
    </div>
  )
}
