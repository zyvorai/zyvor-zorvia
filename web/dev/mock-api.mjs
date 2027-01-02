// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
//
// A tiny fake Zorvia API for designing the console without a cluster:
//   node dev/mock-api.mjs        (then `npm run dev`; Vite proxies /api to :9095)
// dev/screenshots.mjs retakes the docs screenshots against it.
// Sign in as demo / zorvia-demo. Data is invented. Unknown GET routes answer with an empty list.
import { createServer } from 'node:http'
import { fixture, withScenario } from './mock-fixtures.mjs'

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
  ip: state === 'running' || state === 'paused' ? `192.0.2.${20 + i}` : undefined,
  tags: i % 3 === 0 ? ['production'] : [],
  last_error: state === 'failed' ? 'Guest did not reach the agent within 300 s' : undefined,
}))

const send = (res, code, body) => {
  if (code === 200) body = withScenario(body, res.scenario)
  res.writeHead(code, { 'content-type': 'application/json' })
  res.end(JSON.stringify(body))
}

createServer((req, res) => {
  const url = new URL(req.url, 'http://x')
  // The console calls both /api/v1/... and /api/...; serve the same data on both.
  const path = url.pathname.replace(/^\/api\/v1\//, '/api/')
  let body = ''
  req.on('data', (c) => (body += c))
  res.scenario = req.headers['x-mock-scenario']
  req.on('end', () => {
    if (path === '/api/auth/login' && req.method === 'POST') {
      const b = JSON.parse(body || '{}')
      if (b.username === USER.username && b.password === PASS) {
        return send(res, 200, { token: 'mock-token', user_id: USER.id, role: USER.role, username: USER.username })
      }
      return send(res, 401, { error: { message: 'Invalid username or password' } })
    }
    if (path === '/api/instance') {
      return send(res, 200, { product: 'Zorvia', product_id: 'zorvia', version: '0.10.0', hostname: 'lab-01', deploy_mode: 'kubernetes', deploy_label: 'Kubernetes · NodePort 30152', kubernetes: true, kubernetes_namespace: 'zorvia-system' })
    }
    if (path === '/api/auth/me') return send(res, 200, USER)
    if (path === '/api/assistant/status') return send(res, 200, { enabled: true, model: 'claude-sonnet-5-5' })
    if (path === '/api/assistant/chat' && req.method === 'POST') {
      const msgs = JSON.parse(body || '{}').messages || []
      const last = String(msgs[msgs.length - 1]?.content || '').toLowerCase()
      if (/\b(delete|remove)\b/.test(last)) {
        const name = (last.match(/\b(?:delete|remove)\s+(?:vm\s+)?([a-z0-9][a-z0-9._-]*)/) || [])[1] || 'dev-sandbox'
        return send(res, 200, {
          status: 'needs_approval', reply: `I can delete ${name}. Please review and confirm.`, turns: 1, steps: [],
          pending: {
            tool: 'delete_vm', arguments: { name }, approval_token: 'mock-token', expires_at_unix: Math.floor(Date.now() / 1000) + 300,
            plan: { preview: true, applied: false, tool: 'delete_vm', would_call: { method: 'DELETE', path: `/api/vms/${name}`, body: null },
              impact: 'Permanently deletes the virtual machine. Its disks may be removed with it.', current_state: vms.find((v) => v.name === name) || null },
          },
        })
      }
      const stopped = vms.filter((v) => v.state !== 'running')
      return send(res, 200, {
        status: 'done', turns: 2,
        reply: `${stopped.length} VMs are not running: ${stopped.map((v) => `${v.name} (${v.state})`).join(', ')}.`,
        steps: [{ tool: 'list_vms', arguments: {}, ok: true, result: JSON.stringify(vms.map((v) => ({ name: v.name, state: v.state })), null, 2).slice(0, 1500) }],
      })
    }
    if (path === '/api/assistant/approve' && req.method === 'POST') {
      const b = JSON.parse(body || '{}')
      return send(res, 200, { status: 'done', ok: true, tool: b.tool, result: 'OK (204)', step: { tool: b.tool, arguments: b.arguments || {}, ok: true, result: 'OK (204)' } })
    }
    // ---- Demo data for the showcase pages (deterministic; documentation addresses only) ----
    if (path === '/api/events/stream') {
      res.writeHead(200, { 'content-type': 'text/event-stream', 'cache-control': 'no-cache', connection: 'keep-alive' })
      const base = Date.parse('2026-12-12T14:02:00Z')
      const feed = [
        ['started', 'web-01', 'VM started (cloud-init finished)'], ['created', 'build-02', 'VM created from template ubuntu-24.04'],
        ['started', 'build-02', 'VM started'], ['warning', 'db-01', 'Disk latency above 40 ms on vda for 60 s'],
        ['paused', 'staging-api', 'VM paused by operator demo'], ['resumed', 'staging-api', 'VM resumed'],
        ['started', 'cache-01', 'VM started'], ['warning', 'db-01', 'Snapshot nightly-0300 took 212 s (threshold 120 s)'],
        ['stopped', 'dev-sandbox', 'VM stopped (graceful shutdown)'], ['error', 'legacy-crm', 'Guest did not reach the agent within 300 s'],
        ['started', 'api-prod', 'VM started'], ['created', 'cache-01', 'VM created from template debian-13'],
      ]
      feed.forEach(([event_type, vm_name, detail], i) => {
        const ev = { id: `ev-${i + 1}`, event_type, vm_name, detail, timestamp: new Date(base + i * 47000).toISOString() }
        res.write(`event: vm\ndata: ${JSON.stringify(ev)}\n\n`)
      })
      const ka = setInterval(() => res.write(': keep-alive\n\n'), 15000)
      req.on('close', () => clearInterval(ka))
      return
    }
    if (path === '/api/templates' && req.method === 'GET') {
      // Mirrors TemplateManager::list_by_family: 38 names (aliases included), display-name family keys, sorted.
      return send(res, 200, {
        Ubuntu: ['ubuntu', 'ubuntu-22.04', 'ubuntu-24.04', 'ubuntu-26.04'],
        Fedora: ['fedora', 'fedora-43', 'fedora-44'],
        CentOS: ['centos', 'centos-stream-10', 'centos-stream-9'],
        Debian: ['debian', 'debian-12', 'debian-13'],
        RHEL: ['rhel', 'rhel-8', 'rhel-9'],
        AlmaLinux: ['almalinux', 'almalinux-10', 'almalinux-9'],
        OpenSUSE: ['opensuse', 'opensuse-leap', 'opensuse-leap-15.6', 'opensuse-leap-16.0', 'opensuse-tumbleweed'],
        'Arch Linux': ['arch'],
        'Oracle Linux': ['oracle', 'oracle-8', 'oracle-9'],
        Windows: ['windows', 'windows-10', 'windows-11', 'windows-2019', 'windows-2022'],
        FreeBSD: ['freebsd', 'freebsd-13', 'freebsd-14'],
        Flatcar: ['flatcar'],
        Talos: ['talos'],
      })
    }
    const tpl = path.match(/^\/api\/templates\/([^/]+)$/)
    if (tpl && req.method === 'GET') {
      return send(res, 200, {
        name: tpl[1], cpu: { cores: /windows/.test(tpl[1]) ? 4 : 2, sockets: 1, threads: 1, model: 'host-passthrough' }, memory: { guest: /windows/.test(tpl[1]) ? '8Gi' : '4Gi' },
        firmware: { bootloader: 'efi' }, features: { acpi: true, smm: false }, eviction_strategy: 'LiveMigrate',
        enable_tpm: /windows/.test(tpl[1]), enable_rng: true, machine_type: 'q35',
      })
    }
    if (path === '/api/images' && req.method === 'GET') {
      const GB = 1024 ** 3
      return send(res, 200, [
        ['ubuntu-24.04', 'qcow2', 3.5], ['ubuntu-22.04', 'qcow2', 2.9], ['debian-13', 'qcow2', 2.1], ['debian-12', 'qcow2', 2.0],
        ['rocky-10', 'qcow2', 1.9], ['rocky-9', 'qcow2', 1.8], ['fedora-44', 'qcow2', 4.2], ['alpine-3.22', 'qcow2', 0.2],
        ['windows-server-2025', 'raw', 18.5], ['blank-20g', 'raw', 20], ['blank-40g', 'raw', 40],
      ].map(([n, format, gb]) => ({ name: n, path: `/var/lib/zorvia/images/${n}.${format}`, format, size_bytes: Math.round(gb * GB), mod_time: '2026-12-01T08:00:00Z' })))
    }
    if (path === '/api/namespaces') return send(res, 200, { namespaces: ['default', 'monitoring', 'zorvia-system'] })
    if (path === '/api/pods/capabilities') return send(res, 200, { logs: true, exec: true, delete: true })
    if (path === '/api/pods' && req.method === 'GET') {
      const ns = url.searchParams.get('namespace')
      const mk = (name, namespace, owner, restarts, age, node, ip, phase = 'Running', ready = '1/1', ctr = name.replace(/-[a-z0-9]+(-[a-z0-9]{5})?$/, '')) => ({
        name, namespace, phase, status: phase, ready, restarts, created: null, age_seconds: age, node, pod_ip: ip, owner_kind: owner,
        containers: [{ name: ctr, image: `registry.example.com/${ctr}:1.4.2`, init: false, ready: phase === 'Running', restarts, state: phase.toLowerCase() }],
      })
      const pods = [
        mk('zorvia-api-6d9f7c5b84-k2x8m', 'zorvia-system', 'ReplicaSet', 0, 86400, 'node-01', '192.0.2.31', 'Running', '1/1', 'zorvia-api'),
        mk('zorvia-console-5c8b6d7f9-q4w7t', 'zorvia-system', 'ReplicaSet', 0, 86400, 'node-02', '192.0.2.32', 'Running', '1/1', 'zorvia-console'),
        mk('zorvia-controller-7b9c4d6f58-zp2lv', 'zorvia-system', 'ReplicaSet', 1, 172800, 'node-01', '192.0.2.33', 'Running', '1/1', 'zorvia-controller'),
        mk('zorvia-db-migrate-29841000-8hn5d', 'zorvia-system', 'Job', 0, 14400, 'node-03', '192.0.2.34', 'Succeeded', '0/1', 'migrate'),
        mk('prometheus-server-0', 'monitoring', 'StatefulSet', 0, 432000, 'node-02', '192.0.2.41', 'Running', '2/2', 'prometheus'),
        mk('grafana-7d4f8c9b65-mn6rk', 'monitoring', 'ReplicaSet', 2, 432000, 'node-03', '192.0.2.42', 'Running', '1/1', 'grafana'),
        mk('node-exporter-4gjxh', 'monitoring', 'DaemonSet', 0, 432000, 'node-01', '192.0.2.43', 'Running', '1/1', 'node-exporter'),
        mk('node-exporter-9tq2c', 'monitoring', 'DaemonSet', 0, 432000, 'node-02', '192.0.2.44', 'Running', '1/1', 'node-exporter'),
        mk('node-exporter-w7d5p', 'monitoring', 'DaemonSet', 0, 432000, 'node-03', '192.0.2.45', 'Running', '1/1', 'node-exporter'),
        mk('demo-web-8c7d5b6f4-r9j2s', 'default', 'ReplicaSet', 0, 7200, 'node-02', '192.0.2.51', 'Running', '1/1', 'demo-web'),
        mk('demo-worker-5f6b7c8d9-hk3vb', 'default', 'ReplicaSet', 3, 7200, 'node-03', '192.0.2.52', 'Running', '1/1', 'demo-worker'),
        mk('demo-batch-29841300-t6c8x', 'default', 'Job', 0, 1800, 'node-01', '192.0.2.53', 'Succeeded', '0/1', 'demo-batch'),
      ]
      return send(res, 200, { pods: ns ? pods.filter((p) => p.namespace === ns) : pods })
    }
    const podSub = path.match(/^\/api\/pods\/([^/]+)\/([^/]+)\/(events|yaml)$/)
    if (podSub && podSub[3] === 'events') {
      return send(res, 200, { events: [
        { type: 'Normal', reason: 'Scheduled', message: `Successfully assigned ${podSub[1]}/${podSub[2]} to node-01`, count: 1, source: 'default-scheduler', first_seen: '2026-12-12T13:10:00Z', last_seen: '2026-12-12T13:10:00Z' },
        { type: 'Normal', reason: 'Pulled', message: 'Container image "registry.example.com/zorvia-api:1.4.2" already present on machine', count: 1, source: 'kubelet', first_seen: '2026-12-12T13:10:02Z', last_seen: '2026-12-12T13:10:02Z' },
        { type: 'Normal', reason: 'Started', message: 'Started container zorvia-api', count: 1, source: 'kubelet', first_seen: '2026-12-12T13:10:03Z', last_seen: '2026-12-12T13:10:03Z' },
      ] })
    }
    if (podSub && podSub[3] === 'yaml') {
      return send(res, 200, { yaml: [
        'apiVersion: v1', 'kind: Pod', 'metadata:', '  annotations:', '    zorvia.dev/restartedAt: "2026-12-12T13:10:00Z"', '  creationTimestamp: "2026-12-12T13:10:00Z"',
        `  generateName: ${podSub[2].replace(/-[a-z0-9]{5}$/, '-')}`, '  labels:', '    app.kubernetes.io/component: api', '    app.kubernetes.io/name: zorvia', '    pod-template-hash: 6d9f7c5b84',
        `  name: ${podSub[2]}`, `  namespace: ${podSub[1]}`, '  ownerReferences:', '    - apiVersion: apps/v1', '      blockOwnerDeletion: true', '      controller: true', '      kind: ReplicaSet',
        '      name: zorvia-api-6d9f7c5b84', 'spec:', '  containers:', '    - name: zorvia', '      image: registry.example.com/zorvia-api:1.4.2', '      ports:', '        - containerPort: 9090',
        '          protocol: TCP', '      resources:', '        requests:', '          cpu: 250m', '          memory: 256Mi', '  nodeName: node-01', 'status:', '  phase: Running', '  podIP: 192.0.2.31',
      ].join('\n') + '\n' })
    }
    const vmMetrics = path.match(/^\/api\/vms\/([^/]+)\/metrics$/)
    if (vmMetrics && req.method === 'GET') {
      const vm = vms.find((v) => v.name === vmMetrics[1])
      const memBytes = (vm?.memory || 8192) * 1024 * 1024
      const t0 = Date.parse('2026-12-12T14:27:40Z')
      const history = Array.from({ length: 30 }, (_, i) => ({
        ts: new Date(t0 + i * 5000).toISOString(),
        cpu_usage: 22 + 14 * Math.sin(i / 3.2) + (i % 5) * 1.7,
        memory_usage: memBytes * (0.46 + 0.04 * Math.sin(i / 6) + i * 0.001),
        disk_usage: 3_000_000 + 1_200_000 * Math.sin(i / 4),
      }))
      const last = history[history.length - 1]
      return send(res, 200, { cpu_usage: last.cpu_usage, memory_usage: last.memory_usage, disk_usage: last.disk_usage, network_rx: 184_320, network_tx: 92_160, source: 'kubevirt-status', phase: 'Running', history })
    }
    const vmLogs = path.match(/^\/api\/vms\/([^/]+)\/logs$/)
    if (vmLogs && req.method === 'GET') {
      const lines = ['Booting from Hard Disk...', 'Linux version 6.8.0-49-generic (buildd@lcy02) #49-Ubuntu SMP', 'Command line: BOOT_IMAGE=/vmlinuz root=/dev/vda1 ro console=ttyS0',
        'systemd[1]: Reached target Basic System.', 'cloud-init[612]: Cloud-init v. 24.3 running modules:final', 'systemd[1]: Started OpenBSD Secure Shell server.',
        'sshd[701]: Server listening on 0.0.0.0 port 22.', 'zorvia-agent[744]: connected to host, heartbeat 5s', `systemd[1]: Startup finished in 4.812s.`]
      return send(res, 200, { entries: lines.map((message, i) => ({ timestamp: new Date(Date.parse('2026-12-12T13:10:00Z') + i * 1300).toISOString(), message, priority: 6 })), count: lines.length })
    }
    if (path === '/api/vms' && req.method === 'GET') return send(res, 200, vms)
    const one = path.match(/^\/api\/vms\/([^/]+)$/)
    if (one && req.method === 'GET') {
      const vm = vms.find((v) => v.name === one[1])
      return vm ? send(res, 200, vm) : send(res, 404, { error: { message: 'VM not found' } })
    }
    if (req.method === 'GET' && fixture(path) !== undefined) return send(res, 200, fixture(path))
    if (path.startsWith('/api/')) return send(res, 200, req.method === 'GET' ? [] : {})
    send(res, 404, { error: { message: 'not found' } })
  })
}).listen(PORT, '127.0.0.1', () => console.log(`mock API on http://127.0.0.1:${PORT}`))
