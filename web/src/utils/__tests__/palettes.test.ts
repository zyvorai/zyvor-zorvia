// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { DEFAULT_PALETTE, PALETTES, isPaletteId } from '../palettes'

function luminance(hex: string): number {
  const c = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
  const [r, g, b] = c.map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}
const contrastWithWhite = (hex: string) => 1.05 / (luminance(hex) + 0.05)

describe('palettes', () => {
  it('recognises only known ids and defaults to Zorvia', () => {
    expect(isPaletteId('ocean')).toBe(true)
    expect(isPaletteId('nope')).toBe(false)
    expect(DEFAULT_PALETTE).toBe('zorvia')
  })

  it('keeps white text on every filled button at 4.5:1 or better', () => {
    for (const p of PALETTES) {
      expect(contrastWithWhite(p.cta), `${p.id} ${p.cta}`).toBeGreaterThanOrEqual(4.5)
    }
  })
})
