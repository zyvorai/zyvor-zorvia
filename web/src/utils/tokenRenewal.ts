// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

/** Sliding sessions: while the user is active the console swaps its token for a fresh one. */

interface TokenTimes {
  iat?: number
  exp?: number
}

function readTimes(token: string): TokenTimes | null {
  const part = token.split('.')[1]
  if (!part) return null
  try {
    const json = atob(part.replace(/-/g, '+').replace(/_/g, '/'))
    const claims = JSON.parse(json) as TokenTimes
    return typeof claims.exp === 'number' ? claims : null
  } catch {
    return null
  }
}

/** Tokens minted before renewal existed carry no issue time: renew them in their last half hour. */
const LEGACY_WINDOW_SECONDS = 30 * 60

/** True once a still-valid token has used up half of its lifetime. `nowSeconds` is Unix time. */
export function shouldRenewToken(token: string, nowSeconds: number): boolean {
  const t = readTimes(token)
  if (!t || t.exp === undefined || nowSeconds >= t.exp) return false
  if (t.iat && t.iat > 0 && t.exp > t.iat) {
    return nowSeconds >= t.iat + (t.exp - t.iat) / 2
  }
  return t.exp - nowSeconds <= LEGACY_WINDOW_SECONDS
}
