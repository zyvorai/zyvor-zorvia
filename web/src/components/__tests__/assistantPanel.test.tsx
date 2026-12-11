// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import { ConfirmCard } from '../AssistantPanel'
import type { PendingApproval } from '../../api/assistant'

const noop = () => {}
const pending: PendingApproval = {
  tool: 'delete_vm',
  arguments: { name: 'web-1' },
  approval_token: 'zat1.secret-token.sig',
  expires_at_unix: Math.floor(Date.now() / 1000) + 300,
  plan: {
    impact: 'Permanently deletes the virtual machine.',
    would_call: { method: 'DELETE', path: '/api/vms/web-1' },
  },
}

describe('ConfirmCard', () => {
  it('shows the exact tool, arguments, plan and both choices', () => {
    const html = renderToStaticMarkup(<ConfirmCard pending={pending} state="open" onConfirm={noop} onCancel={noop} />)
    expect(html).toContain('delete_vm')
    expect(html).toContain('{&quot;name&quot;:&quot;web-1&quot;}')
    expect(html).toContain('DELETE /api/vms/web-1')
    expect(html).toContain('Permanently deletes')
    expect(html).toMatch(/>Confirm<\/button>/)
    expect(html).toMatch(/>Cancel<\/button>/)
    expect(html).toContain('zf-btn-danger')
  })

  it('never renders the approval token', () => {
    const html = renderToStaticMarkup(<ConfirmCard pending={pending} state="open" onConfirm={noop} onCancel={noop} />)
    expect(html).not.toContain('secret-token')
  })

  it('disables Confirm once the token has expired', () => {
    const html = renderToStaticMarkup(
      <ConfirmCard pending={{ ...pending, expires_at_unix: 1 }} state="open" onConfirm={noop} onCancel={noop} />,
    )
    expect(html).toMatch(/<button[^>]*disabled=""[^>]*>Confirm<\/button>/)
    expect(html).toContain('Expired')
  })

  it('drops the buttons after a decision', () => {
    for (const state of ['cancelled', 'confirmed', 'failed', 'confirming'] as const) {
      const html = renderToStaticMarkup(<ConfirmCard pending={pending} state={state} onConfirm={noop} onCancel={noop} />)
      expect(html).not.toMatch(/>Confirm<\/button>/)
    }
  })
})
