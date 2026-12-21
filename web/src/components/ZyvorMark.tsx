// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

// Sources of truth are in brand/ (regenerate with brand/generate.py). These inline copies follow the page ink
// through currentColor so they work in light and dark. The orange is the single brand accent.
const ORANGE = '#f97316'

/** The in-app z: three strokes, the diagonal in the accent. No background tile. */
export default function ProductMark({
  className = 'w-6 h-6',
  title,
}: {
  className?: string
  title?: string
}) {
  return (
    <svg
      viewBox="0 0 512 512"
      className={className}
      role={title ? 'img' : undefined}
      aria-label={title}
      aria-hidden={title ? undefined : true}
      focusable="false"
      fill="none"
      strokeWidth="46"
      strokeLinecap="round"
      strokeLinejoin="round"
      style={{ color: 'var(--zf-ink, #1d1d1f)' }}
    >
      {title ? <title>{title}</title> : null}
      <path d="M130 150H382" stroke="currentColor" />
      <path d="M382 150L130 362" stroke={ORANGE} />
      <path d="M130 362H382" stroke="currentColor" />
    </svg>
  )
}

/** The Zorvia wordmark. Height follows the font size of the parent (1.05em); colour follows `color`. */
export function Wordmark({ className = '', title = 'Zorvia' }: { className?: string; title?: string }) {
  return (
    <svg
      viewBox="-3 -9 392 98"
      className={className}
      style={{ height: '1.05em', width: 'auto', color: 'var(--zf-ink, #1d1d1f)' }}
      role="img"
      aria-label={title}
      focusable="false"
      fill="none"
      strokeWidth="12"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <title>{title}</title>
      <g stroke="currentColor">
        <path d="M8 24H58L8 76H58" />
        <circle cx="112" cy="50" r="28" />
        <path d="M166 24V76M166 48Q166 24 194 26" />
        <path d="M298 24V76" />
        <circle cx="352" cy="50" r="28" />
        <path d="M380 24V76" />
        <circle cx="298" cy="2" r="6" fill="currentColor" stroke="none" />
      </g>
      <path stroke={ORANGE} d="M220 24L246 76L272 24" />
    </svg>
  )
}

/** The wordmark is the lockup. With showWordmark={false} only the small z is drawn. */
export function ZorviaLockup({
  className = '',
  markClassName = 'w-6 h-6',
  wordmarkClassName = '',
  showWordmark = true,
}: {
  className?: string
  markClassName?: string
  wordmarkClassName?: string
  showWordmark?: boolean
}) {
  return (
    <span className={`inline-flex items-center ${className}`.trim()}>
      {showWordmark ? <Wordmark className={wordmarkClassName} /> : <ProductMark className={markClassName} />}
    </span>
  )
}

/** Kept so existing imports keep working. */
export const ZyvorLockup = ZorviaLockup
