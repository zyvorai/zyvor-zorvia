// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, it, expect } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import { Sparkline, sparklinePoints } from './Sparkline'
import { chartVar, readChartTheme, CHART_FALLBACKS } from './chartTheme'
import { donutArcs, FleetDonut } from './FleetDonut'
import { cpuSeries, trendTargets } from '../../utils/vmTrend'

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

describe('FleetDonut', () => {
  const s = (key: string, value: number) => ({ key, label: key, value, color: 'red' })
  it('splits the circle in proportion and drops empty slices', () => {
    const arcs = donutArcs([s('a', 1), s('b', 3), s('c', 0)], 100, 0)
    expect(arcs.map((a) => a.key)).toEqual(['a', 'b'])
    expect(arcs[0].length).toBeCloseTo(25)
    expect(arcs[1].offset).toBeCloseTo(25)
    expect(arcs[1].length).toBeCloseTo(75)
  })
  it('leaves a gap only between several slices', () => {
    expect(donutArcs([s('a', 1)], 100, 3)[0].length).toBe(100)
    expect(donutArcs([s('a', 1), s('b', 1)], 100, 4)[0].length).toBe(46)
  })
  it('renders the total and an accessible summary, and an empty ring without data', () => {
    const html = renderToStaticMarkup(<FleetDonut slices={[s('running', 2), s('stopped', 1)]} centreLabel="VMs" />)
    expect(html).toContain('2 running, 1 stopped')
    expect(html).toContain('>3<')
    expect(renderToStaticMarkup(<FleetDonut slices={[]} centreLabel="VMs" />)).toContain('no VMs')
  })
})

describe('vmTrend', () => {
  it('reads cpu history and tolerates missing data', () => {
    expect(cpuSeries(undefined)).toEqual([])
    const pt = (cpu: number) => ({ ts: 't', cpu_usage: cpu, memory_usage: 0, disk_usage: 0 })
    expect(cpuSeries({ history: [pt(5), pt(NaN)] })).toEqual([5])
  })
  it('fetches only running VMs and caps the fan-out', () => {
    const vms = [{ name: 'a', state: 'running' }, { name: 'b', state: 'stopped' }, { name: 'c', state: 'running' }]
    expect(trendTargets(vms)).toEqual(['a', 'c'])
    expect(trendTargets(vms, 1)).toEqual(['a'])
  })
})
