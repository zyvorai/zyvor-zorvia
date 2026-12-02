// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { GO_SHORTCUTS } from '../navShortcuts'
import { helpShortcuts } from '../helpShortcuts'

describe('go shortcuts', () => {
  it('has unique keys and only console paths', () => {
    const keys = GO_SHORTCUTS.map((g) => g.key)
    expect(new Set(keys).size).toBe(keys.length)
    for (const g of GO_SHORTCUTS) expect(g.path).toMatch(/^\/app(\/|$)/)
  })
  it('advertises exactly the shortcuts that are implemented', () => {
    const advertised = helpShortcuts.filter((s) => s.keys[0] === 'g').map((s) => s.keys[1]).sort()
    expect(advertised).toEqual(GO_SHORTCUTS.map((g) => g.key).sort())
  })
})
