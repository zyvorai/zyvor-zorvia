// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { formatHttpErrorBody } from '../utils/apiError'
import { parseJsonResponse } from '../utils/parseJsonResponse'
import { signInUrl } from '../utils/returnTo'
import { shouldRenewToken } from '../utils/tokenRenewal'

const TOKEN_KEY = 'zorvia_token'
const LEGACY_TOKEN_KEYS = ['zyvor_fabric_token', 'vmspawnd_token'] as const

export function getToken(): string | null {
  const token = localStorage.getItem(TOKEN_KEY)
  if (token) return token
  for (const key of LEGACY_TOKEN_KEYS) {
    const legacy = localStorage.getItem(key)
    if (legacy) {
      localStorage.setItem(TOKEN_KEY, legacy)
      localStorage.removeItem(key)
      return legacy
    }
  }
  return null
}

export function setToken(token: string): void {
  localStorage.setItem(TOKEN_KEY, token)
  for (const key of LEGACY_TOKEN_KEYS) {
    localStorage.removeItem(key)
  }
}

export function clearToken(): void {
  localStorage.removeItem(TOKEN_KEY)
  for (const key of LEGACY_TOKEN_KEYS) {
    localStorage.removeItem(key)
  }
}

/** Error for a non-2xx API response; `status` lets callers tell 404/429/5xx apart. */
export class ApiError extends Error {
  readonly status: number
  constructor(status: number, message: string) {
    super(message)
    this.name = 'ApiError'
    this.status = status
  }
}

async function throwApiError(res: Response): Promise<never> {
  const body = await res.text().catch(() => '')
  throw new ApiError(res.status, formatHttpErrorBody(res.status, res.statusText, body))
}

let redirectingToSignIn = false

let renewing = false

/** Swap the stored token for a fresh one once half of its lifetime is gone. Fire and forget:
 *  the request that triggered it still goes out with the current (valid) token, and a failed
 *  renewal changes nothing; the normal 401 handling takes over when the token finally expires. */
function renewTokenIfDue(token: string): void {
  if (renewing || !shouldRenewToken(token, Date.now() / 1000)) return
  renewing = true
  void fetch('/api/v1/auth/refresh', { method: 'POST', headers: { Authorization: `Bearer ${token}` } })
    .then(async (res) => {
      if (!res.ok) return
      const body = (await res.json()) as { token?: string }
      // Do not resurrect a session the user ended (or replaced) while this was in flight.
      if (body.token && getToken() === token) setToken(body.token)
    })
    .catch(() => {})
    .finally(() => {
      renewing = false
    })
}

export async function apiFetch(input: RequestInfo | URL, init?: RequestInit): Promise<Response> {
  const token = getToken()
  if (token) renewTokenIfDue(token)
  const headers = new Headers(init?.headers)

  if (token) {
    headers.set('Authorization', `Bearer ${token}`)
  }

  const response = await fetch(input, { ...init, headers })

  if (response.status === 401) {
    clearToken()
    if (!redirectingToSignIn && window.location.pathname !== '/sign-in' && window.location.pathname !== '/login') {
      // Several in-flight requests can all come back 401; navigate once.
      redirectingToSignIn = true
      window.location.href = signInUrl(window.location.pathname + window.location.search, {
        expired: window.location.pathname.startsWith('/app'),
      })
    }
  }

  return response
}

export async function apiGet<T>(url: string): Promise<T> {
  const res = await apiFetch(url)
  if (!res.ok) await throwApiError(res)
  return parseJsonResponse<T>(res)
}

export async function apiPost<T>(url: string, body?: unknown): Promise<T> {
  const res = await apiFetch(url, {
    method: 'POST',
    headers: body !== undefined ? { 'Content-Type': 'application/json' } : undefined,
    body: body !== undefined ? JSON.stringify(body) : undefined,
  })
  if (!res.ok) await throwApiError(res)
  return parseJsonResponse<T>(res)
}

export async function apiPostVoid(url: string, body?: unknown): Promise<void> {
  const res = await apiFetch(url, {
    method: 'POST',
    headers: body !== undefined ? { 'Content-Type': 'application/json' } : undefined,
    body: body !== undefined ? JSON.stringify(body) : undefined,
  })
  if (!res.ok) await throwApiError(res)
}

export async function apiPut<T>(url: string, body: unknown): Promise<T> {
  const res = await apiFetch(url, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  })
  if (!res.ok) await throwApiError(res)
  return parseJsonResponse<T>(res)
}

export async function apiPutVoid(url: string, body: unknown): Promise<void> {
  const res = await apiFetch(url, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  })
  if (!res.ok) await throwApiError(res)
}

/** DELETE whose response headers carry something the caller shows. */
export async function apiDeleteForHeaders(url: string): Promise<Headers> {
  const res = await apiFetch(url, { method: 'DELETE' })
  if (!res.ok) await throwApiError(res)
  return res.headers
}

export async function apiDelete(url: string): Promise<void> {
  const res = await apiFetch(url, { method: 'DELETE' })
  if (!res.ok) await throwApiError(res)
}
