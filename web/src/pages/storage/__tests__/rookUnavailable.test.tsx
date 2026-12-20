// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import RookUnavailable from '../RookUnavailable'
import { describeRookLoadError } from '../../../utils/rookError'

const RAW =
  'Failed to read CephCluster status: ApiError: cephclusters.ceph.rook.io "rook-ceph" is forbidden: User "system:serviceaccount:zorvia-system:zorvia" cannot get resource "cephclusters"'

describe('RookUnavailable', () => {
  const html = renderToStaticMarkup(
    <RookUnavailable
      namespace="rook-ceph"
      problem={describeRookLoadError(RAW, 'rook-ceph')}
      onNamespace={() => {}}
      onRetry={() => {}}
    />,
  )

  it('says Rook is not set up, calmly, as a status and not an alert', () => {
    expect(html).toContain('Rook-Ceph is not set up here')
    expect(html).toContain('role="status"')
    expect(html).not.toContain('role="alert"')
    expect(html).not.toContain('is not available')
  })

  it('keeps the raw server text, but only inside collapsed technical details', () => {
    expect(html).toContain('<details')
    expect(html).toContain('Technical details')
    expect(html.indexOf('forbidden')).toBeGreaterThan(html.indexOf('<details'))
  })

  it('offers the namespace and a way to check again, but no create forms', () => {
    expect(html).toContain('aria-label="Namespace"')
    expect(html).toContain('Check again')
    expect(html).not.toContain('Block Pools')
    expect(html).not.toContain('Create CephCluster')
  })
})
