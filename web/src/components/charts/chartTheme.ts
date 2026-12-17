// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

/** Chart colours resolved from the design tokens (tokens.css --zs-*, main.css --zf-*), so charts follow light/dark. */

export const CHART_TOKENS = {
  ok: '--zs-ok',
  info: '--zs-info',
  warn: '--zs-warn',
  bad: '--zs-bad',
  idle: '--zs-idle',
  ink: '--zf-ink',
  muted: '--zf-muted',
  grid: '--zf-hairline',
  surface: '--zf-canvas',
} as const

export type ChartTokenName = keyof typeof CHART_TOKENS

/** Fallbacks used when CSS variables cannot be read (SSR, tests). Match the light theme. */
export const CHART_FALLBACKS: Record<ChartTokenName, string> = {
  ok: '#1f9d55',
  info: '#2f7bff',
  warn: '#d98100',
  bad: '#d93025',
  idle: '#98989f',
  ink: '#1d1d1f',
  muted: '#6e6e73',
  grid: '#e5e5ea',
  surface: '#ffffff',
}

/** Brand accent stops (orange, from brand/tokens.css). */
export const CHART_BRAND_STOPS = ['#f97316', '#fb923c', '#fdba74'] as const

/** CSS colour reference for use in SVG/CSS (live: follows theme changes without re-render). */
export function chartVar(name: ChartTokenName): string {
  return `var(${CHART_TOKENS[name]}, ${CHART_FALLBACKS[name]})`
}

/** Resolved colour values for libraries that need literal colours (e.g. canvas). Read at call time. */
export function readChartTheme(el?: Element | null): Record<ChartTokenName, string> {
  const out = { ...CHART_FALLBACKS }
  if (typeof document === 'undefined') return out
  const style = getComputedStyle(el ?? document.documentElement)
  for (const key of Object.keys(CHART_TOKENS) as ChartTokenName[]) {
    const v = style.getPropertyValue(CHART_TOKENS[key]).trim()
    if (v) out[key] = v
  }
  return out
}
