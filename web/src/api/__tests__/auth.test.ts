// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, it, expect, vi, beforeEach } from 'vitest'
import { changePassword, login } from '../auth'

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

function json(status: number, data: unknown): Response {
  return {
    ok: status >= 200 && status < 300,
    status,
    json: async () => data,
  } as Response
}

describe('auth api', () => {
  beforeEach(() => {
    fetchMock.mockReset()
    storage.clear()
    storage.set('zorvia_token', 'tok')
  })

  it('login passes the must_change_password flag through', async () => {
    fetchMock.mockResolvedValue(
      json(200, { token: 't', user_id: 'u', role: 'admin', username: 'admin', must_change_password: true }),
    )
    const res = await login({ username: 'admin', password: 'x' })
    expect(res.must_change_password).toBe(true)
  })

  it('changePassword posts both passwords with the bearer token', async () => {
    fetchMock.mockResolvedValue(json(200, { success: true }))
    await changePassword('old-pass', 'new-password')
    const [url, init] = fetchMock.mock.calls[0]
    expect(url).toBe('/api/v1/auth/password')
    expect(init.method).toBe('POST')
    expect(init.headers.Authorization).toBe('Bearer tok')
    expect(JSON.parse(init.body)).toEqual({ old_password: 'old-pass', new_password: 'new-password' })
  })

  it('a wrong current password is an error, not a sign-out', async () => {
    fetchMock.mockResolvedValue(json(401, { error: { message: 'Invalid password' } }))
    await expect(changePassword('bad', 'new-password')).rejects.toThrow('Invalid password')
    expect(storage.get('zorvia_token')).toBe('tok')
  })
})
