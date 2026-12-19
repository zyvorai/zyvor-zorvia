// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { VMMetrics } from '../api/vm'

/** CPU usage history as plain numbers for a sparkline; [] when the VM reports none. */
export function cpuSeries(m: Pick<VMMetrics, 'history'> | null | undefined): number[] {
  return (m?.history ?? []).map((p) => p.cpu_usage).filter((n) => Number.isFinite(n))
}

/** Only running VMs have a live trend; cap the fan-out so a large fleet does not flood the API. */
export function trendTargets(vms: { name: string; state: string }[], cap = 24): string[] {
  return vms.filter((v) => v.state === 'running').slice(0, cap).map((v) => v.name)
}
