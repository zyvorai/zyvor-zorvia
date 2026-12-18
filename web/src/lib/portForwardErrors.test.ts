// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { portForwardWarning } from './portForwardErrors'

describe('portForwardWarning', () => {
  it('is null when nothing failed', () => {
    expect(portForwardWarning('vm', undefined)).toBeNull()
    expect(portForwardWarning('vm', [])).toBeNull()
  })

  it('names well-known ports and keeps the server reason', () => {
    const msg = portForwardWarning('web', [
      { guest_port: 22, protocol: 'tcp', code: 'RBAC_FORBIDDEN', message: 'Zorvia is not allowed to create Services.' },
    ])
    expect(msg).toContain("VM 'web' was created")
    expect(msg).toContain('a port could not be exposed')
    expect(msg).toContain('SSH (22): Zorvia is not allowed to create Services.')
  })

  it('counts several failures and falls back to port/protocol for custom ports', () => {
    const msg = portForwardWarning('web', [
      { guest_port: 22, protocol: 'tcp', code: 'X', message: 'a' },
      { guest_port: 8080, protocol: 'udp', code: 'X', message: 'b' },
    ])
    expect(msg).toContain('2 ports could not be exposed')
    expect(msg).toContain('port 8080/udp: b')
  })
})
