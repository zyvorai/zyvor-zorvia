// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import type { HotplugReadiness } from '../../api/nicSetup'
import { outstandingSteps, stepHint } from '../nicReadiness'

const missing: HotplugReadiness = {
  ready: false,
  kubevirt: { found: true, gate_enabled: false },
  multus: { installed: false },
  steps: [
    { id: 'feature-gate', title: 'gate', done: false, action: 'enable-gate' },
    { id: 'multus', title: 'multus', done: false, command: 'kubectl apply -f x' },
  ],
}

describe('NIC readiness', () => {
  it('lists only the steps that are not done', () => {
    expect(outstandingSteps(missing).map((s) => s.id)).toEqual(['feature-gate', 'multus'])
    const ready = { ...missing, ready: true, steps: missing.steps.map((s) => ({ ...s, done: true })) }
    expect(outstandingSteps(ready)).toEqual([])
  })

  it('offers the one-click step only to admins', () => {
    expect(stepHint(missing.steps[0], true)).toBe('enable')
    expect(stepHint(missing.steps[0], false)).toBe('run-command')
  })

  it('shows the command for what an administrator must run, and says when Zorvia cannot tell', () => {
    expect(stepHint(missing.steps[1], true)).toBe('run-command')
    expect(stepHint({ id: 'multus', title: 'm', done: false, unknown: true }, true)).toBe('unknown')
    expect(stepHint({ id: 'x', title: 'x', done: true }, true)).toBe('none')
  })
})
