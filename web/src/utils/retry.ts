// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

/** HTTP status carried by an ApiError (or any error with a numeric `status`). */
export function errorStatus(err: unknown): number | undefined {
  if (err && typeof err === 'object' && 'status' in err) {
    const s = (err as { status?: unknown }).status
    if (typeof s === 'number') return s
  }
  return undefined
}

/** Worth retrying: network failures, 429 and 5xx. Other 4xx (404, 403, ...) will not change. */
export function isRetryableError(err: unknown): boolean {
  const status = errorStatus(err)
  if (status === undefined) return true
  return status === 429 || status >= 500
}

export interface RetryOptions {
  /** Total tries including the first (default 3). */
  attempts?: number
  /** Delay before the 2nd try; doubles each time (default 500 ms). */
  baseMs?: number
  maxMs?: number
  shouldRetry?: (err: unknown) => boolean
  signal?: { aborted: boolean }
}

/** Bounded exponential backoff; rethrows the last error, or immediately for non-retryable ones. */
export async function retryWithBackoff<T>(fn: () => Promise<T>, opts: RetryOptions = {}): Promise<T> {
  const attempts = opts.attempts ?? 3
  const baseMs = opts.baseMs ?? 500
  const maxMs = opts.maxMs ?? 8000
  const shouldRetry = opts.shouldRetry ?? isRetryableError
  for (let i = 1; ; i++) {
    try {
      return await fn()
    } catch (err) {
      if (i >= attempts || opts.signal?.aborted || !shouldRetry(err)) throw err
      const delay = Math.min(maxMs, baseMs * 2 ** (i - 1))
      await new Promise((r) => setTimeout(r, delay))
      if (opts.signal?.aborted) throw err
    }
  }
}
