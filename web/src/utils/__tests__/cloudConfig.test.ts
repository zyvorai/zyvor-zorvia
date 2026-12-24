import { describe, expect, it } from 'vitest'
import { buildCloudConfig, cloudConfigHasNoLogin } from '../cloudConfig'

const base = { hostname: 'web', username: 'zorvia', password: '', sshKeys: [] as string[] }

describe('buildCloudConfig', () => {
  it('starts with the cloud-config header and names the user', () => {
    const out = buildCloudConfig(base)
    expect(out.startsWith('#cloud-config\nhostname: web\n')).toBe(true)
    expect(out).toContain('  - name: zorvia')
    expect(out).not.toContain('ssh_authorized_keys')
    expect(out).not.toContain('ssh_pwauth')
  })

  it('includes every key and enables password login only for a typed password', () => {
    const out = buildCloudConfig({ ...base, password: 'pw', sshKeys: ['ssh-ed25519 AAA a', 'ssh-ed25519 BBB b'] })
    expect(out).toContain('      - ssh-ed25519 AAA a\n      - ssh-ed25519 BBB b')
    expect(out).toContain('    zorvia:pw')
    expect(out).toContain('ssh_pwauth: true')
  })
})

describe('cloudConfigHasNoLogin', () => {
  it('flags a generated config with no key and no password', () => {
    expect(cloudConfigHasNoLogin(buildCloudConfig(base))).toBe(true)
  })
  it('accepts a generated config with either one', () => {
    expect(cloudConfigHasNoLogin(buildCloudConfig({ ...base, password: 'pw' }))).toBe(false)
    expect(cloudConfigHasNoLogin(buildCloudConfig({ ...base, sshKeys: ['ssh-ed25519 AAA a'] }))).toBe(false)
  })
})
