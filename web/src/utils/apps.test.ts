// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { formatEnv, hasMultilineEnv, isVmLauncherPod, parseEnv } from './apps'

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
