// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { test, expect, type Page } from '@playwright/test'

// Stopping or restarting a VM asks first, from every place it can be done. The API is mocked.
async function mock(page: Page) {
  const stopped: string[] = []
  const vm = (name: string) => ({ name, namespace: 'default', state: 'running', status: 'Running', ready: true, cpus: 1, memory: 1024, tags: [] })
  await page.addInitScript(() => localStorage.setItem('zorvia_token', 'test'))
  await page.route((url) => url.pathname.startsWith('/api/'), async (route) => {
    const req = route.request()
    const path = new URL(req.url()).pathname
    const json = (body: unknown) => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) })
    const stop = path.match(/\/vms\/([^/]+)\/stop$/)
    if (stop && req.method() === 'POST') {
      stopped.push(stop[1])
      return route.fulfill({ status: 204, body: '' })
    }
    if (path.includes('auth/me')) return json({ id: '1', role: 'admin', username: 'admin' })
    if (path === '/api/vms/web1') return json(vm('web1'))
    if (path === '/api/vms' || path === '/api/v1/vms') return json(path === '/api/vms' ? [vm('web1'), vm('web2')] : { data: [vm('web1'), vm('web2')] })
    const isList = /\/(images|templates|nodes|networks|devices|zones|snapshots|backups|catalog|pods|alerts)\/?$/.test(path)
    return json(isList ? [] : {})
  })
  return stopped
}

const dialog = (page: Page) => page.getByRole('dialog').or(page.getByRole('alertdialog')).filter({ hasText: /Virtual Machine/ })

async function cancelThenConfirm(page: Page, open: () => Promise<void>, stopped: string[], expected: string[]) {
  await open()
  await expect(dialog(page)).toContainText('Stop')
  await dialog(page).getByRole('button', { name: /cancel/i }).click()
  await expect(dialog(page)).toHaveCount(0)
  expect(stopped).toEqual([])
  await open()
  await dialog(page).getByRole('button', { name: 'Stop', exact: true }).click()
  await expect.poll(() => [...stopped].sort()).toEqual(expected)
}

test('VM page', async ({ page }) => {
  const stopped = await mock(page)
  await page.goto('/app/vms/web1')
  await cancelThenConfirm(page, () => page.locator('main').getByRole('button', { name: 'Stop', exact: true }).click(), stopped, ['web1'])
})

for (const view of ['grid', 'table']) {
  test(`VM list, ${view} view`, async ({ page }) => {
    const stopped = await mock(page)
    await page.addInitScript((v) => localStorage.setItem('vm-view-mode', v), view)
    await page.goto('/app/vms')
    const button = view === 'grid'
      ? page.locator('main').getByRole('button', { name: /^stop( web1)?$/i }).first()
      : page.getByRole('button', { name: 'Stop web1' })
    await cancelThenConfirm(page, () => button.click(), stopped, ['web1'])
    await expect(page).toHaveURL(/\/app\/vms$/)
  })
}

test('VM list, bulk stop', async ({ page }) => {
  const stopped = await mock(page)
  await page.addInitScript(() => localStorage.setItem('vm-view-mode', 'table'))
  await page.goto('/app/vms')
  const open = async () => {
    const boxes = page.locator('main').getByRole('checkbox')
    await expect(boxes.first()).toBeVisible()
    if (!(await boxes.first().isChecked())) await boxes.first().check()
    await page.getByRole('button', { name: 'Stop 2' }).click()
  }
  await cancelThenConfirm(page, open, stopped, ['web1', 'web2'])
})

test('VM page, restart', async ({ page }) => {
  await mock(page)
  const restarted: string[] = []
  await page.route('**/vms/web1/restart', (route) => {
    restarted.push('web1')
    return route.fulfill({ status: 204, body: '' })
  })
  await page.goto('/app/vms/web1')
  const open = () => page.locator('main').getByRole('button', { name: 'Restart', exact: true }).click()
  await open()
  await dialog(page).getByRole('button', { name: /cancel/i }).click()
  await expect(dialog(page)).toHaveCount(0)
  expect(restarted).toEqual([])
  await open()
  await dialog(page).getByRole('button', { name: 'Restart', exact: true }).click()
  await expect.poll(() => restarted).toEqual(['web1'])
})

test('command palette', async ({ page }) => {
  const stopped = await mock(page)
  await page.goto('/app/vms/web1')
  await expect(page.locator('main').getByRole('button', { name: 'Stop', exact: true })).toBeVisible()
  const open = async () => {
    await page.keyboard.press('Control+k')
    await page.keyboard.type('Stop web1')
    await expect(page.getByRole('option', { name: 'Stop web1' })).toBeVisible()
    await page.keyboard.press('Enter')
  }
  await cancelThenConfirm(page, open, stopped, ['web1'])
})
