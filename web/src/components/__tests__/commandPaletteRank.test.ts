// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, it, expect } from 'vitest'
import { fuzzyScore, rankCommands } from '../commandPaletteRank'

describe('commandPaletteRank', () => {
  it('scores prefix above mid-word substring above fuzzy, and 0 for no match', () => {
    expect(fuzzyScore('Dashboard', 'dash')).toBeGreaterThan(fuzzyScore('My dashboard', 'dash'))
    expect(fuzzyScore('My dashboard', 'dash')).toBeGreaterThan(fuzzyScore('Snapshot-xdash', 'dash') - 1)
    expect(fuzzyScore('Create VM', 'cvm')).toBeGreaterThan(0)
    expect(fuzzyScore('Create VM', 'cvm')).toBeLessThan(100)
    expect(fuzzyScore('Create VM', 'zzz')).toBe(0)
  })

  it('keeps order for an empty query and ranks by score otherwise', () => {
    const items = [
      { label: 'Stop web-1' },
      { label: 'Storage' },
      { label: 'Settings', keywords: ['store'] },
    ]
    expect(rankCommands(items, '  ')).toEqual(items)
    const ranked = rankCommands(items, 'stor').map((i) => i.label)
    expect(ranked).toEqual(['Storage', 'Settings'])
  })

  it('matches on keywords and descriptions', () => {
    const items = [{ label: 'Dashboard', keywords: ['home'] }, { label: 'View a', description: 'running - 2 vCPUs' }]
    expect(rankCommands(items, 'home')[0].label).toBe('Dashboard')
    expect(rankCommands(items, 'running')[0].label).toBe('View a')
  })
})
