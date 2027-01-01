// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it } from 'vitest'
import GuestInventoryView from './GuestInventoryView'

const users = {
  vm_name: 'v',
  kind: 'users' as const,
  inventory: {
    users: [
      { name: 'dev', uid: 1000, shell: '/bin/bash', is_system: false, can_login: true },
      { name: 'daemon', uid: 1, shell: '/usr/sbin/nologin', is_system: true, can_login: false },
    ],
    sudoers: ['dev'],
    empty_password_accounts: [],
  },
}

describe('GuestInventoryView', () => {
  it('lists people and hides system accounts', () => {
    const html = renderToStaticMarkup(<GuestInventoryView inv={users} />)
    expect(html).toContain('>dev</td>')
    expect(html).not.toContain('>daemon</td>')
    expect(html).toContain('Show system accounts')
  })

  it('summarises packages', () => {
    const inv = { vm_name: 'v', kind: 'packages' as const, inventory: { manager: 'apt', installed_count: 324 } }
    const html = renderToStaticMarkup(<GuestInventoryView inv={inv} />)
    expect(html).toContain('>324</dd>')
    expect(html).toContain('none reported')
  })
})
