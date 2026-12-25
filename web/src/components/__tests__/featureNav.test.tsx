// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, it, expect, vi } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import { MemoryRouter } from 'react-router'
import { ALL_NAV_ITEMS, isFeatureOn, isPathOn, type ConsolePages } from '../../navigation/navConfig'
import ConsoleLayout from '../ConsoleLayout'

const state = vi.hoisted(() => ({ pages: null as Record<string, boolean> | null }))
vi.mock('../../contexts/PlatformInfoContext', () => ({
  usePlatformInfo: () => ({ consolePages: state.pages }),
}))
vi.mock('../../contexts/AuthContext', () => ({ useAuth: () => ({ user: { username: 'a' }, logout: () => {} }) }))
vi.mock('../../hooks/usePermissions', () => ({ usePermissions: () => ({ canAdmin: true }) }))
vi.mock('../CommandPalette', () => ({ default: () => null }))
vi.mock('../Breadcrumb', () => ({ default: () => null }))
vi.mock('../HelpDialog', () => ({ default: () => null }))
vi.mock('../ConnectionStatus', () => ({ default: () => null }))
vi.mock('../AssistantPanel', () => ({ default: () => null }))
vi.mock('../WhatsNew', () => ({ default: () => null }))
vi.mock('../ThemePicker', () => ({ default: () => null }))
vi.mock('../ThemeToggle', () => ({ default: () => null }))

const GATED = ['/app/autoscaler', '/app/certificates', '/app/dr-pairs', '/app/fleet', '/app/volume-encryption']
const off: ConsolePages = { autoscaler: false, certificates: false, 'dr-pairs': false, fleet: false, 'volume-encryption': false }

const menu = (pages: ConsolePages) => {
  state.pages = pages
  return renderToStaticMarkup(<MemoryRouter><ConsoleLayout>x</ConsoleLayout></MemoryRouter>)
}

describe('gated pages in navigation', () => {
  it('gates exactly the pages that are empty when switched off', () => {
    expect(ALL_NAV_ITEMS.filter((i) => i.feature).map((i) => i.path).sort()).toEqual(GATED)
  })
  it.each([['off', off], ['not read yet', null]])('leaves them out of the menu when %s', (_, pages) => {
    const html = menu(pages)
    for (const path of GATED) expect(html).not.toContain(`href="${path}"`)
    expect(html).toContain('href="/app/disk-images"')
    expect(html).toContain('href="/app/snapshots"')
  })
  it('shows only the ones the server reports on', () => {
    const html = menu({ ...off, fleet: true })
    expect(html).toContain('href="/app/fleet"')
    expect(html).not.toContain('href="/app/dr-pairs"')
  })
  it('applies the same rule to search, pinned and recent pages', () => {
    expect(isPathOn('/app/certificates', off)).toBe(false)
    expect(isPathOn('/app/certificates?x=1', { certificates: true })).toBe(true)
    expect(isPathOn('/app/vms/web1', null)).toBe(true)
    expect(isFeatureOn({}, null)).toBe(true)
  })
})
