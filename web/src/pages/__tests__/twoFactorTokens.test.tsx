// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { afterEach, describe, expect, it, vi } from 'vitest'
import { verifyTotp } from '../../api/twoFactor'
import { cpuSeries } from '../../utils/vmTrend'

afterEach(() => vi.unstubAllGlobals())

describe('two-factor requests', () => {
  it('reports a wrong code as an error and keeps the session', async () => {
    const removeItem = vi.fn()
    vi.stubGlobal('localStorage', { getItem: () => 't', setItem: vi.fn(), removeItem })
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(
      new Response(JSON.stringify({ error: { message: 'Invalid 2FA code' } }), { status: 401 }),
    ))
    await expect(verifyTotp('000000')).rejects.toThrow('Invalid 2FA code')
    expect(removeItem).not.toHaveBeenCalled()
  })
})

describe('unmeasured usage', () => {
  it('is left out of a trend instead of drawn as zero', () => {
    const point = (cpu: number | null) => ({ ts: 't', cpu_usage: cpu, memory_usage: null, disk_usage: null })
    expect(cpuSeries({ history: [point(null), point(3)] })).toEqual([3])
  })
})
