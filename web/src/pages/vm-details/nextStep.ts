// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { VM } from '../../api/vm'

export interface NextStep {
  kind: 'retry' | 'start' | 'resume' | 'snapshot'
  title: string
  body: string
  button: string
}

/** The single most useful thing to do with this VM, or null when nothing needs doing.
 * `snapshots` is null while the list is unknown, so it is never reported as empty. */
export function nextStep(vm: VM, snapshots: number | null, canWrite: boolean): NextStep | null {
  if (vm.state === 'failed') {
    return {
      kind: 'retry',
      title: 'This VM failed to start.',
      body: vm.last_error || 'No reason was reported.',
      button: 'Try starting again',
    }
  }
  if (!canWrite) return null
  if (vm.state === 'stopped') {
    return { kind: 'start', title: 'Start this machine.', body: 'It is stopped.', button: 'Start now' }
  }
  if (vm.state === 'paused') {
    return { kind: 'resume', title: 'Resume this machine.', body: 'It is paused.', button: 'Resume now' }
  }
  if (vm.state === 'running' && snapshots === 0) {
    return {
      kind: 'snapshot',
      title: 'Take a first snapshot.',
      body: 'This VM has none, so there is no point to revert to.',
      button: 'Open snapshots',
    }
  }
  return null
}
