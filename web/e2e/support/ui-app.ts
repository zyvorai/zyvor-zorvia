// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
//
// Serves the built console with data from dev/mock-api.mjs (started by playwright.config.ts).

import { mkdirSync } from 'node:fs'
import { expect, type Page } from '@playwright/test'
import { uiProblems } from './ui-checks'

export const MOCK_URL = 'http://127.0.0.1:9095'
export const SHOTS = process.env.UI_SHOTS_DIR || 'test-results/ui-shots'

/** full: long names and a dozen rows per list. */
export type Scenario = 'full' | 'empty' | 'loading' | 'error'
export type Look = { width: number; theme: 'dark' | 'light' }

export const PUBLIC_ROUTES = ['/', '/product', '/platform', '/security', '/sign-in', '/no-such-page']

export const APP_ROUTES = [
  '', 'fleet', 'vms', 'vms/web-01', 'vms/web-01/console', 'create', 'favorites', 'snapshots', 'migrations',
  'vmware-imports', 'migrations/readiness', 'events', 'health-check', 'service-map', 'backups', 'disk-images',
  'golden-images', 'dr-pairs', 'volume-encryption', 'autoscaler', 'certificates', 'backup-scheduler', 'placement',
  'ha-policy', 'volumes', 'network-policies', 'compliance', 'security', 'cost-estimator', 'capacity', 'zones',
  'analytics', 'optimizer', 'templates', 'changelog', 'schedules', 'webhooks', 'alerts', 'warm-pools', 'storage',
  'databridge', 'quotas', 'compare', 'batch-import', 'windows', 'access-control', 'devices', 'apps', 'pods',
  'two-factor', 'api-tokens',
  'pods/zorvia-system/zorvia-api-6d9f7c5b84-k2x8m/logs',
].map((r) => (r ? `/app/${r}` : '/app'))

/** Opens `path` in the given look and returns the console errors and crashes seen from then on. */
export async function open(page: Page, path: string, look: Look, scenario: Scenario = 'full') {
  const errors: string[] = []
  page.on('pageerror', (e) => errors.push(`crash: ${e.message.slice(0, 200)}`))
  page.on('console', (m) => {
    if (m.type() !== 'error') return
    // A refused request is the point of the error state; the browser logs it by itself.
    if (scenario === 'error' && /Failed to load|status of 500|HTTP 500|Mock failure/.test(m.text())) return
    errors.push(`console: ${m.text().slice(0, 200)}`)
  })

  await page.setViewportSize({ width: look.width, height: look.width < 500 ? 844 : 900 })
  await page.emulateMedia({ colorScheme: look.theme, reducedMotion: 'reduce' })
  await page.addInitScript(
    ({ theme, signedIn }) => {
      localStorage.setItem('zorvia-theme', theme)
      if (signedIn) localStorage.setItem('zorvia_token', 'mock-token')
      else localStorage.removeItem('zorvia_token')
    },
    { theme: look.theme, signedIn: path.startsWith('/app') },
  )
  // Terminals and consoles: accept the socket and stay quiet.
  await page.routeWebSocket(/\/ws\//, () => {})
  await page.route((url) => url.pathname.startsWith('/api/'), async (route) => {
    const request = route.request()
    const url = new URL(request.url())
    const session = /\/(auth|instance|features)\b/.test(url.pathname)
    if (!session && scenario === 'loading') return // never answers
    if (!session && scenario === 'error') {
      return route.fulfill({ status: 500, contentType: 'application/json', body: '{"error":{"message":"Mock failure"}}' })
    }
    if (url.pathname.endsWith('/events/stream')) {
      const event = { id: 'ev-1', event_type: 'error', vm_name: 'legacy-crm', detail: 'Guest did not reach the agent', timestamp: '2026-12-12T13:10:00Z' }
      return route.fulfill({ status: 200, contentType: 'text/event-stream', body: scenario === 'empty' ? ': ok\n\n' : `event: vm\ndata: ${JSON.stringify(event)}\n\n` })
    }
    try {
      const response = await route.fetch({
        url: MOCK_URL + url.pathname + url.search,
        headers: { ...request.headers(), 'x-mock-scenario': scenario },
      })
      await route.fulfill({ response })
    } catch (e) {
      if (!page.isClosed()) throw e
    }
  })
  await page.goto(path)
  await settle(page, scenario)
  return errors
}

export async function settle(page: Page, scenario: Scenario = 'full') {
  await expect(page.locator('h1, h2, h3, main, [role=dialog]').first()).toBeVisible({ timeout: 15_000 })
  if (scenario !== 'loading') await page.waitForLoadState('networkidle', { timeout: 5_000 }).catch(() => {})
  await page.waitForTimeout(350)
}

/** Screenshot the page, then check it at the top and, if it scrolls, scrolled half way. */
export async function check(page: Page, errors: string[], shot: string, { fullPage = true } = {}) {
  mkdirSync(SHOTS, { recursive: true })
  await page.screenshot({ path: `${SHOTS}/${shot}.jpg`, type: 'jpeg', quality: 60, fullPage })
  const problems = await uiProblems(page)
  const scrolled = await page.evaluate(() => {
    const max = document.documentElement.scrollHeight - innerHeight
    if (max < 60) return false
    window.scrollTo(0, Math.min(max, 420))
    return true
  })
  if (scrolled) {
    await page.waitForTimeout(150)
    for (const p of await uiProblems(page)) if (!problems.includes(p)) problems.push(`${p} [scrolled]`)
  }
  expect([...errors, ...problems], shot).toEqual([])
}

export const slug = (path: string) => path.replace(/^\//, '').replace(/\//g, '_') || 'home'
