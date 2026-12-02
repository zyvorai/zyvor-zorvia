// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

/**
 * Preserve the page a user was on when their session ends, so signing back in
 * lands them there instead of on the dashboard.
 */

/** Only same-origin console paths are honoured; anything else falls back to /app. */
export function safeReturnTo(raw: string | null | undefined): string | null {
  if (!raw) return null
  // Must be an absolute path inside the console; reject protocol-relative and backslash tricks.
  if (!raw.startsWith('/app') || raw.startsWith('//') || raw.includes('\\')) return null
  if (raw !== '/app' && !/^\/app[/?#]/.test(raw)) return null
  return raw
}

/** `/sign-in` URL that remembers `path` (pathname + search) and optionally why we got here. */
export function signInUrl(path: string, opts: { expired?: boolean } = {}): string {
  const params = new URLSearchParams()
  const next = safeReturnTo(path)
  if (next && next !== '/app') params.set('next', next)
  if (opts.expired) params.set('expired', '1')
  const qs = params.toString()
  return qs ? `/sign-in?${qs}` : '/sign-in'
}
