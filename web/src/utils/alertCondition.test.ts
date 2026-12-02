// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { describeCondition } from './alertCondition'

describe('describeCondition', () => {
  it('reads threshold, usage and state rules as a sentence', () => {
    expect(describeCondition({ MetricThreshold: { metric_name: 'cpu', operator: 'GreaterThan', threshold: 80 } })).toBe('cpu > 80')
    expect(describeCondition({ ResourceUsage: { resource: 'memory', percentage: 90 } })).toBe('memory usage ≥ 90%')
    expect(describeCondition({ VMState: { vm_name: 'web-01', state: 'stopped' } })).toBe('VM web-01 is stopped')
  })
  it('never shows raw JSON for unknown or empty input', () => {
    expect(describeCondition({ Weird: { a: 1 } })).toBe('Weird')
    expect(describeCondition({})).toBe('—')
    expect(describeCondition(null)).toBe('—')
    expect(describeCondition({ MetricThreshold: {} })).toBe('? ? ?')
  })
})
