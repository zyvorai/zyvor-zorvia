// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useId } from 'react'

const Z_PATH = 'M150 168H340L172 344H362'

/** The Zorvia mark: a Z drawn as one stroke with a translucent copy behind it (brand/README.md). */
export default function ProductMark({
  className = 'w-6 h-6',
  title,
}: {
  className?: string
  title?: string
}) {
  const id = useId().replace(/:/g, '')
  return (
    <svg
      viewBox="0 0 512 512"
      className={className}
      role={title ? 'img' : undefined}
      aria-label={title}
      aria-hidden={title ? undefined : true}
      focusable="false"
    >
      {title ? <title>{title}</title> : null}
      <defs>
        <linearGradient id={`${id}g`} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#6a5cff" />
          <stop offset="0.55" stopColor="#2f7bff" />
          <stop offset="1" stopColor="#00c2ff" />
        </linearGradient>
        <linearGradient id={`${id}h`} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#fff" stopOpacity="0.28" />
          <stop offset="0.5" stopColor="#fff" stopOpacity="0" />
        </linearGradient>
      </defs>
      <rect width="512" height="512" rx="116" fill={`url(#${id}g)`} />
      <rect width="512" height="512" rx="116" fill={`url(#${id}h)`} />
      <path
        d={Z_PATH}
        transform="translate(22 22)"
        fill="none"
        stroke="#fff"
        strokeOpacity="0.38"
        strokeWidth="44"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path d={Z_PATH} fill="none" stroke="#fff" strokeWidth="44" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  )
}

/** Mark followed by the "Zorvia" wordmark. */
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
    <span className={`inline-flex items-center gap-2.5 ${className}`.trim()}>
      <ProductMark className={markClassName} />
      {showWordmark ? (
        <span
          className={`font-semibold tracking-[-0.03em] text-[1.1em] leading-none text-[var(--zf-ink,#1d1d1f)] ${wordmarkClassName}`.trim()}
        >
          Zorvia
        </span>
      ) : null}
    </span>
  )
}

/** Kept so existing imports keep working. */
export const ZyvorLockup = ZorviaLockup
