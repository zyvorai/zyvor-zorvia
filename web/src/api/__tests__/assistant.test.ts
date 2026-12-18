// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { beforeEach, describe, expect, it, vi } from 'vitest'
import { assistantApprove, assistantChat, getAssistantStatus, resetAssistantStatusCache } from '../assistant'

const storage = new Map<string, string>()
Object.defineProperty(globalThis, 'localStorage', {
  value: {
    getItem: (k: string) => storage.get(k) ?? null,
    setItem: (k: string, v: string) => storage.set(k, v),
    removeItem: (k: string) => storage.delete(k),
  },
  writable: true,
  configurable: true,
})

const fetchMock = vi.fn()
globalThis.fetch = fetchMock

const okJson = (data: unknown, status = 200) =>
  new Response(JSON.stringify(data), { status, headers: { 'content-type': 'application/json' } })

beforeEach(() => {
  storage.clear()
  resetAssistantStatusCache()
  fetchMock.mockReset()
  storage.set('zorvia_token', 'jwt-1')
})

describe('assistant API', () => {
  it('reads status with the signed-in token', async () => {
    fetchMock.mockResolvedValue(okJson({ enabled: true, model: 'm' }))
    expect(await getAssistantStatus()).toEqual({ enabled: true, model: 'm' })
    const [url, init] = fetchMock.mock.calls[0]
    expect(url).toBe('/api/v1/assistant/status')
    expect((init.headers as Headers).get('Authorization')).toBe('Bearer jwt-1')
  })

  it('treats 404 (off), errors and enabled:false as unavailable', async () => {
    fetchMock.mockResolvedValueOnce(okJson({ error: 'NOT_FOUND' }, 404))
    expect(await getAssistantStatus()).toBeNull()
    resetAssistantStatusCache()
    fetchMock.mockRejectedValueOnce(new Error('network'))
    expect(await getAssistantStatus()).toBeNull()
    resetAssistantStatusCache()
    fetchMock.mockResolvedValueOnce(okJson({ enabled: false, model: 'm' }))
    expect(await getAssistantStatus()).toBeNull()
  })

  it('asks the server only once per session, even when off or concurrent', async () => {
    fetchMock.mockResolvedValue(okJson({ error: 'NOT_FOUND' }, 404))
    const [a, b] = await Promise.all([getAssistantStatus(), getAssistantStatus()])
    expect(a).toBeNull()
    expect(b).toBeNull()
    expect(await getAssistantStatus()).toBeNull()
    expect(fetchMock).toHaveBeenCalledTimes(1)
  })

  it('caches the enabled result and asks again after the token changes', async () => {
    fetchMock.mockImplementation(async () => okJson({ enabled: true, model: 'm' }))
    await getAssistantStatus()
    await getAssistantStatus()
    expect(fetchMock).toHaveBeenCalledTimes(1)
    storage.set('zorvia_token', 'jwt-2')
    expect(await getAssistantStatus()).toEqual({ enabled: true, model: 'm' })
    expect(fetchMock).toHaveBeenCalledTimes(2)
    storage.delete('zorvia_token')
    await getAssistantStatus()
    expect(fetchMock).toHaveBeenCalledTimes(3)
  })

  it('posts the chat history as JSON', async () => {
    const reply = { status: 'done', reply: 'hi', steps: [], turns: 1 }
    fetchMock.mockResolvedValue(okJson(reply))
    const msgs = [{ role: 'user' as const, content: 'hello' }]
    expect(await assistantChat(msgs)).toEqual(reply)
    const [url, init] = fetchMock.mock.calls[0]
    expect(url).toBe('/api/v1/assistant/chat')
    expect(init.method).toBe('POST')
    expect(JSON.parse(init.body)).toEqual({ messages: msgs })
  })

  it('approve sends only tool, arguments and token', async () => {
    fetchMock.mockResolvedValue(okJson({ status: 'done', ok: true }))
    await assistantApprove({
      tool: 'delete_vm',
      arguments: { name: 'web-1' },
      approval_token: 'zat1.x.y',
      // extra fields from a pending card must not be forwarded
      ...({ plan: { big: true } } as object),
    })
    const [url, init] = fetchMock.mock.calls[0]
    expect(url).toBe('/api/v1/assistant/approve')
    expect(JSON.parse(init.body)).toEqual({
      tool: 'delete_vm',
      arguments: { name: 'web-1' },
      approval_token: 'zat1.x.y',
    })
  })

  it('surfaces server errors from chat', async () => {
    fetchMock.mockResolvedValue(okJson({ error: 'RATE_LIMITED', message: 'Too many assistant requests.' }, 429))
    await expect(assistantChat([{ role: 'user', content: 'x' }])).rejects.toMatchObject({ status: 429 })
  })
})
