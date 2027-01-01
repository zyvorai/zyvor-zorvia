// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { test, expect } from '@playwright/test'
import AxeBuilder from '@axe-core/playwright'

// Signed-in console routes checked with axe. Add a path here to extend coverage.
// Runs against the mock API (web/dev/mock-api.mjs), which accepts any bearer token.
const ROUTES = [
  '/app',
  '/app/vms',
  '/app/create',
  '/app/events',
  '/app/snapshots',
  '/app/templates',
  '/app/pods',
  '/app/security',
  '/app/access-control',
  '/app/two-factor',
  '/app/api-tokens',
  '/app/changelog',
] as const

const THEMES = ['light', 'dark'] as const

test.describe('accessibility: signed-in routes', () => {
  for (const theme of THEMES) {
    for (const route of ROUTES) {
      test(`${route} (${theme}) has no serious or critical axe violations`, async ({ page }) => {
        await page.addInitScript((t) => {
          localStorage.setItem('zorvia_token', 'mock-token')
          localStorage.setItem('zorvia-theme', t)
        }, theme)
        await page.goto(route)
        // Not 'networkidle': the console holds an SSE stream (/api/events/stream) open, so the
        // network never goes idle. Wait for the page shell instead.
        await page.waitForLoadState('load')
        await expect(page).toHaveURL(new RegExp(`${route}$`))
        // Dark sets data-theme="dark" on <html>; light removes the attribute.
        if (theme === 'dark') await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark')
        else await expect(page.locator('html')).not.toHaveAttribute('data-theme', 'dark')
        await expect(page.locator('main, [role="main"]').first()).toBeVisible()
        await page.waitForTimeout(600) // let lazy route chunks and data settle
        const results = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze()
        const blocking = results.violations.filter((v) => v.impact === 'serious' || v.impact === 'critical')
        expect(
          blocking.map((v) => `${v.id}: ${v.help} [${v.nodes.slice(0, 3).map((n) => n.target.join(' ')).join(' | ')}]`),
        ).toEqual([])
      })
    }
  }
})
