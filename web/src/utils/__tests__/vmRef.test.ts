// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
import { describe, expect, it } from 'vitest'
import { isLocalVM, parseVmKey, vmApi, vmKey, vmLabel, vmPath, vmSocketPath } from '../vmRef'

const here = { name: 'web', namespace: 'default', local: true }
const there = { name: 'web', namespace: 'team-b', local: false }

describe('vmRef', () => {
  it('keeps same-named VMs in different namespaces apart', () => {
    expect(vmKey(here)).not.toBe(vmKey(there))
    expect(vmApi('/api', vmKey(there))).toBe('/api/vms/web?namespace=team-b')
    expect(vmApi('/api', vmKey(there), '/stop')).toBe('/api/vms/web/stop?namespace=team-b')
    expect(vmApi('/api', vmKey(there), '', { delete_disks: 'true' })).toBe('/api/vms/web?delete_disks=true&namespace=team-b')
    expect(vmPath(there, '/console')).toBe('/app/vms/web/console?namespace=team-b')
    expect(vmSocketPath('vnc', vmKey(there), { token: 't' })).toBe('/ws/vnc/web?token=t&namespace=team-b')
  })
  it('leaves the namespace out when there is none, as old links do', () => {
    expect(vmApi('/api', vmKey({ name: 'web' }), '/start')).toBe('/api/vms/web/start')
    expect(vmPath({ name: 'web' })).toBe('/app/vms/web')
  })
  it('does not let a typed name choose a namespace', () => {
    expect(parseVmKey(vmKey({ name: 'team-b/web' })).namespace).toBeUndefined()
  })
  it('labels and classifies VMs outside the server namespace', () => {
    expect(vmLabel(here)).toBe('web')
    expect(vmLabel(there)).toBe('web (team-b)')
    expect(isLocalVM({})).toBe(true)
    expect(isLocalVM(there)).toBe(false)
  })
})
