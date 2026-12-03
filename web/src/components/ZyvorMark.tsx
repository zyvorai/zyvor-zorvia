// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

/** The Zorvia app icon, in its small-size drawing (the same file as the favicon). */
export default function ProductMark({
  className = 'w-6 h-6',
  title,
}: {
  className?: string
  title?: string
}) {
  return (
    <img
      src="/zyvor-favicon.svg"
      className={className}
      alt={title ?? ''}
      title={title}
    />
  )
}

/** Header and sign-in lockup: the Zorvia icon, optionally followed by the "zyvor" wordmark. */
export function ZyvorLockup({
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
    <span className={`inline-flex items-center gap-2 ${className}`.trim()}>
      <ProductMark className={markClassName} />
      {showWordmark ? (
        <span
          className={`font-semibold tracking-[-0.02em] text-[1.05em] leading-none text-[var(--zf-ink,#f5f5f7)] ${wordmarkClassName}`.trim()}
        >
          zyvor
        </span>
      ) : null}
    </span>
  )
}
