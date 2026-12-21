// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { renderToStaticMarkup } from 'react-dom/server'
import { PasswordHelp } from '../SignIn'

describe('PasswordHelp', () => {
  const html = renderToStaticMarkup(<PasswordHelp instance={null} open />)

  it('shows the real secret key', () => {
    expect(html).toContain('{.data.admin-password}')
  })

  it('tells k3s users to use sudo k3s kubectl', () => {
    expect(html).toContain('sudo k3s kubectl')
    expect(html).toContain('localhost:8080')
  })
})
