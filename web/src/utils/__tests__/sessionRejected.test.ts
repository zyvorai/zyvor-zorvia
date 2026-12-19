// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { isSessionRejected } from '../sessionRejected'

describe('isSessionRejected', () => {
  it('is true for 401 and 403', () => {
    expect(isSessionRejected({ status: 401 })).toBe(true)
    expect(isSessionRejected({ status: 403 })).toBe(true)
  })
  it('is false for transient failures', () => {
    expect(isSessionRejected({ status: 429 })).toBe(false)
    expect(isSessionRejected({ status: 503 })).toBe(false)
    expect(isSessionRejected(new TypeError('Failed to fetch'))).toBe(false)
  })
})
