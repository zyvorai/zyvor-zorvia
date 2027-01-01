// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
//
// Retakes the console screenshots used by the docs and the website, with invented data only.
//   node dev/mock-api.mjs                          (shell 1)
//   npm run dev -- --port 4173 --strictPort        (shell 2)
//   node dev/screenshots.mjs [name-substring ...]  (shell 3)
// API answers that a page needs beyond the mock are stubbed here, as are all WebSockets.
// Addresses are from the documentation range 192.0.2.0/24.
import { chromium } from '@playwright/test'
import { copyFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const BASE = process.env.BASE_URL || 'http://127.0.0.1:4173'
const ROOT = fileURLToPath(new URL('../../', import.meta.url))
const SHOTS = `${ROOT}docs/screenshots/`
const only = process.argv.slice(2)

const vm = (name, state, cpus, memory, host, image = 'ubuntu-22.04') => ({
  name, state, cpus, memory, image, tags: [], ip: state === 'running' || state === 'paused' ? `192.0.2.${host}` : undefined,
})
const GUIDE = [vm('web-server', 'running', 2, 2048, 11, 'container')]
const PAIR = [vm('web-server', 'running', 2, 2048, 11, '20Gi'), vm('db-01', 'stopped', 1, 1024, 12, '20Gi')]
const FLEET = [
  vm('web-01', 'running', 4, 8192, 21), vm('web-02', 'running', 4, 8192, 22), vm('api-prod', 'running', 8, 16384, 23, 'debian-13'),
  vm('db-primary', 'running', 16, 32768, 24, 'rocky-10'), vm('cache-01', 'running', 2, 4096, 25, 'debian-13'),
  vm('win-ad-01', 'running', 4, 12288, 26, 'windows-server-2025'), vm('staging-api', 'paused', 4, 8192, 27), vm('dev-sandbox', 'stopped', 2, 2048, 0),
]
const NOW = new Date('2026-12-27T10:30:00')

const capacity = (vms) => {
  const nodes = ['node-01', 'node-02', 'node-03'].map((name, i) => {
    const mine = vms.filter((v, j) => j % 3 === i && v.state === 'running')
    return { name, allocatable_cpu: 32, allocatable_memory_gib: 64, used_cpu: mine.reduce((a, v) => a + v.cpus, 0), used_memory_gib: mine.reduce((a, v) => a + v.memory / 1024, 0), vm_count: mine.length, unschedulable: false }
  })
  const sum = (k) => nodes.reduce((a, n) => a + n[k], 0)
  return { node_count: 3, vm_count: vms.length, total_cpu: 96, total_memory_gib: 192, used_cpu: sum('used_cpu'), used_memory_gib: sum('used_memory_gib'), free_cpu: 96 - sum('used_cpu'), free_memory_gib: 192 - sum('used_memory_gib'), nodes }
}
const metrics = (running) => {
  const history = Array.from({ length: 30 }, (_, i) => ({
    ts: new Date(NOW.getTime() - (30 - i) * 5000).toISOString(), cpu_usage: 22 + 14 * Math.sin(i / 3.2) + (i % 5) * 1.7,
    memory_usage: 2 ** 33 * (0.44 + 0.04 * Math.sin(i / 6)), disk_usage: 3e6 + 1.2e6 * Math.sin(i / 4),
  }))
  return { ...history.at(-1), network_rx: 184320, network_tx: 92160, source: 'prometheus', phase: running ? 'Running' : 'Stopped', history: running ? history : [] }
}
const containerdisks = [
  ['Ubuntu 26.04 LTS', 'ubuntu:26.04'], ['Ubuntu 24.04 LTS', 'ubuntu:24.04'], ['Ubuntu 22.04 LTS', 'ubuntu:22.04'],
  ['Fedora 44', 'fedora:44'], ['CentOS Stream 10', 'centos-stream:10'], ['Debian 13', 'debian:13'],
].map(([n, ref]) => ({ name: `${n} (containerdisk)`, path: `quay.io/containerdisks/${ref}`, format: 'containerdisk', size_bytes: 0, mod_time: '' }))
const blanks = [20, 40].map((gb) => ({ name: `Blank disk (${gb} Gi)`, path: `blank:${gb}Gi`, format: 'blank', size_bytes: gb * 1024 ** 3, mod_time: '' }))

const PODS = [
  ['zorvia-7c9d8b6f54-x2k8m', 'zorvia-system', 'zorvia', 'node-01'],
  ['virt-api-5d8f9c7b6-q4w7t', 'kubevirt', 'virt-api', 'node-02'],
  ['virt-controller-6b7d8f9c5-zp2lv', 'kubevirt', 'virt-controller', 'node-01'],
  ['virt-launcher-web-server-8hn5d', 'default', 'compute', 'node-03'],
].map(([name, namespace, ctr, node], i) => ({
  name, namespace, phase: 'Running', status: 'Running', ready: '1/1', restarts: 0, created: null, age_seconds: 10800 + i * 9000, node, pod_ip: `192.0.2.${31 + i}`, owner_kind: 'ReplicaSet',
  containers: [{ name: ctr, image: 'ghcr.io/zyvorai/zorvia:0.9.0', init: false, ready: true, restarts: 0, state: 'running' }],
}))

const LOGS = [
  'INFO  zorvia::api::http_server::web] Serving console from /usr/share/zorvia/web',
  'INFO  zorvia::api::audit_trail] Audit trail: persistent store opened',
  'INFO  zorvia::api::http_server] Starting HTTPS server',
  'INFO  zorvia::api::leader] Acquired scheduler leadership',
  'INFO  zorvia::api::vms] GET /api/vms 200 4ms',
  'INFO  zorvia::api::vms] POST /api/vms/web-server/start 202 11ms',
  'WARN  zorvia::api::snapshots] Snapshot nightly of db-01 took 212 s (threshold 120 s)',
  'INFO  zorvia::api::vms] GET /api/vms/web-server/metrics 200 6ms',
  'INFO  zorvia::api::templates] GET /api/templates 200 2ms',
  'INFO  zorvia::api::events] SSE client connected (demo)',
].map((l, i) => `2026-12-27T10:0${i}:12Z [2026-12-27T10:0${i}:12Z ${l}`)

// A tiny RFB 3.8 server: one framebuffer showing a login prompt.
function vncServer(ws, frame) {
  let step = 0
  ws.onMessage((m) => {
    const b = Buffer.from(m)
    if (step === 0) { step = 1; ws.send(Buffer.from([1, 1])) }
    else if (step === 1) { step = 2; ws.send(Buffer.alloc(4)) }
    else if (step === 2) {
      step = 3
      const init = Buffer.alloc(24)
      init.writeUInt16BE(frame.w, 0); init.writeUInt16BE(frame.h, 2)
      init.set([32, 24, 0, 1, 0, 255, 0, 255, 0, 255, 0, 8, 16, 0, 0, 0], 4)
      init.writeUInt32BE(4, 20)
      ws.send(Buffer.concat([init, Buffer.from('demo')]))
    } else if (b[0] === 3 && step === 3) {
      step = 4
      const head = Buffer.alloc(16)
      head.writeUInt16BE(1, 2); head.writeUInt16BE(frame.w, 8); head.writeUInt16BE(frame.h, 10)
      ws.send(Buffer.concat([head, frame.data]))
    }
  })
  ws.send(Buffer.from('RFB 003.008\n'))
}

const browser = await chromium.launch()

async function loginFrame() {
  const page = await browser.newPage()
  const [w, h] = [720, 400]
  const b64 = await page.evaluate(([w, h]) => {
    const c = Object.assign(document.createElement('canvas'), { width: w, height: h })
    const x = c.getContext('2d')
    x.fillStyle = '#000'; x.fillRect(0, 0, w, h)
    x.fillStyle = '#ccc'; x.font = '16px Menlo, monospace'
    x.fillText('Ubuntu 22.04 LTS web-server tty1', 8, 24)
    x.fillText('web-server login: _', 8, 64)
    const d = x.getImageData(0, 0, w, h).data
    let s = ''
    for (let i = 0; i < d.length; i += 8192) s += String.fromCharCode(...d.subarray(i, i + 8192))
    return btoa(s)
  }, [w, h])
  await page.close()
  return { w, h, data: Buffer.from(b64, 'base64') }
}
const frame = await loginFrame()

async function shot(file, { path, vms = GUIDE, theme = 'dark', size = [1440, 800], list = 'grid', user = 'admin', pods = PODS, images, act, clip, element }) {
  if (only.length && !only.some((o) => file.includes(o))) return
  const context = await browser.newContext({ viewport: { width: size[0], height: size[1] }, colorScheme: theme, reducedMotion: 'reduce' })
  const page = await context.newPage()
  await page.clock.setFixedTime(NOW)
  await page.addInitScript(([t, l]) => { localStorage.setItem('zorvia_token', 'mock-token'); localStorage.setItem('zorvia-theme', t); localStorage.setItem('vm-view-mode', l) }, [theme, list])
  await page.route((u) => u.pathname.startsWith('/api/'), async (route) => {
    const p = new URL(route.request().url()).pathname.replace(/^\/api\/v1\//, '/api/')
    const json = (body) => route.fulfill({ contentType: 'application/json', body: JSON.stringify(body) })
    if (p === '/api/auth/me') return json({ id: 'u-demo', username: user, role: 'admin', must_change_password: false })
    if (p === '/api/vms') return json(vms)
    const one = p.match(/^\/api\/vms\/([^/]+)$/)
    if (one) return json(vms.find((v) => v.name === one[1]) ?? {})
    const met = p.match(/^\/api\/vms\/([^/]+)\/metrics$/)
    if (met) return json(metrics(vms.find((v) => v.name === met[1])?.state === 'running'))
    if (p === '/api/capacity/overview') return json(capacity(vms))
    if (p === '/api/pods') return json({ pods })
    if (p === '/api/network/hotplug-readiness') return json({ ready: true, kubevirt: { found: true, gate_enabled: true }, multus: { installed: true }, steps: [] })
    if (/^\/api\/pods\/[^/]+\/[^/]+\/events$/.test(p)) return json({ events: [['Scheduled', 'default-scheduler', `Successfully assigned zorvia-system/${PODS[0].name} to node-01`], ['Pulled', 'kubelet', 'Container image "ghcr.io/zyvorai/zorvia:0.9.0" already present on machine'], ['Started', 'kubelet', 'Started container zorvia']].map(([reason, source, message]) => ({ type: 'Normal', reason, source, message, count: 1, first_seen: '2026-12-27T07:30:00Z', last_seen: '2026-12-27T07:30:00Z' })) })
    if (/^\/api\/pods\/[^/]+\/[^/]+\/yaml$/.test(p)) return json({ yaml: ['apiVersion: v1', 'kind: Pod', 'metadata:', '  creationTimestamp: "2026-12-27T07:30:00Z"', '  labels:', '    app.kubernetes.io/name: zorvia', `  name: ${PODS[0].name}`, '  namespace: zorvia-system', 'spec:', '  containers:', '    - name: zorvia', '      image: ghcr.io/zyvorai/zorvia:0.9.0', '      ports:', '        - containerPort: 9090', '          protocol: TCP', '  nodeName: node-01', 'status:', '  phase: Running', '  podIP: 192.0.2.31'].join('\n') + '\n' })
    if (p === '/api/images' && images) return json(images)
    return route.fallback()
  })
  await page.routeWebSocket(/\/ws(\/|\?|$)/, (ws) => {
    const u = ws.url()
    if (u.includes('/ws/vnc/')) return vncServer(ws, frame)
    if (u.includes('/ws/console/')) return ws.send(`\r\nUbuntu 22.04 LTS web-server ttyS0\r\n\r\nweb-server login: `)
    if (u.includes('/logs')) return void setTimeout(() => LOGS.forEach((l) => ws.send(l)), 200)
    if (u.includes('/exec')) return void setTimeout(() => ws.send(Buffer.from('\x1b[1;32mzorvia@zorvia-7c9d8b6f54-x2k8m\x1b[0m:\x1b[1;34m/\x1b[0m$ ls /data\r\naudit.db  operations.db  tls  users.db\r\n\x1b[1;32mzorvia@zorvia-7c9d8b6f54-x2k8m\x1b[0m:\x1b[1;34m/\x1b[0m$ ')), 200)
  })
  // noVNC looks for send/close and friends on the socket's own prototype, which the routed socket lacks.
  await page.addInitScript(() => {
    const Routed = window.WebSocket
    class Socket extends Routed {}
    for (const [k, d] of Object.entries(Object.getOwnPropertyDescriptors(Routed.prototype))) if (k !== 'constructor') Object.defineProperty(Socket.prototype, k, d)
    for (const k of ['send', 'close', 'binaryType', 'onerror', 'onmessage', 'onopen', 'onclose', 'protocol', 'readyState']) {
      if (Object.getOwnPropertyNames(Socket.prototype).includes(k)) continue
      let o = Routed.prototype
      while (o && !Object.getOwnPropertyDescriptor(o, k)) o = Object.getPrototypeOf(o)
      if (o) Object.defineProperty(Socket.prototype, k, Object.getOwnPropertyDescriptor(o, k))
    }
    window.WebSocket = Socket
  })
  await page.goto(BASE + path)
  await page.waitForLoadState('load')
  await page.waitForTimeout(1500)
  if (act) await act(page)
  await page.waitForTimeout(1200)
  await page.mouse.move(0, size[1] - 1)
  const out = file.includes('/') ? ROOT + file : SHOTS + file
  const opts = { path: out, animations: 'disabled', ...(out.endsWith('.jpg') ? { type: 'jpeg', quality: 85 } : {}) }
  if (element) await element(page).screenshot(opts)
  else await page.screenshot({ ...opts, ...(clip ? { clip } : {}) })
  console.log('wrote', out.slice(ROOT.length))
  await context.close()
}

const tab = (name) => async (p) => { await p.getByRole('button', { name, exact: true }).or(p.getByRole('tab', { name, exact: true })).first().click() }
const scrollTo = (locator) => locator.evaluate((e) => e.scrollIntoView({ block: 'center' }))
const podPanel = (name) => async (p) => {
  await p.getByRole('button', { name: /^Logs$/ }).first().click()
  if (name !== 'Logs') await p.getByRole('button', { name, exact: true }).or(p.getByRole('tab', { name, exact: true })).last().click()
  await p.waitForTimeout(800)
  await p.getByRole('button', { name, exact: true }).or(p.getByRole('tab', { name, exact: true })).last().evaluate((e) => window.scrollTo(0, e.getBoundingClientRect().top + window.scrollY - 330))
}
const onlyZorvia = (p) => p.getByPlaceholder(/Search pods/).fill('zorvia-system')
const filtered = (next) => async (p) => { await onlyZorvia(p); if (next) await next(p) }
const wizard = (step) => async (p) => {
  await p.getByLabel(/VM Name/i).or(p.getByPlaceholder(/web-server|my-vm|name/i)).first().fill('web-server')
  await p.getByText('Ubuntu 22.04 LTS (containerdisk)').click()
  if (step === 'basics') return p.evaluate(() => window.scrollTo(0, 0))
  if (step === 'expose') return scrollTo(p.getByText(/Expose SSH/))
  await p.getByRole('button', { name: /^Next/ }).click()
  if (step === 'resources') return scrollTo(p.getByText(/^Root disk/).first())
  await p.getByRole('button', { name: /^Next/ }).click()
  await scrollTo(p.getByRole('button', { name: /Create Virtual Machine/ }))
}
const wiz = { path: '/app/create', images: [...blanks, ...containerdisks] }
const detail = { path: '/app/vms/web-server' }
const big = [1440, 900]

await shot('guide-dashboard.jpg', { path: '/app', vms: [] })
await shot('guide-dashboard-light.jpg', { path: '/app', vms: [], theme: 'light' })
await shot('guide-dashboard-fleet.jpg', { path: '/app', vms: PAIR, size: [1440, 900], element: (p) => p.locator('.zb-grid').first() })
await shot('guide-vms-empty.jpg', { path: '/app/vms', vms: [] })
await shot('guide-vms-list.jpg', { path: '/app/vms' })
await shot('guide-vms-sparkline.jpg', { path: '/app/vms', vms: PAIR, list: 'table' })
await shot('guide-wizard-basics.jpg', { ...wiz, act: wizard('basics') })
await shot('guide-wizard-expose.jpg', { ...wiz, act: wizard('expose') })
await shot('guide-wizard-resources.jpg', { ...wiz, act: wizard('resources') })
await shot('guide-wizard-review.jpg', { ...wiz, act: wizard('review') })
await shot('guide-vm-detail.jpg', { ...detail })
await shot('guide-vm-snapshots.jpg', { ...detail, act: tab('Snapshots') })
await shot('guide-vm-hotplug.jpg', { ...detail, act: tab('Hotplug') })
await shot('guide-vm-console-vnc.jpg', { path: '/app/vms/web-server/console', size: [1440, 900], act: async (p) => { await tab('VNC')(p); await p.waitForTimeout(1000); await p.waitForTimeout(3000); await p.evaluate(() => window.scrollTo(0, 0)) } })
await shot('guide-pods.jpg', { path: '/app/pods', act: filtered() })
await shot('guide-pods-terminal.jpg', { path: '/app/pods', size: [1440, 800], act: filtered(podPanel('Terminal')) })

await shot('website/static/img/console-dashboard.jpg', { path: '/app', vms: FLEET, size: [1440, 900] })
await shot('readme-dashboard.png', { path: '/app', vms: FLEET, size: big })
await shot('readme-vms-list.png', { path: '/app/vms', vms: FLEET, size: big })
await shot('readme-vm-console.png', { path: '/app/vms/web-server/console', size: big })
await shot('readme-vm-metrics.png', { path: '/app/vms/web-01', vms: FLEET, size: big, act: tab('Metrics') })
await shot('readme-templates.png', { path: '/app/templates', size: big })
await shot('readme-pods-page.png', { path: '/app/pods', size: [1440, 800] })
await shot('readme-pods-logs.png', { path: '/app/pods', size: big, act: filtered(podPanel('Logs')) })
await shot('readme-pods-exec.png', { path: '/app/pods', size: big, act: filtered(podPanel('Terminal')) })
await shot('readme-pods-events.png', { path: '/app/pods', size: big, act: filtered(podPanel('Events')) })
await shot('readme-pods-yaml.png', { path: '/app/pods', size: big, act: filtered(podPanel('YAML')) })
await shot('readme-disk-images.png', { path: '/app/disk-images', size: big })
await shot('readme-event-stream.png', { path: '/app/events', size: big })

await browser.close()
