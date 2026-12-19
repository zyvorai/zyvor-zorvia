// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { shouldRenewToken } from '../tokenRenewal'

function jwt(claims: Record<string, unknown>): string {
  const enc = (o: unknown) => btoa(JSON.stringify(o)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
  return `${enc({ alg: 'HS256' })}.${enc(claims)}.sig`
}

const T0 = 1_800_000_000

describe('shouldRenewToken', () => {
  const token = jwt({ iat: T0, exp: T0 + 3600 })

  it('waits until half of the lifetime is used', () => {
    expect(shouldRenewToken(token, T0)).toBe(false)
    expect(shouldRenewToken(token, T0 + 1799)).toBe(false)
    expect(shouldRenewToken(token, T0 + 1800)).toBe(true)
    expect(shouldRenewToken(token, T0 + 3599)).toBe(true)
  })

  it('never renews a token that has already expired (sign in again instead)', () => {
    expect(shouldRenewToken(token, T0 + 3600)).toBe(false)
    expect(shouldRenewToken(token, T0 + 9999)).toBe(false)
  })

  it('renews a token without an issue time only in its last 30 minutes', () => {
    const legacy = jwt({ exp: T0 + 3600 })
    expect(shouldRenewToken(legacy, T0 + 1799)).toBe(false)
    expect(shouldRenewToken(legacy, T0 + 1800)).toBe(true)
  })

  it('ignores anything that is not a JWT', () => {
    expect(shouldRenewToken('abc', T0)).toBe(false)
    expect(shouldRenewToken('a.!!!.c', T0)).toBe(false)
    expect(shouldRenewToken(jwt({ sub: 'x' }), T0)).toBe(false)
  })
})
