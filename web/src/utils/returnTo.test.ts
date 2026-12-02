// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { safeReturnTo, signInUrl } from './returnTo'

describe('safeReturnTo', () => {
  it('accepts console paths with query and hash', () => {
    expect(safeReturnTo('/app/vms?q=web#x')).toBe('/app/vms?q=web#x')
    expect(safeReturnTo('/app')).toBe('/app')
  })
  it('rejects external, protocol-relative and non-console targets', () => {
    expect(safeReturnTo('https://evil.example/app')).toBeNull()
    expect(safeReturnTo('//evil.example')).toBeNull()
    expect(safeReturnTo('/application')).toBeNull()
    expect(safeReturnTo('/app\\..\\x')).toBeNull()
    expect(safeReturnTo('/sign-in')).toBeNull()
    expect(safeReturnTo('')).toBeNull()
    expect(safeReturnTo(null)).toBeNull()
  })
})

describe('signInUrl', () => {
  it('keeps the page and marks expiry', () => {
    expect(signInUrl('/app/vms?q=a', { expired: true })).toBe('/sign-in?next=%2Fapp%2Fvms%3Fq%3Da&expired=1')
  })
  it('omits next for the dashboard and for unsafe paths', () => {
    expect(signInUrl('/app')).toBe('/sign-in')
    expect(signInUrl('//x')).toBe('/sign-in')
    expect(signInUrl('/app', { expired: true })).toBe('/sign-in?expired=1')
  })
})
