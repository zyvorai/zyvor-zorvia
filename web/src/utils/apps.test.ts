// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { formatEnv, hasMultilineEnv, isVmLauncherPod, parseEnv, timeLeft } from './apps'

describe('parseEnv', () => {
  it('reads KEY=value lines, keeping "=" in values and skipping comments', () => {
    expect(parseEnv('# c\nA=1\n\nURL=http://x?a=b\r\nEMPTY=').env).toEqual([
      { name: 'A', value: '1' },
      { name: 'URL', value: 'http://x?a=b' },
      { name: 'EMPTY', value: '' },
    ])
  })
  it('rejects malformed and duplicate names', () => {
    expect(parseEnv('nonsense').error).toContain('Line 1')
    expect(parseEnv('1A=2').error).toContain('Line 1')
    expect(parseEnv('A=1\nA=2').error).toContain('twice')
  })
  it('round-trips and flags multi-line values', () => {
    const env = [{ name: 'A', value: 'b c' }]
    expect(parseEnv(formatEnv(env)).env).toEqual(env)
    expect(hasMultilineEnv([{ name: 'K', value: 'a\nb' }])).toBe(true)
  })
})

describe('isVmLauncherPod', () => {
  it('recognises launcher pods by owner or name', () => {
    expect(isVmLauncherPod({ name: 'x', owner_kind: 'VirtualMachineInstance' })).toBe(true)
    expect(isVmLauncherPod({ name: 'virt-launcher-web-abc', owner_kind: null })).toBe(true)
    expect(isVmLauncherPod({ name: 'web-1', owner_kind: 'ReplicaSet' })).toBe(false)
  })
})

describe('timeLeft', () => {
  const now = Date.parse('2026-12-25T10:00:00Z')
  it('shows the largest two units and never goes negative', () => {
    expect(timeLeft('2026-12-25T10:12:30Z', now)).toBe('12m')
    expect(timeLeft('2026-12-25T11:05:00Z', now)).toBe('1h 05m')
    expect(timeLeft('2026-12-26T12:00:00Z', now)).toBe('1d 2h')
    expect(timeLeft('2026-12-25T10:00:30Z', now)).toBe('under 1m')
    expect(timeLeft('2026-12-25T09:00:00Z', now)).toBe('under 1m')
  })
})
