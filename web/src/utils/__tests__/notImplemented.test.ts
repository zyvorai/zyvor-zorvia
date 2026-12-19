// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { ApiError } from '../../api/client'
import { isNotImplemented } from '../notImplemented'

describe('isNotImplemented', () => {
  it('is true only for a 501 response', () => {
    expect(isNotImplemented(new ApiError(501, 'This API is not available on Zorvia yet'))).toBe(true)
    expect(isNotImplemented(new ApiError(500, 'boom'))).toBe(false)
    expect(isNotImplemented(new ApiError(404, 'missing'))).toBe(false)
    expect(isNotImplemented(new Error('501'))).toBe(false)
    expect(isNotImplemented(null)).toBe(false)
  })
})
