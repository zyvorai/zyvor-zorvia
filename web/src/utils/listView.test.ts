// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { filterRows, pageSlice } from './listView'

const rows = Array.from({ length: 61 }, (_, i) => ({ id: `bk-${i}`, vm: i % 2 ? 'web' : 'db' }))

describe('filterRows', () => {
  it('returns everything for an empty query or no searchable fields', () => {
    expect(filterRows(rows, '  ', (r) => [r.id])).toBe(rows)
    expect(filterRows(rows, 'web')).toBe(rows)
  })
  it('matches case-insensitively across fields and tolerates null', () => {
    expect(filterRows(rows, 'WEB', (r) => [r.vm, null])).toHaveLength(30)
    expect(filterRows(rows, 'bk-60', (r) => [r.id, undefined])).toHaveLength(1)
  })
})

describe('pageSlice', () => {
  it('slices and reports the human range', () => {
    const s = pageSlice(rows, 1, 25)
    expect(s.items[0].id).toBe('bk-25')
    expect([s.from, s.to, s.total, s.pageCount]).toEqual([26, 50, 61, 3])
  })
  it('clamps a stale page after the list shrank', () => {
    const s = pageSlice(rows.slice(0, 10), 7, 25)
    expect([s.page, s.from, s.to, s.pageCount]).toEqual([0, 1, 10, 1])
  })
  it('handles empty input', () => {
    const s = pageSlice([], 3, 25)
    expect([s.items.length, s.from, s.to, s.pageCount]).toEqual([0, 0, 0, 1])
  })
})
