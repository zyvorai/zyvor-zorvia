// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useEffect, useMemo, useState } from 'react'
import { getMetrics } from '../api/vm'
import { cpuSeries, trendTargets } from '../utils/vmTrend'
import { type VMKey, type VMRef } from '../utils/vmRef'

/** CPU history per running VM, fetched once per set of running VMs. Failures leave that VM without a sparkline. */
export function useCpuTrends(vms: (VMRef & { state: string })[]): Record<string, number[]> {
  const key = useMemo(() => trendTargets(vms).join(','), [vms])
  const [trends, setTrends] = useState<Record<string, number[]>>({})
  useEffect(() => {
    if (!key) return
    let live = true
    Promise.all(
      (key.split(',') as VMKey[]).map((n) =>
        getMetrics(n)
          .then((m) => [n, cpuSeries(m)] as const)
          .catch(() => [n, [] as number[]] as const),
      ),
    ).then((rows) => {
      if (live) setTrends(Object.fromEntries(rows))
    })
    return () => {
      live = false
    }
  }, [key])
  return trends
}
