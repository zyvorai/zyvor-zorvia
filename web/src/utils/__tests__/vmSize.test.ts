// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { cpuCount, memoryLabel, vcpuLabel } from '../vmSize'

describe('vm size labels', () => {
  it('shows plain numbers when nothing is pending', () => {
    const vm = { cpus: 2, memory: 1536 }
    expect(cpuCount(vm)).toBe('2')
    expect(vcpuLabel(vm)).toBe('2 vCPUs')
    expect(vcpuLabel({ cpus: 1, memory: 1024 })).toBe('1 vCPU')
    expect(memoryLabel(vm)).toBe('1.5 GB')
    expect(memoryLabel({ cpus: 1, memory: 512 })).toBe('512 MB')
  })

  it('shows the running number first and the target as pending', () => {
    const vm = { cpus: 1, memory: 1024, cpus_target: 2, memory_target: 1536 }
    expect(cpuCount(vm)).toBe('1 (2 pending)')
    expect(vcpuLabel(vm)).toBe('1 vCPU (2 pending)')
    expect(memoryLabel(vm)).toBe('1 GB (1.5 GB pending)')
  })

  it('ignores a target equal to the live value', () => {
    expect(cpuCount({ cpus: 2, memory: 1024, cpus_target: 2 })).toBe('2')
    expect(memoryLabel({ cpus: 2, memory: 1024, memory_target: 1024 })).toBe('1 GB')
  })
})
