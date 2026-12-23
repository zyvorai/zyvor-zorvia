// Ed25519 key pairs generated in the browser. The private key never leaves the page.

export interface SshKeyPair {
  /** `ssh-ed25519 AAAA… comment`, for authorized_keys. */
  publicKey: string
  /** OpenSSH private key file, unencrypted. */
  privateKey: string
}

const encoder = new TextEncoder()

function concat(...parts: Uint8Array[]): Uint8Array {
  const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0))
  let offset = 0
  for (const part of parts) {
    out.set(part, offset)
    offset += part.length
  }
  return out
}

function uint32(n: number): Uint8Array {
  const out = new Uint8Array(4)
  new DataView(out.buffer).setUint32(0, n)
  return out
}

/** SSH wire "string": length prefix, then the bytes. */
function sshString(value: string | Uint8Array): Uint8Array {
  const bytes = typeof value === 'string' ? encoder.encode(value) : value
  return concat(uint32(bytes.length), bytes)
}

function base64(bytes: Uint8Array): string {
  return btoa(String.fromCharCode(...bytes))
}

/** Encode a raw key pair in OpenSSH's own format (ssh cannot read PKCS#8 Ed25519). */
export function encodeOpenSshEd25519(seed: Uint8Array, pub: Uint8Array, comment: string): SshKeyPair {
  const publicBlob = concat(sshString('ssh-ed25519'), sshString(pub))
  const check = crypto.getRandomValues(new Uint8Array(4))
  let secret = concat(
    check,
    check,
    publicBlob,
    sshString(concat(seed, pub)),
    sshString(comment),
  )
  // Padding is 1, 2, 3… up to the cipher block size (8 for "none").
  const padding = (8 - (secret.length % 8)) % 8
  secret = concat(secret, Uint8Array.from({ length: padding }, (_, i) => i + 1))
  const file = concat(
    encoder.encode('openssh-key-v1\0'),
    sshString('none'), // cipher
    sshString('none'), // kdf
    sshString(''), // kdf options
    uint32(1), // number of keys
    sshString(publicBlob),
    sshString(secret),
  )
  const lines = base64(file).match(/.{1,70}/g) ?? []
  return {
    publicKey: `ssh-ed25519 ${base64(publicBlob)} ${comment}`,
    privateKey: `-----BEGIN OPENSSH PRIVATE KEY-----\n${lines.join('\n')}\n-----END OPENSSH PRIVATE KEY-----\n`,
  }
}

export async function generateSshKeyPair(comment: string): Promise<SshKeyPair> {
  let pair: CryptoKeyPair
  try {
    pair = (await crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify'])) as CryptoKeyPair
  } catch {
    throw new Error('This browser cannot generate Ed25519 keys (it needs HTTPS and a recent version). Paste a public key instead.')
  }
  const pkcs8 = new Uint8Array(await crypto.subtle.exportKey('pkcs8', pair.privateKey))
  const pub = new Uint8Array(await crypto.subtle.exportKey('raw', pair.publicKey))
  // The 32-byte seed is the tail of the PKCS#8 structure.
  return encodeOpenSshEd25519(pkcs8.slice(-32), pub, comment)
}
