// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
//
// Every page, menu, dialog and state has to stay clean: nothing overlapping or clipped, no sideways
// scroll, apple-style buttons, readable contrast, no console errors. Data comes from dev/mock-api.mjs.
// Screenshots go to test-results/ui-shots (or UI_SHOTS_DIR).

import { test, type Page } from '@playwright/test'
import { APP_ROUTES, PUBLIC_ROUTES, check, open, settle, slug, type Look, type Scenario } from './support/ui-app'

// Each case loads a page, takes a full screenshot and runs the checks; allow for a busy CI runner.
test.describe.configure({ timeout: 150_000 })
test.afterEach(async ({ page }) => {
  await page.unrouteAll({ behavior: 'ignoreErrors' })
})

const LOOKS: Look[] = [390, 1024, 1440].flatMap((width) => (['dark', 'light'] as const).map((theme) => ({ width, theme })))
const STATE_LOOKS: Look[] = [{ width: 1440, theme: 'dark' }, { width: 390, theme: 'light' }]
const tag = (l: Look) => `${l.width}-${l.theme}`

for (const look of LOOKS) {
  test.describe(`ui ${tag(look)}`, () => {
    for (const path of [...PUBLIC_ROUTES, ...APP_ROUTES]) {
      test(path, async ({ page }) => {
        const errors = await open(page, path, look)
        await check(page, errors, `${tag(look)}/page-${slug(path)}`.replace('/', '-'))
      })
    }
  })
}

for (const look of STATE_LOOKS) {
  for (const state of ['empty', 'loading', 'error'] satisfies Scenario[]) {
    test.describe(`ui ${state} ${tag(look)}`, () => {
      for (const path of APP_ROUTES) {
        test(path, async ({ page }) => {
          const errors = await open(page, path, look, state)
          await check(page, errors, `${tag(look)}-${state}-${slug(path)}`)
        })
      }
    })
  }
}

/** [name, page, what to click, in order] */
const DIALOGS: [string, string, (RegExp | string)[]][] = [
  ['delete-vm', '/app/vms/web-01', [/^Delete VM$/]],
  ['clone-vm', '/app/vms/web-01', [/^Clone$/]],
  ['stop-vm', '/app/vms/web-01', [/^Stop$/]],
  ['new-webhook', '/app/webhooks', [/New Webhook/]],
  ['new-quota', '/app/quotas', [/New Quota/]],
  ['new-backup', '/app/backups', [/New Backup/]],
  ['new-backup-schedule', '/app/backup-scheduler', [/New Schedule/]],
  ['new-power-schedule', '/app/schedules', [/New Schedule/]],
  ['new-alert-rule', '/app/alerts', [/New Rule/]],
  ['alert-rules', '/app/alerts', [/^Rules/]],
  ['add-user', '/app/access-control', [/Add User/]],
  ['new-network-policy', '/app/network-policies', [/New Policy/]],
  ['new-warm-pool', '/app/warm-pools', [/New Pool/]],
  ['start-migration', '/app/migrations', [/Start Migration/]],
  ['permit-device', '/app/devices', [/Permit device/]],
  ['deploy-app', '/app/apps', [/Deploy app/]],
  ['command-palette', '/app', [/^(Search|Open command palette)/]],
  ['assistant', '/app', [/Assistant/]],
  ['palette-picker', '/app', [/palette|colou?r theme|accent/i]],
  ['whats-new', '/app', [/What.s new/i]],
]

const VM_TABS = ['Metrics', 'Disks', 'Network', 'Snapshots', 'Hotplug', 'Devices', 'Guest agent', 'Cloud-init', 'Rescue', 'AI', 'Advanced', 'Logs']

async function click(page: Page, what: RegExp | string) {
  await page.getByRole('button', { name: what }).or(page.getByRole('tab', { name: what })).filter({ visible: true }).first().click()
  await settle(page)
}

for (const look of [{ width: 1440, theme: 'dark' }, { width: 390, theme: 'light' }] satisfies Look[]) {
  test.describe(`ui dialogs ${tag(look)}`, () => {
    for (const [name, path, steps] of DIALOGS) {
      test(name, async ({ page }) => {
        // Below 640px the palette picker and What's new live in the menu; they are covered at 1440.
        test.skip(look.width < 640 && ['palette-picker', 'whats-new'].includes(name))
        const errors = await open(page, path, look)
        for (const step of steps) await click(page, step)
        await check(page, errors, `${tag(look)}-dialog-${name}`, { fullPage: false })
      })
    }

    for (const tab of VM_TABS) {
      test(`VM tab ${tab}`, async ({ page }) => {
        const errors = await open(page, '/app/vms/web-01', look)
        await click(page, new RegExp(`^${tab}$`))
        await check(page, errors, `${tag(look)}-vmtab-${tab.toLowerCase().replace(/ /g, '-')}`)
      })
    }

    test('create VM steps', async ({ page }) => {
      const errors = await open(page, '/app/create', look)
      await page.getByPlaceholder('my-virtual-machine').fill('a-rather-long-virtual-machine-name-for-review')
      await page.getByRole('button', { name: /ubuntu-24\.04/ }).first().click()
      await click(page, /^Next/)
      await check(page, errors, `${tag(look)}-create-step2`)
      await page.evaluate(() => window.scrollTo(0, 0))
      await click(page, /^Next/)
      await check(page, errors, `${tag(look)}-create-step3`)
    })
  })
}

for (const theme of ['dark', 'light'] as const) {
  test(`ui main menus 1440 ${theme}`, async ({ page }) => {
    const errors = await open(page, '/app/vms', { width: 1440, theme })
    const groups = page.locator('button.console-nav-trigger')
    for (let i = 0; i < (await groups.count()); i++) {
      await groups.nth(i).click()
      await page.waitForTimeout(250)
      await check(page, errors, `1440-${theme}-menu-${i}`, { fullPage: false })
      await page.keyboard.press('Escape')
      await page.evaluate(() => window.scrollTo(0, 0))
    }
  })
  for (const width of [390, 1024]) {
    test(`ui main menu ${width} ${theme}`, async ({ page }) => {
      const errors = await open(page, '/app/vms', { width, theme })
      await page.locator('.console-menu-toggle').click()
      await page.waitForTimeout(250)
      await check(page, errors, `${width}-${theme}-menu`, { fullPage: false })
    })
  }
}
