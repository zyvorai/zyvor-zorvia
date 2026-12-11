// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { chartVar, type ChartTokenName } from './chartTheme'

interface SparklineProps {
  values: number[]
  width?: number
  height?: number
  tone?: ChartTokenName
  label?: string
  className?: string
}

/** Build the SVG polyline points for a series (exported for tests). Returns '' for fewer than 2 finite points. */
export function sparklinePoints(values: number[], width: number, height: number, pad = 2): string {
  const v = values.filter((n) => Number.isFinite(n))
  if (v.length < 2) return ''
  const min = Math.min(...v)
  const max = Math.max(...v)
  const span = max - min || 1
  const step = (width - pad * 2) / (v.length - 1)
  return v
    .map((n, i) => {
      const x = pad + i * step
      const y = max === min ? height / 2 : pad + (1 - (n - min) / span) * (height - pad * 2)
      return `${x.toFixed(1)},${y.toFixed(1)}`
    })
    .join(' ')
}

/** Tiny dependency-free trend line. Renders nothing without real data. */
export function Sparkline({ values, width = 96, height = 28, tone = 'info', label, className }: SparklineProps) {
  const points = sparklinePoints(values, width, height)
  if (!points) return null
  return (
    <svg
      className={className}
      width={width}
      height={height}
      viewBox={`0 0 ${width} ${height}`}
      role={label ? 'img' : undefined}
      aria-label={label}
      aria-hidden={label ? undefined : true}
    >
      <polyline points={points} fill="none" stroke={chartVar(tone)} strokeWidth={1.75} strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  )
}

export default Sparkline
