// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { Bar, BarChart, CartesianGrid, Legend, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts'
import { chartVar } from './chartTheme'
import type { NodeUsageRow } from '../../utils/nodeUsage'

/** CPU and memory used, as a percent of what each node can allocate. */
export default function NodeCapacityChart({ rows }: { rows: NodeUsageRow[] }) {
  const height = Math.max(160, rows.length * 56 + 56)
  return (
    <div role="img" aria-label={`CPU and memory use for ${rows.length} node${rows.length === 1 ? '' : 's'}`} style={{ height }}>
      <ResponsiveContainer width="100%" height="100%">
        <BarChart data={rows} layout="vertical" margin={{ top: 4, right: 16, bottom: 4, left: 8 }} barCategoryGap={14}>
          <CartesianGrid horizontal={false} stroke={chartVar('grid')} />
          <XAxis type="number" domain={[0, 100]} unit="%" stroke={chartVar('muted')} tick={{ fontSize: 12 }} />
          <YAxis type="category" dataKey="name" width={96} stroke={chartVar('muted')} tick={{ fontSize: 12 }} />
          <Tooltip
            cursor={{ fill: chartVar('grid'), opacity: 0.4 }}
            contentStyle={{ background: chartVar('surface'), border: `1px solid ${chartVar('grid')}`, borderRadius: 8, color: chartVar('ink') }}
            formatter={(value, name, item) => {
              const r = item.payload as NodeUsageRow
              return name === 'CPU'
                ? [`${value}% (${r.cpuUsed} of ${r.cpuTotal} cores)`, name]
                : [`${value}% (${r.memUsedGib.toFixed(1)} of ${r.memTotalGib.toFixed(1)} GiB)`, name]
            }}
          />
          <Legend wrapperStyle={{ fontSize: 12 }} />
          <Bar dataKey="cpuPct" name="CPU" fill={chartVar('info')} radius={[0, 4, 4, 0]} maxBarSize={16} />
          <Bar dataKey="memPct" name="Memory" fill="#8e8e93" radius={[0, 4, 4, 0]} maxBarSize={16} />
        </BarChart>
      </ResponsiveContainer>
    </div>
  )
}
