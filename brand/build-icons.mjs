// Renders PNG and .icns icons from the SVGs in brand/. Needs Playwright's Chromium (web/node_modules) and macOS iconutil.
//   (cd web && npm ci && npx playwright install chromium) && node brand/build-icons.mjs
import { createRequire } from 'node:module'
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.join(here, '..')
const { chromium } = createRequire(path.join(root, 'web/package.json'))('@playwright/test')
const svg = (n) => fs.readFileSync(path.join(here, n), 'utf8')
const browser = await chromium.launch()

async function png(svgName, size, out) {
  const page = await browser.newPage({ viewport: { width: size, height: size }, deviceScaleFactor: 1 })
  await page.setContent(`<body style="margin:0;background:transparent"><div style="width:${size}px;height:${size}px">${svg(svgName).replace('<svg', `<svg width="${size}" height="${size}"`)}</div></body>`)
  await page.screenshot({ path: out, omitBackground: true, clip: { x: 0, y: 0, width: size, height: size } })
  await page.close()
}

// Console: apple-touch-icon is full bleed (iOS rounds it itself).
await png('icon-maskable.svg', 180, path.join(root, 'web/public/apple-touch-icon.png'))

// Desktop (Tauri): the PNG sizes listed in tauri.conf.json, a 1024 source, and icon.icns.
const icons = path.join(root, 'desktop/src-tauri/icons')
for (const [name, size] of [['32x32.png', 32], ['64x64.png', 64], ['128x128.png', 128], ['128x128@2x.png', 256], ['icon.png', 512], ['source.png', 1024]]) {
  await png('icon.svg', size, path.join(icons, name))
}
const set = fs.mkdtempSync(path.join(process.env.TMPDIR || '/tmp', 'zorvia-')) + '/icon.iconset'
fs.mkdirSync(set)
for (const [name, size] of [['icon_16x16', 16], ['icon_16x16@2x', 32], ['icon_32x32', 32], ['icon_32x32@2x', 64], ['icon_128x128', 128], ['icon_128x128@2x', 256], ['icon_256x256', 256], ['icon_256x256@2x', 512], ['icon_512x512', 512], ['icon_512x512@2x', 1024]]) {
  await png('icon.svg', size, path.join(set, name + '.png'))
}
execFileSync('iconutil', ['-c', 'icns', set, '-o', path.join(icons, 'icon.icns')])
await browser.close()
console.log('icons written')
