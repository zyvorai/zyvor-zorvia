// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, it, expect, vi, afterEach } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import { MemoryRouter } from 'react-router'
import Snapshots from '../Snapshots'
import { listAllSnapshots } from '../../api/snapshots'
import { getConsolePages } from '../../api/features'

vi.mock('../../contexts/ToastContext', () => ({ useToastContext: () => ({ success: () => {}, error: () => {} }) }))

const reply = (body: unknown) => {
  const fetch = vi.fn(async (_url: string) => new Response(JSON.stringify(body), { headers: { 'Content-Type': 'application/json' } }))
  vi.stubGlobal('fetch', fetch)
  const storage = { getItem: () => null, setItem: () => {}, removeItem: () => {} }
  vi.stubGlobal('localStorage', storage)
  vi.stubGlobal('sessionStorage', storage)
  return fetch
}
afterEach(() => vi.unstubAllGlobals())

describe('Snapshots page', () => {
  it('starts on all VMs with a picker and no VM name to type', () => {
    const html = renderToStaticMarkup(<MemoryRouter><Snapshots /></MemoryRouter>)
    expect(html).toContain('<select id="snapshot-vm-name"')
    expect(html).toContain('All VMs')
    expect(html).not.toContain('Enter VM name')
  })
  it('lists every snapshot with one request', async () => {
    const fetch = reply([])
    await listAllSnapshots()
    expect(fetch).toHaveBeenCalledTimes(1)
    expect(String(fetch.mock.calls[0][0])).toMatch(/\/api\/snapshots$/)
  })
})

describe('getConsolePages', () => {
  it('returns the map the server reports', async () => {
    reply({ console_pages: { fleet: true } })
    await expect(getConsolePages()).resolves.toEqual({ fleet: true })
  })
  it('rejects an answer without it', async () => {
    reply({ features: [] })
    await expect(getConsolePages()).rejects.toThrow()
  })
})
