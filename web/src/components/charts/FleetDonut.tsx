// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

export interface DonutSlice {
  key: string
  label: string
  value: number
  color: string
}

export interface DonutArc extends DonutSlice {
  /** Stroke-dasharray length of this slice and the offset where it starts, in circumference units. */
  length: number
  offset: number
}

/** Lay slices around a circle of the given circumference. Zero and negative values are dropped (exported for tests). */
export function donutArcs(slices: DonutSlice[], circumference: number, gap = 0): DonutArc[] {
  const live = slices.filter((s) => Number.isFinite(s.value) && s.value > 0)
  const total = live.reduce((a, s) => a + s.value, 0)
  if (total === 0) return []
  const g = live.length > 1 ? gap : 0
  let offset = 0
  return live.map((s) => {
    const share = (s.value / total) * circumference
    const arc = { ...s, length: Math.max(0, share - g), offset }
    offset += share
    return arc
  })
}

/** Dependency-free donut with the total in the centre. Renders an empty ring when there is no data. */
export function FleetDonut({ slices, centreLabel, size = 132 }: { slices: DonutSlice[]; centreLabel: string; size?: number }) {
  const stroke = 16
  const r = (size - stroke) / 2
  const c = 2 * Math.PI * r
  const arcs = donutArcs(slices, c, 3)
  const total = arcs.reduce((a, s) => a + s.value, 0)
  const summary = arcs.map((a) => `${a.value} ${a.label.toLowerCase()}`).join(', ')
  return (
    <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} role="img" aria-label={`Fleet by state: ${summary || 'no VMs'}`}>
      <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke="var(--zf-well, #f2f2f7)" strokeWidth={stroke} />
      <g transform={`rotate(-90 ${size / 2} ${size / 2})`}>
        {arcs.map((a) => (
          <circle
            key={a.key}
            cx={size / 2}
            cy={size / 2}
            r={r}
            fill="none"
            stroke={a.color}
            strokeWidth={stroke}
            strokeLinecap="butt"
            strokeDasharray={`${a.length} ${c - a.length}`}
            strokeDashoffset={-a.offset}
          >
            <title>{`${a.label}: ${a.value}`}</title>
          </circle>
        ))}
      </g>
      <text x="50%" y="48%" textAnchor="middle" dominantBaseline="central" fontSize={size * 0.26} fontWeight={600} fill="var(--zf-ink, #1d1d1f)">
        {total}
      </text>
      <text x="50%" y="66%" textAnchor="middle" dominantBaseline="central" fontSize={size * 0.09} fill="var(--zf-muted, #6e6e73)">
        {centreLabel}
      </text>
    </svg>
  )
}

export default FleetDonut
