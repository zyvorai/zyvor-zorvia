// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { backupBadge, isEmptyBackup } from '../backupState'

describe('empty backups', () => {
  it('flags a completed backup that carries the no-disks warning', () => {
    const b = { status: 'completed', warning: "VM 'x' has no PVC/DataVolume-backed disks" }
    expect(isEmptyBackup(b)).toBe(true)
    expect(backupBadge(b)).toEqual({ status: 'warning', label: 'No disk data' })
  })

  it('leaves a normal completed backup alone', () => {
    expect(isEmptyBackup({ status: 'completed', warning: null })).toBe(false)
    expect(isEmptyBackup({ status: 'completed' })).toBe(false)
    expect(backupBadge({ status: 'completed' })).toEqual({ status: 'completed' })
  })

  it('does not relabel a failed or running backup', () => {
    expect(backupBadge({ status: 'failed', warning: 'w' })).toEqual({ status: 'failed' })
    expect(backupBadge({ status: 'in_progress', warning: 'w' })).toEqual({ status: 'in_progress' })
  })
})
