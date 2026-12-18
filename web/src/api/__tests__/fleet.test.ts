// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, it, expect, vi, beforeEach } from 'vitest'

const storage = new Map<string, string>()
Object.defineProperty(globalThis, 'localStorage', {
  value: {
    getItem: (k: string) => storage.get(k) ?? null,
    setItem: (k: string, v: string) => storage.set(k, v),
    removeItem: (k: string) => storage.delete(k),
  },
  writable: true,
})
const fetchMock = vi.fn()
globalThis.fetch = fetchMock

import { getFleet } from '../fleet'
import { ExperimentalDisabledError } from '../../utils/experimental'

function res(status: number, body: unknown): Response {
  const text = JSON.stringify(body)
  return {
    ok: status >= 200 && status < 300,
    status,
    statusText: '',
    headers: new Headers({ 'content-type': 'application/json' }),
    text: () => Promise.resolve(text),
  } as unknown as Response
}

beforeEach(() => {
  fetchMock.mockReset()
  storage.clear()
})

describe('fleet api', () => {
  it('maps a 403 feature_disabled to ExperimentalDisabledError', async () => {
    fetchMock.mockResolvedValue(
      res(403, { error: { code: 'feature_disabled', message: 'Enterprise feature disabled. Set ZORVIA_EXPERIMENTAL=1 and ZORVIA_FEATURE_FLEET=1' } }),
    )
    const err = await getFleet().catch((e) => e)
    expect(err).toBeInstanceOf(ExperimentalDisabledError)
    expect(err.message).toContain('ZORVIA_FEATURE_FLEET=1')
  })
  it('keeps other failures as plain errors', async () => {
    fetchMock.mockResolvedValue(res(500, { error: { code: 'internal_error', message: 'boom' } }))
    const err = await getFleet().catch((e) => e)
    expect(err).not.toBeInstanceOf(ExperimentalDisabledError)
    expect(err).toBeInstanceOf(Error)
  })
})
