// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, it, expect, vi, afterEach } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import ZyvorAddons, { AddonCards, addonStatus } from '../ZyvorAddons'
import { AddonSummary } from '../AddonDialog'
import { installAddon, uninstallAddon, type Addon } from '../../api/addons'

let role = 'admin'
vi.mock('../../contexts/ToastContext', () => ({ useToastContext: () => ({ success: () => {}, error: () => {} }) }))
vi.mock('../../hooks/usePermissions', () => ({ usePermissions: () => ({ canAdmin: role === 'admin' }) }))
afterEach(() => {
  vi.unstubAllGlobals()
  role = 'admin'
})

const addon = (over: Partial<Addon> = {}): Addon => ({
  id: 'netra',
  name: 'Netra',
  description: 'Network observability.',
  version: '0.35.0',
  namespace: 'netra-system',
  creates: ['DaemonSet netra-system/netra-agent'],
  warnings: ['Privileged pods on every node (DaemonSet netra-agent).'],
  after_install: 'Sign in as admin.',
  on_uninstall: 'State volume is deleted.',
  state: 'not_installed',
  ready: false,
  components: [],
  detail: null,
  ...over,
})
const cards = (enabled: boolean, a: Addon) => renderToStaticMarkup(<AddonCards list={{ enabled, addons: [a] }} onPick={() => {}} />)
const buttons = (html: string) => html.match(/<button[^>]*>[^<]*<\/button>/g) ?? []

describe('Zyvor add-ons', () => {
  it('explains how to turn them on and offers nothing while off', () => {
    const html = cards(false, addon({ state: 'unknown' }))
    expect(html).toContain('addons.enabled=true')
    expect(buttons(html)).toHaveLength(1)
    expect(buttons(html)[0]).toContain('disabled')
    expect(html).not.toContain('Status unknown')
  })
  it('offers install, then uninstall once installed', () => {
    expect(buttons(cards(true, addon())).map((b) => b.includes('>Install<'))).toEqual([true])
    const installed = buttons(cards(true, addon({ state: 'installed', ready: true })))
    expect(installed).toHaveLength(1)
    expect(installed[0]).toContain('>Uninstall<')
    expect(buttons(cards(true, addon({ state: 'partial' })))).toHaveLength(2)
  })
  it('does not offer to take over an install made elsewhere', () => {
    const html = cards(true, addon({ state: 'conflict', detail: 'Netra already exists' }))
    expect(html).toContain('Netra already exists')
    expect(buttons(html)).toHaveLength(1)
    expect(buttons(html)[0]).toContain('disabled')
  })
  it('tells ready from not ready', () => {
    expect(addonStatus(addon({ state: 'installed', ready: true })).label).toBe('Installed, ready')
    expect(addonStatus(addon({ state: 'installed' })).label).toBe('Installed, not ready')
  })
  it('lists privileges and objects before installing', () => {
    const html = renderToStaticMarkup(<AddonSummary addon={addon()} kind="install" />)
    expect(html).toContain('Privileged pods on every node')
    expect(html).toContain('DaemonSet netra-system/netra-agent')
    expect(renderToStaticMarkup(<AddonSummary addon={addon()} kind="uninstall" />)).toContain('State volume is deleted.')
  })
  it('shows nothing to a non-admin', () => {
    role = 'user'
    expect(renderToStaticMarkup(<ZyvorAddons />)).toBe('')
  })
  it('calls the add-on routes', async () => {
    const fetch = vi.fn(async (_url: string, _init?: RequestInit) => new Response('{}', { headers: { 'Content-Type': 'application/json' } }))
    vi.stubGlobal('fetch', fetch)
    const storage = { getItem: () => null, setItem: () => {}, removeItem: () => {} }
    vi.stubGlobal('localStorage', storage)
    vi.stubGlobal('sessionStorage', storage)
    await installAddon('netra')
    await uninstallAddon('setura-gateway')
    expect(fetch.mock.calls.map((c) => [String(c[0]), c[1]?.method])).toEqual([
      ['/api/v1/addons/netra/install', 'POST'],
      ['/api/v1/addons/setura-gateway', 'DELETE'],
    ])
  })
})
