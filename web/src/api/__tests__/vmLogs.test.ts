// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
import { describe, expect, it } from 'vitest'
import { normaliseLogEntry } from '../vm'

describe('normaliseLogEntry', () => {
  it('maps the KubeVirt {pod, line} shape and never leaves message undefined', () => {
    const e = normaliseLogEntry({ pod: 'virt-launcher-x', line: 'plain text line' })
    expect(e.message).toBe('plain text line')
    expect(e.unit).toBe('virt-launcher-x')
    expect(e.timestamp).toBe('')
  })
  it('unwraps a JSON log line into message, level and time', () => {
    const e = normaliseLogEntry({ pod: 'p', line: '{"component":"c","level":"warning","msg":"disk slow","timestamp":"2026-12-11T10:00:00Z"}' })
    expect(e).toMatchObject({ message: 'disk slow', priority: 'warning', timestamp: '2026-12-11T10:00:00Z' })
  })
  it('keeps a broken JSON line as is', () => {
    expect(normaliseLogEntry({ line: '{not json' }).message).toBe('{not json')
  })
  it('passes the journal shape through', () => {
    const e = normaliseLogEntry({ timestamp: 't', hostname: 'h', unit: 'u', message: 'm', priority: 'err' })
    expect(e).toEqual({ timestamp: 't', hostname: 'h', unit: 'u', message: 'm', priority: 'err' })
  })
  it('tolerates junk', () => {
    expect(normaliseLogEntry(null).message).toBe('')
    expect(normaliseLogEntry(42).message).toBe('')
  })
})
