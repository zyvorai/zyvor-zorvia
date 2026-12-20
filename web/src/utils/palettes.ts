// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

/** Colour palettes for the console. A palette recolours the accent, links, primary buttons, charts and the
 *  dashboard's glow; light/dark stays a separate choice. The values live in styles/palettes.css. */
export type PaletteId = 'zorvia' | 'ocean' | 'aurora' | 'nebula' | 'ember' | 'rose' | 'graphite'

export interface PaletteInfo {
  id: PaletteId
  label: string
  /** Three swatch colours for the picker (not used for theming; the CSS is the source of truth). */
  swatch: [string, string, string]
  /** Fill of primary buttons (white text on it must reach 4.5:1). Primary buttons are Apple blue in every palette (--zf-cta in styles/main.css). */
  cta: string
}

export const PALETTES: PaletteInfo[] = [
  { id: 'zorvia', label: 'Zorvia', swatch: ['#f97316', '#0071e3', '#fdba74'], cta: '#0071e3' },
  { id: 'ocean', label: 'Ocean', swatch: ['#0ea5e9', '#0b66d0', '#7dd3fc'], cta: '#0071e3' },
  { id: 'aurora', label: 'Aurora', swatch: ['#10b981', '#0f766e', '#6ee7b7'], cta: '#0071e3' },
  { id: 'nebula', label: 'Nebula', swatch: ['#8b5cf6', '#6d28d9', '#c4b5fd'], cta: '#0071e3' },
  { id: 'ember', label: 'Ember', swatch: ['#ef4444', '#c2410c', '#fdba74'], cta: '#0071e3' },
  { id: 'rose', label: 'Rose', swatch: ['#ec4899', '#be185d', '#f9a8d4'], cta: '#0071e3' },
  { id: 'graphite', label: 'Graphite', swatch: ['#a1a1aa', '#3f3f46', '#e4e4e7'], cta: '#0071e3' },
]

export const DEFAULT_PALETTE: PaletteId = 'zorvia'

export function isPaletteId(v: unknown): v is PaletteId {
  return typeof v === 'string' && PALETTES.some((p) => p.id === v)
}
