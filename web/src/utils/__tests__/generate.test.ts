import { describe, expect, it } from 'vitest'
import { randomName, randomPassword, randomSecret, snapshotName } from '../generate'

describe('generators', () => {
  it('makes names that are valid VM names', () => {
    for (let i = 0; i < 50; i++) expect(randomName()).toMatch(/^[a-z]+-[a-z]+-[1-9][0-9]$/)
  })

  it('makes passwords with every character class', () => {
    for (let i = 0; i < 50; i++) {
      const pw = randomPassword()
      expect(pw).toHaveLength(20)
      expect(pw).toMatch(/[a-z]/)
      expect(pw).toMatch(/[A-Z]/)
      expect(pw).toMatch(/[0-9]/)
      expect(pw).toMatch(/[-_.+=]/)
    }
  })

  it('makes 64-hex-digit secrets and dated snapshot names', () => {
    expect(randomSecret()).toMatch(/^[0-9a-f]{64}$/)
    expect(snapshotName('web', new Date('2026-01-02T03:04:05Z'))).toBe('web-20260102-030405')
  })
})
