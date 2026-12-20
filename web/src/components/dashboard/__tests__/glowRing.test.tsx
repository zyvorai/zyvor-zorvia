// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import { GlowRing, ringDash } from '../GlowRing'

describe('ringDash', () => {
  it('maps percent to arc length and clamps', () => {
    expect(ringDash(50, 200)).toBe(100)
    expect(ringDash(150, 200)).toBe(200)
    expect(ringDash(-5, 200)).toBe(0)
    expect(ringDash(Number.NaN, 200)).toBe(0)
  })
})

describe('GlowRing', () => {
  it('labels itself for screen readers with the rounded percentage', () => {
    const html = renderToStaticMarkup(<GlowRing percent={86.4} label="Running" value="86%" sub="6 of 7 VMs" />)
    expect(html).toContain('aria-label="Running: 86%"')
    expect(html).toContain('6 of 7 VMs')
    expect(html).toContain('linearGradient')
  })
})
