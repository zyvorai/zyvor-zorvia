// Random values for form fields, from the browser's cryptographic generator.

const ADJECTIVES = ['amber', 'brisk', 'calm', 'clever', 'coral', 'crisp', 'deep', 'eager', 'fleet', 'gentle', 'keen', 'lucid', 'mellow', 'nimble', 'quiet', 'rapid', 'solar', 'steady', 'tidal', 'vivid']
const NOUNS = ['badger', 'cedar', 'comet', 'condor', 'delta', 'ember', 'falcon', 'harbor', 'heron', 'juniper', 'lynx', 'maple', 'meadow', 'otter', 'quartz', 'raven', 'river', 'summit', 'tern', 'willow']

/** Uniform integer in [0, max), rejecting the biased tail. */
function below(max: number): number {
  const limit = Math.floor(0x100000000 / max) * max
  const buf = new Uint32Array(1)
  do crypto.getRandomValues(buf)
  while (buf[0] >= limit)
  return buf[0] % max
}

const pick = <T>(list: ArrayLike<T>): T => list[below(list.length)]

export function randomName(): string {
  return `${pick(ADJECTIVES)}-${pick(NOUNS)}-${10 + below(90)}`
}

/** 20 characters with every class present; look-alikes (0/O, 1/l/I) are left out. */
export function randomPassword(length = 20): string {
  const classes = ['abcdefghijkmnpqrstuvwxyz', 'ABCDEFGHJKLMNPQRSTUVWXYZ', '23456789', '-_.+=']
  const all = classes.join('')
  const chars: string[] = classes.map((c) => pick(c))
  while (chars.length < length) chars.push(pick(all))
  for (let i = chars.length - 1; i > 0; i--) {
    const j = below(i + 1)
    ;[chars[i], chars[j]] = [chars[j], chars[i]]
  }
  return chars.join('')
}

/** 32 random bytes as hex. */
export function randomSecret(): string {
  return Array.from(crypto.getRandomValues(new Uint8Array(32)), (b) => b.toString(16).padStart(2, '0')).join('')
}

export function snapshotName(vm: string, now = new Date()): string {
  const stamp = now.toISOString().slice(0, 19).replace(/[-:]/g, '').replace('T', '-')
  return `${vm}-${stamp}`
}
