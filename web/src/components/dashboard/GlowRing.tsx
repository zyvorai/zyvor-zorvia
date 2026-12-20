// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useEffect, useId, useState, type ReactNode } from 'react'

/** Stroke length for a ring: the visible arc for `percent` (0-100) on a circle of `circumference`. */
export function ringDash(percent: number, circumference: number): number {
  const p = Number.isFinite(percent) ? Math.max(0, Math.min(100, percent)) : 0
  return (p / 100) * circumference
}

export interface GlowRingProps {
  percent: number
  label: string
  /** Big text in the middle, e.g. "86%". */
  value: ReactNode
  /** Small line under the label. */
  sub?: ReactNode
  /** CSS colour (or var()) at the start of the arc; `to` is the end colour. */
  from?: string
  to?: string
  size?: number
}

/** A large ring gauge with a gradient arc and a soft glow. The arc grows in on mount. */
export function GlowRing({
  percent,
  label,
  value,
  sub,
  from = 'var(--zb-brand)',
  to = 'var(--zb-brand-soft)',
  size = 148,
}: GlowRingProps) {
  const id = useId().replace(/:/g, '')
  const stroke = 12
  const r = (size - stroke) / 2
  const c = 2 * Math.PI * r
  const [shown, setShown] = useState(0)
  useEffect(() => {
    const t = requestAnimationFrame(() => setShown(percent))
    return () => cancelAnimationFrame(t)
  }, [percent])
  const dash = ringDash(shown, c)
  const pct = Math.round(Math.max(0, Math.min(100, percent)))
  return (
    <figure className="zd-ring" aria-label={`${label}: ${pct}%`}>
      <div className="zd-ring-dial" style={{ width: size, height: size }}>
        <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} aria-hidden>
          <defs>
            <linearGradient id={`g${id}`} x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stopColor={from} />
              <stop offset="100%" stopColor={to} />
            </linearGradient>
          </defs>
          <circle cx={size / 2} cy={size / 2} r={r} fill="none" className="zd-ring-track" strokeWidth={stroke} />
          <circle
            cx={size / 2}
            cy={size / 2}
            r={r}
            fill="none"
            stroke={`url(#g${id})`}
            strokeWidth={stroke}
            strokeLinecap="round"
            strokeDasharray={`${dash} ${c}`}
            transform={`rotate(-90 ${size / 2} ${size / 2})`}
            className="zd-ring-arc"
            style={{ color: from }}
          />
        </svg>
        <div className="zd-ring-mid">
          <b>{value}</b>
        </div>
      </div>
      <figcaption>
        <span>{label}</span>
        {sub ? <small>{sub}</small> : null}
      </figcaption>
    </figure>
  )
}
