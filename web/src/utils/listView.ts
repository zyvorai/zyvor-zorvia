// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

/** Case-insensitive substring filter across the fields `toSearchable` extracts. */
export function filterRows<T>(
  rows: T[],
  query: string,
  toSearchable?: (row: T) => Array<string | undefined | null>,
): T[] {
  const q = query.trim().toLowerCase()
  if (!q || !toSearchable) return rows
  return rows.filter((row) => toSearchable(row).some((f) => (f ?? '').toLowerCase().includes(q)))
}

export interface PageSlice<T> {
  items: T[]
  /** Zero-based page actually shown (clamped into range). */
  page: number
  pageCount: number
  /** 1-based inclusive range for "Showing 26-50 of 61"; 0/0 when empty. */
  from: number
  to: number
  total: number
}

/** Slice `rows` for `page`, clamping a stale page index (e.g. after a filter shrank the list). */
export function pageSlice<T>(rows: T[], page: number, pageSize: number): PageSlice<T> {
  const total = rows.length
  const size = Math.max(1, pageSize)
  const pageCount = Math.max(1, Math.ceil(total / size))
  const p = Math.min(Math.max(0, page), pageCount - 1)
  const start = p * size
  const items = rows.slice(start, start + size)
  return { items, page: p, pageCount, from: total === 0 ? 0 : start + 1, to: start + items.length, total }
}
