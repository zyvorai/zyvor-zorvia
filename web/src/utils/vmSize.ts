// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { VM } from '../api/vm'

type Sized = Pick<VM, 'cpus' | 'memory' | 'cpus_target' | 'memory_target'>

export function formatMemory(mb: number): string {
  return mb >= 1024 ? `${+(mb / 1024).toFixed(1)} GB` : `${mb} MB`
}

/** `cpus` and `memory` are what the running guest has; while a hotplug has not converged the
 *  API also sends the target, which is shown as "(N pending)" instead of passing it off as live. */
export function cpuCount(vm: Sized): string {
  return vm.cpus_target !== undefined && vm.cpus_target !== vm.cpus
    ? `${vm.cpus} (${vm.cpus_target} pending)`
    : `${vm.cpus}`
}

export function vcpuLabel(vm: Sized): string {
  const pending = vm.cpus_target !== undefined && vm.cpus_target !== vm.cpus ? ` (${vm.cpus_target} pending)` : ''
  return `${vm.cpus} vCPU${vm.cpus !== 1 ? 's' : ''}${pending}`
}

export function memoryLabel(vm: Sized): string {
  return vm.memory_target !== undefined && vm.memory_target !== vm.memory
    ? `${formatMemory(vm.memory)} (${formatMemory(vm.memory_target)} pending)`
    : formatMemory(vm.memory)
}
