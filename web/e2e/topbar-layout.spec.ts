// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { test, expect } from '@playwright/test'

// The top bar must not overlap itself at common laptop and desktop widths.
for (const width of [320, 375, 390, 430, 1024, 1180, 1240, 1279, 1280, 1366, 1440, 1920]) {
  test(`top bar items do not overlap at ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 })
    await page.addInitScript(() => localStorage.setItem('zorvia_token', 'test'))
    await page.route((url) => url.pathname.startsWith('/api/'), (route) => {
      const path = new URL(route.request().url()).pathname
      const body = path.includes('auth/me') ? { id: '1', role: 'admin', username: 'admin' } : /\/vms\/?$/.test(path) ? [] : {}
      return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) })
    })
    await page.goto('/app/vms')
    await expect(page.locator('.console-topbar')).toBeVisible()
    const boxes = await page.evaluate(() => {
      const sel = ['.console-brand', '.console-nav-trigger', '.console-search-btn', '.console-user']
      return sel
        .flatMap((s) => [...document.querySelectorAll<HTMLElement>(`.console-topbar ${s}`)])
        .map((el) => ({ name: (el.getAttribute('aria-label') || el.textContent || '').trim().slice(0, 20), r: el.getBoundingClientRect() }))
        .filter((b) => b.r.width > 0)
        .map((b) => ({ name: b.name, left: b.r.left, right: b.r.right }))
        .sort((a, b) => a.left - b.left)
    })
    // Below 1180px the links collapse into the menu button; phones also move the account into the menu.
    expect(boxes.length).toBeGreaterThan(width >= 1180 ? 8 : width >= 640 ? 2 : 1)
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width)
    if (width < 1180) await expect(page.locator('.console-menu-toggle')).toBeVisible()
    for (let i = 1; i < boxes.length; i++) {
      expect(boxes[i].left, `${boxes[i - 1].name} overlaps ${boxes[i].name}`).toBeGreaterThanOrEqual(boxes[i - 1].right - 1)
    }
    expect(boxes[boxes.length - 1].right).toBeLessThanOrEqual(width)
    if (width < 640) {
      await page.locator('.console-menu-toggle').click()
      await expect(page.getByRole('button', { name: 'Log out' })).toBeInViewport({ ratio: 1 })
    }
  })
}
