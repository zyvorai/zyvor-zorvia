// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, it, expect } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import { Sparkline, sparklinePoints } from './Sparkline'
import { chartVar, readChartTheme, CHART_FALLBACKS } from './chartTheme'

describe('Sparkline', () => {
  it('maps min to the bottom and max to the top', () => {
    const pts = sparklinePoints([1, 3, 2], 100, 20, 0).split(' ')
    expect(pts).toHaveLength(3)
    expect(pts[0]).toBe('0.0,20.0')
    expect(pts[1]).toBe('50.0,0.0')
  })
  it('renders nothing for fewer than two points, and a line otherwise', () => {
    expect(renderToStaticMarkup(<Sparkline values={[1]} />)).toBe('')
    expect(renderToStaticMarkup(<Sparkline values={[1, 2, NaN, 4]} label="trend" />)).toContain('<polyline')
  })
})

describe('chartTheme', () => {
  it('builds var() references with fallbacks and resolves a theme', () => {
    expect(chartVar('ok')).toBe('var(--zs-ok, #1f9d55)')
    expect(readChartTheme().info).toBeTruthy()
    expect(Object.keys(readChartTheme())).toEqual(Object.keys(CHART_FALLBACKS))
  })
})
