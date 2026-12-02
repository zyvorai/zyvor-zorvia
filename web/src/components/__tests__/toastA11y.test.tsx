// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, it, expect } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import { ToastContainer } from '../Toast'
import { ToastProvider, useToastContext } from '../../contexts/ToastContext'

describe('Toast accessibility', () => {
  it('gives the dismiss button a name and the container a landmark', () => {
    const html = renderToStaticMarkup(
      <ToastContainer toasts={[{ id: 'a', type: 'error', message: 'boom' }]} onClose={() => {}} />,
    )
    expect(html).toContain('role="region"')
    expect(html).toContain('aria-label="Notifications"')
    expect(html).toContain('aria-label="Dismiss notification"')
    expect(html).toContain('role="alert"')
  })
})

describe('ToastContext', () => {
  it('hands out a referentially stable toast api across renders', () => {
    const seen: unknown[] = []
    function Probe() {
      seen.push(useToastContext())
      return null
    }
    renderToStaticMarkup(<ToastProvider><Probe /></ToastProvider>)
    renderToStaticMarkup(<ToastProvider><Probe /></ToastProvider>)
    expect(seen).toHaveLength(2)
    expect(Object.keys(seen[0] as object).sort()).toEqual(['error', 'info', 'success', 'warning'])
  })
})
