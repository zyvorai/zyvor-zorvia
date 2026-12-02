// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import ConfirmDialog, { confirmTextMatches } from '../ConfirmDialog'

const noop = () => {}

describe('confirmTextMatches', () => {
  it('requires the exact text, ignoring surrounding whitespace', () => {
    expect(confirmTextMatches('web-01', 'web-01')).toBe(true)
    expect(confirmTextMatches('web-01', '  web-01 ')).toBe(true)
    expect(confirmTextMatches('web-01', 'web-0')).toBe(false)
    expect(confirmTextMatches('web-01', 'WEB-01')).toBe(false)
  })
  it('never blocks when no text is required', () => {
    expect(confirmTextMatches(undefined, '')).toBe(true)
  })
})

describe('ConfirmDialog', () => {
  it('keeps the confirm button disabled until the name is typed', () => {
    const html = renderToStaticMarkup(
      <ConfirmDialog title="Delete" message="gone" confirmLabel="Delete" requireText="web-01" onConfirm={noop} onCancel={noop} />,
    )
    expect(html).toContain('web-01')
    expect(html).toContain('id="confirm-typed"')
    expect(html).toMatch(/<button[^>]*disabled=""[^>]*>Delete<\/button>/)
  })
  it('shows no input for ordinary confirmations', () => {
    const html = renderToStaticMarkup(
      <ConfirmDialog title="Revert" message="ok" variant="warning" onConfirm={noop} onCancel={noop} />,
    )
    expect(html).not.toContain('confirm-typed')
    expect(html).not.toContain('disabled=""')
  })
})
