import { describe, expect, it } from 'vitest'
import { encodeOpenSshEd25519 } from '../sshKeygen'

const seed = new Uint8Array(32).fill(7)
const pub = new Uint8Array(32).fill(9)

const body = (pem: string) =>
  Uint8Array.from(atob(pem.split('\n').slice(1, -2).join('')), (c) => c.charCodeAt(0))

describe('encodeOpenSshEd25519', () => {
  it('writes an authorized_keys line and an OpenSSH private key file', () => {
    const { publicKey, privateKey } = encodeOpenSshEd25519(seed, pub, 'my-vm')
    expect(publicKey).toMatch(/^ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA\S+ my-vm$/)
    expect(privateKey.startsWith('-----BEGIN OPENSSH PRIVATE KEY-----\n')).toBe(true)
    expect(privateKey.endsWith('\n-----END OPENSSH PRIVATE KEY-----\n')).toBe(true)
    expect(String.fromCharCode(...body(privateKey).slice(0, 15))).toBe('openssh-key-v1\0')
  })

  it('pads the private section to the block size for any comment length', () => {
    for (let length = 0; length < 9; length++) {
      const bytes = body(encodeOpenSshEd25519(seed, pub, 'c'.repeat(length)).privateKey)
      const view = new DataView(bytes.buffer)
      // Walk the header strings: cipher, kdf, kdf options, key count, public key.
      let at = 15
      const skip = () => { at += 4 + view.getUint32(at) }
      skip(); skip(); skip()
      at += 4
      skip()
      const secretLength = view.getUint32(at)
      expect(secretLength % 8).toBe(0)
      expect(at + 4 + secretLength).toBe(bytes.length)
    }
  })
})
