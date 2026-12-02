// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, it, expect, vi, afterEach } from 'vitest'
import { retryWithBackoff, isRetryableError } from './retry'
import { ApiError } from '../api/client'

afterEach(() => vi.useRealTimers())

describe('isRetryableError', () => {
  it('retries network errors, 429 and 5xx but not other 4xx', () => {
    expect(isRetryableError(new TypeError('Failed to fetch'))).toBe(true)
    expect(isRetryableError(new ApiError(429, 'x'))).toBe(true)
    expect(isRetryableError(new ApiError(500, 'x'))).toBe(true)
    expect(isRetryableError(new ApiError(404, 'x'))).toBe(false)
    expect(isRetryableError(new ApiError(403, 'x'))).toBe(false)
  })
})

describe('retryWithBackoff', () => {
  it('does not retry a 404', async () => {
    const fn = vi.fn().mockRejectedValue(new ApiError(404, 'nope'))
    await expect(retryWithBackoff(fn, { baseMs: 1 })).rejects.toThrow('nope')
    expect(fn).toHaveBeenCalledTimes(1)
  })

  it('stops after the bounded number of attempts on 500', async () => {
    const fn = vi.fn().mockRejectedValue(new ApiError(500, 'boom'))
    await expect(retryWithBackoff(fn, { attempts: 3, baseMs: 1 })).rejects.toThrow('boom')
    expect(fn).toHaveBeenCalledTimes(3)
  })

  it('backs off exponentially', async () => {
    vi.useFakeTimers()
    const fn = vi.fn().mockRejectedValue(new ApiError(503, 'x'))
    const p = retryWithBackoff(fn, { attempts: 3, baseMs: 100 }).catch(() => undefined)
    await vi.advanceTimersByTimeAsync(0)
    expect(fn).toHaveBeenCalledTimes(1)
    await vi.advanceTimersByTimeAsync(99)
    expect(fn).toHaveBeenCalledTimes(1)
    await vi.advanceTimersByTimeAsync(1)
    expect(fn).toHaveBeenCalledTimes(2)
    await vi.advanceTimersByTimeAsync(199)
    expect(fn).toHaveBeenCalledTimes(2)
    await vi.advanceTimersByTimeAsync(1)
    expect(fn).toHaveBeenCalledTimes(3)
    await p
  })

  it('returns on eventual success', async () => {
    const fn = vi.fn().mockRejectedValueOnce(new ApiError(502, 'x')).mockResolvedValue('ok')
    await expect(retryWithBackoff(fn, { baseMs: 1 })).resolves.toBe('ok')
  })
})
