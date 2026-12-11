// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { test, expect, type Page } from '@playwright/test'

// Visual regression for sign-in, dashboard and VM list in light and dark.
// Baselines are NOT committed. Generate them against the mock API:
//   npm run dev:mock   (in one shell)
//   PLAYWRIGHT_BASE_URL=<vite url> npx playwright test e2e/visual.spec.ts --update-snapshots
// The API is stubbed below so the run is deterministic without the mock too.

const VMS = [
  { name: 'web-01', state: 'running', cpus: 2, memory: 2048, ip: '10.0.0.11', node: 'node-a', tags: [] },
  { name: 'db-01', state: 'running', cpus: 4, memory: 8192, ip: '10.0.0.12', node: 'node-b', tags: [] },
  { name: 'build-02', state: 'stopped', cpus: 2, memory: 4096, ip: '', node: 'node-a', tags: [] },
]

async function stubApi(page: Page) {
  await page.addInitScript(() => localStorage.setItem('zorvia_token', 'test'))
  await page.route((url) => url.pathname.startsWith('/api/'), async (route) => {
    const path = new URL(route.request().url()).pathname
    const json = (body: unknown) =>
      route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) })
    if (path.includes('auth/me')) return json({ id: '1', role: 'admin', username: 'admin' })
    if (/\/vms\/?$/.test(path)) return json(VMS)
    const isList = /\/(images|templates|nodes|networks|devices|zones|snapshots|backups|catalog|pods|alerts|events)\/?$/.test(path)
    return json(isList ? [] : {})
  })
}

const shot = { animations: 'disabled', maxDiffPixelRatio: 0.02 } as const

for (const scheme of ['light', 'dark'] as const) {
  test.describe(`visual ${scheme}`, () => {
    test.use({ colorScheme: scheme, viewport: { width: 1280, height: 800 } })

    test.beforeEach(async ({ page }) => {
      await page.addInitScript((s) => localStorage.setItem('zorvia-theme', s), scheme)
    })

    test('sign-in', async ({ page }) => {
      await page.goto('/sign-in')
      await page.waitForLoadState('networkidle')
      await expect(page).toHaveScreenshot(`sign-in-${scheme}.png`, shot)
    })

    test('dashboard', async ({ page }) => {
      await stubApi(page)
      await page.goto('/app')
      await expect(page.getByRole('heading').first()).toBeVisible()
      await page.waitForLoadState('networkidle')
      await expect(page).toHaveScreenshot(`dashboard-${scheme}.png`, shot)
    })

    test('vm list', async ({ page }) => {
      await stubApi(page)
      await page.goto('/app/vms')
      await expect(page.getByText('web-01').first()).toBeVisible()
      await page.waitForLoadState('networkidle')
      await expect(page).toHaveScreenshot(`vm-list-${scheme}.png`, shot)
    })
  })
}
