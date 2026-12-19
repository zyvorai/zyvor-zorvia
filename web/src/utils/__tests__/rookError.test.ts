// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { describeRookLoadError } from '../rookError'

const FORBIDDEN =
  'Failed to read CephCluster status: ApiError: cephclusters.ceph.rook.io "rook-ceph" is forbidden: User "system:serviceaccount:zorvia-system:zorvia" cannot get resource "cephclusters"'

describe('describeRookLoadError', () => {
  it('explains a Forbidden CephCluster read as "not available", keeping the raw text as detail', () => {
    const p = describeRookLoadError(FORBIDDEN, 'rook-ceph')
    expect(p.headline).toBe('Rook-Ceph is not available to Zorvia in the "rook-ceph" namespace.')
    expect(p.hints.length).toBe(2)
    expect(p.hints[1]).toContain('cephclusters.ceph.rook.io')
    expect(p.technicalDetail).toBe(FORBIDDEN)
  })

  it('treats a missing Rook API the same way', () => {
    const p = describeRookLoadError('Failed to read CephCluster status: the server could not find the requested resource (get cephclusters.ceph.rook.io)', 'storage')
    expect(p.headline).toContain('"storage" namespace')
  })

  it('leaves unrelated failures untouched', () => {
    const p = describeRookLoadError('Internal server error', 'rook-ceph')
    expect(p).toEqual({ headline: 'Internal server error', hints: [], technicalDetail: '' })
  })
})
