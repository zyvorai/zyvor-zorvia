import { describe, expect, it } from 'vitest'
import { summarizeAtlasError, ATLAS_ERROR_SUMMARY_MAX } from '../atlasError'

describe('summarizeAtlasError', () => {
  it('leaves a short one-line error alone', () => {
    expect(summarizeAtlasError('pool is full')).toEqual({ summary: 'pool is full', truncated: false })
  })

  it('cuts a Kubernetes diff off at the first @@ marker', () => {
    const raw =
      'expand PVC default/x: kube api error: PersistentVolumeClaim "x" is invalid: spec is immutable @@ -6,7 +6,7 @@ "Resources": { "Limits": null } : Invalid'
    const r = summarizeAtlasError(raw)
    expect(r.summary).toBe('expand PVC default/x: kube api error: PersistentVolumeClaim "x" is invalid: spec is immutable')
    expect(r.truncated).toBe(true)
  })

  it('keeps only the first line of a multi-line error', () => {
    const r = summarizeAtlasError('first line\nsecond line')
    expect(r).toEqual({ summary: 'first line', truncated: true })
  })

  it('shortens a long line with an ellipsis and never exceeds the limit', () => {
    const r = summarizeAtlasError('x'.repeat(500))
    expect(r.summary.length).toBeLessThanOrEqual(ATLAS_ERROR_SUMMARY_MAX)
    expect(r.summary.endsWith('…')).toBe(true)
    expect(r.truncated).toBe(true)
  })

  it('drops a trailing colon left by the cut', () => {
    expect(summarizeAtlasError('failed: @@ -1 +1 @@ x').summary).toBe('failed')
  })

  it('handles an empty error', () => {
    expect(summarizeAtlasError('  ')).toEqual({ summary: '', truncated: false })
  })
})
