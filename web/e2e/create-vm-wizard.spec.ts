// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

// Copyright 2026 Zyvor AI Labs · Zyvor Production Licence v2.0
import { test, expect } from '@playwright/test'

// Regression: the wizard's "Next" and "Create" buttons share one DOM slot. Without
// distinct React keys the browser submitted the form on the Resources -> Review "Next",
// creating the VM before the Review step was shown. The API is mocked, so this runs
// against the preview build with no cluster.
test('Next into Review does not create the VM; Create submits exactly once', async ({ page }) => {
  let vmPosts = 0
  await page.addInitScript(() => localStorage.setItem('zorvia_token', 'test'))
  await page.route((url) => url.pathname.startsWith('/api/'), async (route) => {
    const req = route.request()
    const path = new URL(req.url()).pathname
    if (req.method() === 'POST' && path === '/api/vms') {
      vmPosts++
      return route.fulfill({ status: 201, contentType: 'application/json', body: JSON.stringify({ name: 'wizard-vm', state: 'starting' }) })
    }
    if (path.includes('auth/me')) {
      return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ id: '1', role: 'admin', username: 'admin' }) })
    }
    const isList = /\/(vms|images|templates|nodes|networks|devices|zones|snapshots|backups|catalog|pods|alerts)\/?$/.test(path)
    return route.fulfill({ status: 200, contentType: 'application/json', body: isList ? '[]' : '{}' })
  })

  await page.goto('/app/create')
  await page.locator('#vm-name').fill('wizard-vm')
  await page.locator('#vm-image').fill('quay.io/kubevirt/cirros-container-disk-demo')
  await page.getByRole('button', { name: /^next$/i }).click()
  await page.locator('#vm-memory').fill('1024')
  await page.locator('#vm-disk').fill('2')
  await page.getByRole('button', { name: /^next$/i }).click()

  const create = page.getByRole('button', { name: /create virtual machine/i })
  await expect(create).toBeVisible()
  expect(vmPosts, 'Next must not submit the form').toBe(0)

  await create.click()
  await expect.poll(() => vmPosts).toBe(1)
})

// Regression: on this long page the validation banner sits far above the Next button. A failed
// Next used to look like a dead button. The banner must be announced, focused and scrolled into
// view, every time, even when the message repeats.
test('failed Next brings the validation error into view and announces it', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 })
  await page.addInitScript(() => localStorage.setItem('zorvia_token', 'test'))
  await page.route((url) => url.pathname.startsWith('/api/'), async (route) => {
    const path = new URL(route.request().url()).pathname
    if (path.includes('auth/me')) {
      return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ id: '1', role: 'admin', username: 'admin' }) })
    }
    const isList = /\/(vms|images|templates|nodes|networks|devices|zones|snapshots|backups|catalog|pods|alerts)\/?$/.test(path)
    return route.fulfill({ status: 200, contentType: 'application/json', body: isList ? '[]' : '{}' })
  })

  await page.goto('/app/create')
  await page.locator('#vm-name').fill('My VM!_bad')
  const next = page.getByRole('button', { name: /^next$/i })
  await next.scrollIntoViewIfNeeded()
  await next.click()

  const alert = page.getByRole('alert').filter({ hasText: /VM name must start/ })
  await expect(alert).toBeVisible()
  await expect(alert).toBeInViewport()
  await expect(alert).toBeFocused()

  // Scroll back down and fail again with the same message: it must be brought back into view.
  await next.scrollIntoViewIfNeeded()
  await expect(alert).not.toBeInViewport()
  await next.click()
  await expect(alert).toBeInViewport()
  await expect(alert).toBeFocused()
})

// Regression: Expose SSH/VNC used to fail silently. The server creates the VM, then exposes the
// ports, and a failed expose still answered 201, so the console said "created" while the port was
// never opened. The failure must reach the user.
test('a failed port expose is shown instead of a plain success', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('zorvia_token', 'test'))
  await page.route((url) => url.pathname.startsWith('/api/'), async (route) => {
    const req = route.request()
    const path = new URL(req.url()).pathname
    if (req.method() === 'POST' && path === '/api/vms') {
      return route.fulfill({
        status: 201,
        contentType: 'application/json',
        body: JSON.stringify({
          name: 'wizard-vm',
          state: 'starting',
          port_forward_errors: [
            { guest_port: 22, protocol: 'tcp', code: 'RBAC_FORBIDDEN', message: 'Zorvia is not allowed to create Services.' },
          ],
        }),
      })
    }
    if (path.includes('auth/me')) {
      return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ id: '1', role: 'admin', username: 'admin' }) })
    }
    const isList = /\/(vms|images|templates|nodes|networks|devices|zones|snapshots|backups|catalog|pods|alerts)\/?$/.test(path)
    return route.fulfill({ status: 200, contentType: 'application/json', body: isList ? '[]' : '{}' })
  })

  await page.goto('/app/create')
  await page.locator('#vm-name').fill('wizard-vm')
  await page.locator('#vm-image').fill('quay.io/kubevirt/cirros-container-disk-demo')
  await page.getByRole('button', { name: /^next$/i }).click()
  await page.locator('#vm-memory').fill('1024')
  await page.locator('#vm-disk').fill('2')
  await page.getByRole('button', { name: /^next$/i }).click()
  await page.getByRole('button', { name: /create virtual machine/i }).click()

  await expect(page.getByText(/could not be exposed/i)).toBeVisible()
  await expect(page.getByText(/SSH \(22\): Zorvia is not allowed to create Services/)).toBeVisible()
  await expect(page.getByText("VM 'wizard-vm' created", { exact: true })).toHaveCount(0)
})
