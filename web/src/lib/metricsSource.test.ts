// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { hasUsageData } from './metricsSource'

describe('hasUsageData', () => {
  it('is false for the status-only source without a guest agent', () => {
    expect(hasUsageData({ source: 'kubevirt-status', agent: false })).toBe(false)
    expect(hasUsageData({ source: 'kubevirt-status' })).toBe(false)
  })
  it('is true when a guest agent or Prometheus supplies numbers', () => {
    expect(hasUsageData({ source: 'guest-agent', agent: true })).toBe(true)
    expect(hasUsageData({ source: 'prometheus', agent: false })).toBe(true)
    expect(hasUsageData({ source: 'kubevirt-status', agent: true })).toBe(true)
  })
  it('does not hide charts when the source is unknown', () => {
    expect(hasUsageData({})).toBe(true)
  })
})
