// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { VMMetrics } from '../api/vm'

/** False when the server has no usage numbers for the VM: it reports the source
 * "kubevirt-status" (VM status only) and fills CPU, memory and network with zeros. Those zeros
 * are not measurements, so the console explains instead of drawing them. An unknown or missing
 * source is treated as real data. */
export function hasUsageData(m: Pick<VMMetrics, 'source' | 'agent'>): boolean {
  if (m.agent) return true
  return m.source !== 'kubevirt-status'
}
