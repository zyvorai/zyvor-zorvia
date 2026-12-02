// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, it, expect } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import { DataTable } from '../ui/DataTable'
import { formatUserError } from '../../utils/apiError'

type Row = { id: string; name: string }
const rows: Row[] = [{ id: 'a', name: 'alpha' }]
const columns = [{ key: 'name', header: 'Name', sortable: true, render: (r: Row) => r.name }]

describe('DataTable accessibility', () => {
  it('labels row checkboxes and exposes sort state', () => {
    const html = renderToStaticMarkup(
      <DataTable
        columns={columns}
        rows={rows}
        getRowKey={(r) => r.id}
        selectable
        selectedKeys={new Set()}
        onToggleRow={() => {}}
        onToggleAll={() => {}}
      />,
    )
    expect(html).toContain('aria-label="Select row"')
    expect(html).toContain('aria-sort="none"')
  })

  it('makes clickable rows keyboard reachable', () => {
    const html = renderToStaticMarkup(
      <DataTable columns={columns} rows={rows} getRowKey={(r) => r.id} onRowClick={() => {}} />,
    )
    expect(html).toContain('tabindex="0"')
  })
})

describe('formatUserError', () => {
  it('gives a next step when there is no message', () => {
    expect(formatUserError(new Error(''))).toMatch(/Try again/)
  })
})
