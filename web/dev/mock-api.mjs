// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
//
// A tiny fake Zorvia API for designing the console without a cluster:
//   node dev/mock-api.mjs        (then `npm run dev`; Vite proxies /api to :9095)
// Sign in as demo / zorvia-demo. Data is invented. Unknown GET routes answer with an empty list.
import { createServer } from 'node:http'

const PORT = Number(process.env.MOCK_PORT || 9095)
const USER = { id: 'u-demo', username: 'demo', role: 'admin', must_change_password: false }
const PASS = 'zorvia-demo'

const images = ['ubuntu-24.04', 'debian-13', 'rocky-10', 'windows-server-2025', 'fedora-44', 'alpine-3.22']
const names = [
  ['web-01', 'running', 4, 8192], ['web-02', 'running', 4, 8192], ['api-prod', 'running', 8, 16384],
  ['db-primary', 'running', 16, 65536], ['db-replica', 'running', 16, 65536], ['cache-01', 'running', 2, 4096],
  ['ci-runner-3', 'starting', 8, 16384], ['build-arm', 'stopped', 8, 16384], ['win-ad-01', 'running', 4, 12288],
  ['staging-api', 'paused', 4, 8192], ['ml-gpu-01', 'running', 32, 131072], ['legacy-crm', 'failed', 2, 4096],
  ['dev-sandbox', 'stopped', 2, 2048], ['monitor-01', 'running', 4, 8192],
]
const vms = names.map(([name, state, cpus, memory], i) => ({
  name, state, cpus, memory, image: images[i % images.length],
  ip: state === 'running' || state === 'paused' ? `10.42.${Math.floor(i / 4)}.${20 + i}` : undefined,
  tags: i % 3 === 0 ? ['production'] : [],
  last_error: state === 'failed' ? 'Guest did not reach the agent within 300 s' : undefined,
}))

const send = (res, code, body) => {
  res.writeHead(code, { 'content-type': 'application/json' })
  res.end(JSON.stringify(body))
}

createServer((req, res) => {
  const url = new URL(req.url, 'http://x')
  // The console calls both /api/v1/... and /api/...; serve the same data on both.
  const path = url.pathname.replace(/^\/api\/v1\//, '/api/')
  let body = ''
  req.on('data', (c) => (body += c))
  req.on('end', () => {
    if (path === '/api/auth/login' && req.method === 'POST') {
      const b = JSON.parse(body || '{}')
      if (b.username === USER.username && b.password === PASS) {
        return send(res, 200, { token: 'mock-token', user_id: USER.id, role: USER.role, username: USER.username })
      }
      return send(res, 401, { error: { message: 'Invalid username or password' } })
    }
    if (path === '/api/instance') {
      return send(res, 200, { product: 'Zorvia', product_id: 'zorvia', version: '0.8.1', hostname: 'lab-01', deploy_mode: 'kubernetes', deploy_label: 'Kubernetes · NodePort 30152', kubernetes: true, kubernetes_namespace: 'zorvia-system' })
    }
    if (path === '/api/auth/me') return send(res, 200, USER)
    if (path === '/api/vms' && req.method === 'GET') return send(res, 200, vms)
    const one = path.match(/^\/api\/vms\/([^/]+)$/)
    if (one && req.method === 'GET') {
      const vm = vms.find((v) => v.name === one[1])
      return vm ? send(res, 200, vm) : send(res, 404, { error: { message: 'VM not found' } })
    }
    if (path.startsWith('/api/')) return send(res, 200, req.method === 'GET' ? [] : {})
    send(res, 404, { error: { message: 'not found' } })
  })
}).listen(PORT, '127.0.0.1', () => console.log(`mock API on http://127.0.0.1:${PORT}`))
