// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { getToken } from './client'

export interface TotpEnrollment {
  secret: string
  otpauth_url: string
}

// Plain fetch, not apiFetch: a wrong code or password answers 401, which apiFetch would treat
// as an expired session and sign the user out.
async function totpPost<T>(step: 'setup' | 'verify' | 'disable', body?: unknown): Promise<T> {
  const token = getToken()
  const res = await fetch(`/api/v1/auth/totp/${step}`, {
    method: 'POST',
    headers: {
      ...(body ? { 'Content-Type': 'application/json' } : {}),
      ...(token ? { Authorization: `Bearer ${token}` } : {}),
    },
    body: body ? JSON.stringify(body) : undefined,
  })
  const json = await res.json().catch(() => null) as (T & { error?: { message?: string } | string }) | null
  if (!res.ok) {
    const error = json?.error
    throw new Error((typeof error === 'string' ? error : error?.message) || 'Two-factor request failed')
  }
  return json as T
}

export const setupTotp = () => totpPost<TotpEnrollment>('setup')
export const verifyTotp = (code: string) =>
  totpPost<{ totp_enabled: boolean; sessions_revoked?: boolean }>('verify', { code })
export const disableTotp = (password: string, totpCode: string) =>
  totpPost<{ totp_enabled: boolean; sessions_revoked?: boolean }>('disable', { password, totp_code: totpCode })
