// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiGet, getToken } from './client'

export interface LoginRequest {
  username: string
  password: string
  totp_code?: string
}

export interface LoginResponse {
  token: string
  user_id: string
  role: string
  username: string
  /** True while the generated bootstrap password is in place; the API refuses everything else. */
  must_change_password?: boolean
}

export interface UserInfo {
  id: string
  username: string
  role: string
  must_change_password?: boolean
  totp_enabled?: boolean
}

const API_BASE = '/api/v1'

export async function login(req: LoginRequest): Promise<LoginResponse> {
  const res = await fetch(`${API_BASE}/auth/login`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(req),
  })
  if (!res.ok) {
    const body = await res.json().catch(() => null) as {
      error?: { code?: string; message?: string; requires_2fa?: boolean }
    } | null
    if (res.status === 403 && (body?.error?.code === 'requires_2fa' || body?.error?.requires_2fa)) {
      const err = new Error(body?.error?.message || '2FA code required') as Error & {
        requires_2fa?: boolean
      }
      err.requires_2fa = true
      throw err
    }
    if (res.status === 401) throw new Error(body?.error?.message || 'Invalid username or password')
    throw new Error(body?.error?.message || 'Login failed')
  }
  return res.json()
}

/**
 * Change the signed-in user's password (`POST /auth/password`). Uses a plain fetch rather than
 * `apiFetch` so a wrong current password (401) shows an error instead of signing the user out.
 * On success every session is revoked, so the caller must sign in again.
 */
export async function changePassword(oldPassword: string, newPassword: string): Promise<void> {
  const token = getToken()
  const res = await fetch(`${API_BASE}/auth/password`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      ...(token ? { Authorization: `Bearer ${token}` } : {}),
    },
    body: JSON.stringify({ old_password: oldPassword, new_password: newPassword }),
  })
  if (!res.ok) {
    const body = await res.json().catch(() => null) as { error?: { message?: string } } | null
    if (res.status === 401) throw new Error(body?.error?.message || 'The current password is not correct')
    throw new Error(body?.error?.message || 'Could not change the password')
  }
}

export async function getMe(): Promise<UserInfo> {
  return apiGet<UserInfo>(`${API_BASE}/auth/me`)
}

export async function listAuthProviders(): Promise<{ id: string; name: string }[]> {
  return apiGet(`${API_BASE}/auth/providers`)
}

export async function startOidc(providerId: string): Promise<{ url: string }> {
  return apiGet(`${API_BASE}/auth/oidc/${encodeURIComponent(providerId)}`)
}
