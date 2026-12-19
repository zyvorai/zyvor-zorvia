// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { HotplugReadiness, ReadinessStep } from '../api/nicSetup'

/** Steps still to do; none means NIC hotplug can be tried. */
export function outstandingSteps(r: HotplugReadiness): ReadinessStep[] {
  return r.steps.filter((s) => !s.done)
}

export type StepHint = 'enable' | 'run-command' | 'unknown' | 'none'

/** What the console offers for one outstanding step, given whether the user may change the cluster. */
export function stepHint(step: ReadinessStep, isAdmin: boolean): StepHint {
  if (step.done) return 'none'
  if (step.unknown) return 'unknown'
  if (step.action === 'enable-gate') return isAdmin ? 'enable' : 'run-command'
  return step.command ? 'run-command' : 'none'
}
