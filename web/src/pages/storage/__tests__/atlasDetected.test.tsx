// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import AtlasDetected from '../AtlasDetected'

const found = {
  namespace: 'atlas',
  service: 'atlas-gateway',
  url: 'http://atlas-gateway.atlas.svc.cluster.local:5110',
  version: '0.13.7',
  verified: true,
}

describe('AtlasDetected', () => {
  it('names the address and version and says what to set', () => {
    const html = renderToStaticMarkup(<AtlasDetected found={found} />)
    expect(html).toContain('Atlas found in this cluster')
    expect(html).toContain('(v0.13.7)')
    expect(html).toContain('http://atlas-gateway.atlas.svc.cluster.local:5110')
    expect(html).toContain('zorvia-atlas')
    expect(html).toContain('ATLAS_URL=')
    expect(html).not.toContain('did not answer')
  })

  it('warns when the service exists but did not answer as Atlas', () => {
    const html = renderToStaticMarkup(<AtlasDetected found={{ ...found, version: null, verified: false }} />)
    expect(html).toContain('did not answer as Atlas')
    expect(html).not.toContain('(v')
  })
})
