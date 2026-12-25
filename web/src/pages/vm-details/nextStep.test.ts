// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, it, expect } from 'vitest'
import { nextStep } from './nextStep'
import type { VM } from '../../api/vm'

const vm = (state: VM['state'], last_error?: string): VM => ({ name: 'a', state, cpus: 1, memory: 512, image: 'x', last_error })

describe('nextStep', () => {
  it('reports the failure reason, even to read-only users', () => {
    expect(nextStep(vm('failed', 'no disk'), 0, false)).toMatchObject({ kind: 'retry', body: 'no disk' })
  })
  it('offers to start or resume only with write access', () => {
    expect(nextStep(vm('stopped'), 1, true)?.kind).toBe('start')
    expect(nextStep(vm('paused'), 1, true)?.kind).toBe('resume')
    expect(nextStep(vm('stopped'), 1, false)).toBeNull()
  })
  it('suggests a snapshot only when the list is known to be empty', () => {
    expect(nextStep(vm('running'), 0, true)?.kind).toBe('snapshot')
    expect(nextStep(vm('running'), null, true)).toBeNull()
    expect(nextStep(vm('running'), 2, true)).toBeNull()
  })
})
