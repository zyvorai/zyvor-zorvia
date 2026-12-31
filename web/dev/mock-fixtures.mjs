// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
//
// Invented data for the list pages of the mock API, in the shapes the console expects.
// With the header `x-mock-scenario: full` every list grows to a dozen rows with very long names,
// and `x-mock-scenario: empty` empties every list (see e2e/ui-audit.spec.ts).

const T = '2026-12-12T13:10:00Z'
const LONG = 'production-eu-central-analytics-replica-with-a-very-long-name'

const pool = (name) => ({ metadata: { name, namespace: 'rook-ceph' }, spec: { failureDomain: 'host', replicated: { size: 3 } }, status: { phase: 'Ready' } })

const DATA = {
  '/api/users': [
    { id: 'u-demo', username: 'demo', role: 'admin', enabled: true, created: T, last_login: T },
    { id: 'u-2', username: 'operator', role: 'user', enabled: true, created: T, last_login: null },
    { id: 'u-3', username: 'auditor', role: 'viewer', enabled: false, created: T, last_login: T },
  ],
  '/api/webhooks': [{ id: 'wh-1', name: 'slack-notifier', url: 'https://hooks.example.com/services/T000/B000/zorvia', events: ['vm.created', 'vm.failed', 'backup.failed'], enabled: true, retry_count: 3, retry_delay_secs: 5, timeout_secs: 10, created_at: T, last_triggered: T, delivery_count: 120, failure_count: 2, success_rate: 98.3 }],
  '/api/alerts': [{ id: 'al-1', rule_id: 'r-1', rule_name: 'High CPU', severity: 'critical', state: 'Firing', message: 'CPU above 90% on db-primary for 5 minutes', labels: { vm: 'db-primary' }, started_at: T }],
  '/api/alerts/rules': [{ id: 'r-1', name: 'High CPU', description: 'CPU above 90%', severity: 'warning', condition: { type: 'metric_threshold' }, enabled: true, created_at: T }],
  '/api/backups': [{ id: 'bk-1', vm_name: 'db-primary', backup_type: 'full', size_bytes: 21474836480, compressed: true, created: T, status: 'completed', storage_location: 'snapshot/db-primary-nightly', retention_days: 14, expires_at: T }],
  '/api/backups/policies': [{ id: 'p-1', name: 'nightly', vm_names: ['db-primary'], schedule_type: 'daily', backup_type: 'full', retention_days: 7, enabled: true, last_run: T, next_run: T }],
  '/api/snapshots': [{ id: 's-1', vm_name: 'web-01', name: 'before-upgrade', description: 'Taken before the kernel upgrade', snapshot_type: 'Disk', parent_id: null, size_bytes: 5368709120, created: T }],
  '/api/schedules/power': [{ name: 'night-stop', vm_name: 'dev-sandbox', action: 'stop', schedule_type: 'daily', enabled: true, last_run: T, next_run: T }],
  '/api/quotas': [{ name: 'team-a-limits', namespace: 'default', hard: { 'requests.cpu': '16', 'requests.memory': '32Gi', pods: '50' }, used: { 'requests.cpu': '12', 'requests.memory': '20Gi', pods: '14' }, created: T }],
  '/api/warm-pools': [{ name: 'ubuntu-pool', template: 'ubuntu-24.04', size: 3, ready_count: 2, members: [{ vm_name: 'ubuntu-pool-0', status: 'ready', created_at: T }, { vm_name: 'ubuntu-pool-1', status: 'provisioning', created_at: T }] }],
  '/api/network-policies': [{ name: 'allow-web', vm_name: 'web-01', ingress: [{ cidr: '198.51.100.0/24', protocol: 'TCP', port: '443' }], egress: [], created: T }],
  '/api/zones': [{ zone: 'eu-central-1a', node_count: 3, allocatable_cpu: 96, allocatable_memory_gib: 384, vm_count: 9 }],
  '/api/storage/volumes': [{ name: 'web-01-root', status: 'Bound', capacity: '40Gi', storage_class: 'ceph-block', access_modes: ['ReadWriteOnce'], attached_vms: ['web-01'], created: T }],
  '/api/services/map': [{ vm_name: 'web-01', service_name: 'web-01-ssh', guest_port: 22, host_port: 22, node_port: 30022, protocol: 'TCP', expose_host: '192.0.2.10', cluster_ip: '10.43.0.12' }],
  '/api/analytics/top-vms': [{ vm_name: 'db-primary', cpu_usage: 81.5, memory_usage: 68719476736, disk_usage: 4200000, source: 'prometheus' }, { vm_name: 'api-prod', cpu_usage: 42, memory_usage: 8589934592, disk_usage: 120000, source: 'prometheus' }],
  '/api/audit/logs': [{ id: 'a-1', timestamp: T, user: 'demo', action: 'vm.stop', resource_type: 'vm', resource_name: 'web-01', status: 'success', ip_address: '192.0.2.200' }],
  '/api/optimization/recommendations': { recommendations: [{ id: 'o-1', vm_name: 'ml-gpu-01', recommendation_type: 'RightSize', priority: 'High', potential_savings: 120.5, savings_percent: 35, description: 'Average CPU use is below 10%.', action_items: ['Reduce vCPUs from 32 to 16'], impact: 'Low', generated_at: T }], cost_basis: { cpu_per_core_hour: 0.03, memory_per_gb_hour: 0.004, note: 'List prices, not billing data.' } },
  '/api/placement/rebalance': [{ workload: 'db-replica', namespace: 'default', from_node: 'node-01', to_node: 'node-03', expected_improvement: 0.18, reason: 'node-01 is much busier than the cluster average' }],
  '/api/capacity/overview': { node_count: 3, vm_count: 14, total_cpu: 96, total_memory_gib: 384, used_cpu: 61, used_memory_gib: 250, free_cpu: 35, free_memory_gib: 134, nodes: [{ name: 'node-01', allocatable_cpu: 32, allocatable_memory_gib: 128, used_cpu: 24, used_memory_gib: 96, vm_count: 6, unschedulable: false }, { name: 'node-02', allocatable_cpu: 32, allocatable_memory_gib: 128, used_cpu: 20, used_memory_gib: 80, vm_count: 5, unschedulable: true }] },
  '/api/system/security': { risk_score: 72, alerts: [{ severity: 'warning', message: 'RDP exposed on a NodePort', source: 'services', timestamp: T }], failed_logins: [{ timestamp: T, user: 'admin' }], listening_ports: [{ port: 30022, protocol: 'TCP', service_name: 'web-01-ssh', vm_name: 'web-01' }] },
  '/api/system/compliance': { score: 67, total: 3, passed: 1, warnings: 1, failed: 1, categories: ['Access', 'Encryption'], last_scan: T, checks: [{ id: 'c-1', category: 'Access', name: 'Every VM has an owner tag', status: 'pass', description: 'All VMs are tagged.' }, { id: 'c-2', category: 'Access', name: 'SSH is not exposed to the world', status: 'warning', description: '1 VM exposes SSH.', remediation: 'Remove the NodePort.' }, { id: 'c-3', category: 'Encryption', name: 'Volumes are encrypted', status: 'fail', description: 'No key provider is configured.' }] },
  '/api/storage/rook/cluster': { state: 'Healthy', phase: 'Ready', ceph_health: 'HEALTH_OK' },
  '/api/storage/rook/pools': [pool('replicapool')],
  '/api/storage/rook/filesystems': [pool('cephfs')],
  '/api/storage/rook/objectstores': [pool('my-store')],
  '/api/features': { console_pages: {} },
  '/api/capabilities': Object.fromEntries(['vm_driver', 'storage', 'network_security', 'vm_dataplane', 'auth', 'events'].map((k) => [k, { phase: 'live' }])),
  '/api/atlas/status': { enabled: false, connected: false },
  '/api/kryton/status': { enabled: false, connected: false },
  '/api/images/upload-config': { max_bytes: 21474836480, default_max_bytes: 21474836480 },
  '/api/images/downloads': [],
  '/api/operations': { operations: [] },
  '/api/vm-imports': { imports: [{ operation_id: 'op-1', wave_id: 'w-1', source_vm: 'Legacy CRM (Windows Server 2019)', target_vm_name: 'legacy-crm-import', namespace: 'default', state: 'failed', phase: 'convert', progress: 40, error: 'vCenter refused the credentials in Secret vcenter-creds', created: T, completed: null }] },
  '/api/migrations/readiness': { checks: [{ check_name: 'Target capacity', check_type: 'Resource', status: 'Passed', severity: 'Required', message: 'node-02 has room for every VM.' }, { check_name: 'Shared storage', check_type: 'Storage', status: 'Warning', severity: 'Recommended', message: 'One disk is node-local.' }, { check_name: 'CPU model', check_type: 'Compatibility', status: 'Failed', severity: 'Required', message: 'host-passthrough cannot migrate between these nodes.' }] },
  '/api/apps': { apps: ['nginx', 'postgres'].map((template, i) => ({ name: `${template}-demo`, namespace: 'default', template, kind: i ? 'StatefulSet' : 'Deployment', image: `registry.example.com/library/${template}:1.27.3-alpine`, replicas: 2, ready: i ? 1 : 2, max_replicas: 5, port: i ? 5432 : 80, env: [], secret_name: null, service_type: 'NodePort', cluster_ip: '10.43.0.20', node_port: 30080 + i, volume_size: i ? '10Gi' : null, created: T, expires_at: null, removing: false, undo: null })) },
  '/api/apps/capabilities': { manage: true },
  '/api/autoscaler/status': { success: true, data: { experimental: true, enabled: true, disabled_reason: null, status: { running: true, mode: 'recommend_only', interval_secs: 60, leader: true, last_tick: T }, targets: [{ id: 't-1', kind: 'vm_pool', namespace: 'default', name: 'web-pool', load_metric: 'cpu', min: 2, max: 8, step: 1, scale_up_threshold: 75, scale_down_threshold: 25, required_samples: 3, cooldown_secs: 300, up_streak: 1, down_streak: 0, last_action: T }] } },
  '/api/autoscaler/decisions': { success: true, data: { experimental: true, enabled: true, disabled_reason: null, decisions: [{ seq: 1, timestamp: T, target: 'web-pool', metric: 'cpu', load_percent: 81, source: 'prometheus', decision: 'scale_up', outcome: 'recommended', from: 2, to: 3, reason: 'Load above the threshold for 3 samples', count: 1 }] } },
  '/api/certificates/status': { feature: 'certificates', maturity: 'experimental', alert_thresholds_days: [30, 7, 1], check_interval_secs: 3600, scheduler_leader: true, last_check: T, last_certificates: 1, last_alerts: 1, last_error: null, watched_files: [] },
  '/api/certificates/inventory': { generated_at: T, summary: { total: 1, expired: 0, expiring_30d: 1, self_signed: 1, weak: 0 }, skipped: [], certificates: [{ source: 'tls-secret', namespace: 'zorvia-system', name: 'zorvia-tls', key: 'tls.crt', role: 'leaf', index: 0, subject: 'CN=zorvia.example.com', issuer: 'CN=zorvia.example.com', sans: ['zorvia.example.com'], not_before: T, not_after: T, days_remaining: 12, expired: false, not_yet_valid: false, key_type: 'RSA', key_bits: 2048, curve: null, signature_algorithm: 'SHA256-RSA', self_signed: true, fingerprint_sha256: 'ab'.repeat(32), weak: [], flags: ['self-signed'] }] },
  '/api/certificates/alerts': { alerts: [{ id: 'c-1', message: 'zorvia-tls expires in 12 days', notification_type: 'Warning', created_at: T }] },
  '/api/certificates/cert-manager': { installed: true, certificates: [{ namespace: 'zorvia-system', name: 'zorvia-tls', secret_name: 'zorvia-tls', ready: 'True', ready_reason: null, ready_message: null, issuing: false, not_after: T, renewal_time: T, issuer: 'ClusterIssuer/letsencrypt', dns_names: ['zorvia.example.com'] }] },
  '/api/enterprise/dr/pairs': { success: true, data: [{ name: 'db-primary-dr', vm: 'db-primary', namespace: 'default', dr_vm: 'db-primary-dr', dr_namespace: 'zorvia-dr', phase: 'Protected', enabled: true, health: 'healthy', rpo_seconds: 3600, lag_seconds: 600, rpo_met: true, last_success: T, last_attempt: T, next_due: T, in_flight_op: null, last_error: null, consecutive_failures: 0, rto_target_seconds: 3600, rto_measured_seconds: null, rto_met: null }] },
  '/api/enterprise/fleet': { success: true, data: { observed_at: T, totals: { configured_clusters: 1, complete_clusters: 1, partial: false, observed_vms: 1, observed_nodes: 3 }, clusters: [{ name: 'edge-berlin', namespaces: ['default'], environment: 'production', region: 'eu-central', observed_at: T, health: 'healthy', node_count: 3, ready_nodes: 3, vm_count: 1, ready_vms: 1, vms: [{ namespace: 'default', name: 'web-01', status: 'Running', ready: true }], issues: [] }] } },
  '/api/volume-encryption/status': { feature: 'volume-encryption', maturity: 'experimental', provider: 'file', ready: true },
  '/api/addons': { enabled: true, addons: [{ id: 'netra', name: 'Netra', description: 'Network visibility for the cluster.', version: '0.35.0', namespace: 'netra-system', creates: ['Deployment netra', 'Service netra'], warnings: ['Runs a privileged DaemonSet.'], after_install: 'Open Netra from its Service.', on_uninstall: 'CRDs and namespaces are kept.', state: 'not_installed', ready: false, components: [], detail: null }] },
}

// Per-VM and system detail, used by the tabs of the VM page. `*` stands for the VM name.
Object.assign(DATA, {
  '/api/vms/*/boot': { boot_order: ['hd', 'cdrom'], firmware: 'uefi', secure_boot: true },
  '/api/vms/*/display': { type: 'vnc', listen_address: '0.0.0.0', port: 5900, keymap: 'en-us' },
  '/api/vms/*/cpu-model': { model: 'host', mode: 'host-passthrough', features_add: [], features_remove: [] },
  '/api/vms/*/watchdog': { model: 'i6300esb', action: 'reset' },
  '/api/vms/*/serials': [{ type: 'pty' }],
  '/api/vms/*/firmware/status': { firmware_type: 'UEFI', code_path: '/usr/share/OVMF/OVMF_CODE.fd', vars_path: '/var/lib/zorvia/vars.fd', secure_boot_enabled: true, tpm_enabled: true, tpm_version: '2.0' },
  '/api/vms/*/cpu/affinity': [0, 1, 2, 3],
  '/api/vms/*/interfaces': [{ name: 'default', network: null, model: 'virtio', network_type: 'pod', mac_address: '02:00:00:00:00:01', ip_address: '192.0.2.20', ip_addresses: ['192.0.2.20'], interface_name: 'eth0' }],
  '/api/vms/*/disks': [{ name: 'root', boot_order: 1, device_type: 'disk', bus: 'virtio', source: 'dataVolume', size: '40Gi', resizable: true }],
  '/api/vms/*/guest/agent': { vm_name: 'web-01', agent: 'zyvor', version: { version: '1.4.1', protocol: '1' }, health: { status: 'ok' }, snapshot_readiness: { agent: 'zyvor', hooks_ok: true, hooks: [], quiesce_supported: true, consistency: 'filesystem' } },
  '/api/vms/*/guest/inventory/packages': { vm_name: 'web-01', kind: 'packages', inventory: { count: 2, packages: [{ name: 'openssh-server', version: '1:9.6p1' }, { name: 'nginx', version: '1.27.3' }] } },
  '/api/system/cpu-models': [{ name: 'host', vendor: 'x86', features: [] }],
  '/api/system/cpu/topology': { total_cpus: 8, sockets: 1, cores_per_socket: 4, threads_per_core: 2, cpus: [], online_cpus: [0, 1, 2, 3, 4, 5, 6, 7], offline_cpus: [] },
  '/api/system/numa/topology': { nodes: [{ id: 0, cpus: [0, 1, 2, 3, 4, 5, 6, 7], memory_total_mb: 65536, memory_free_mb: 32768, hugepages_2mb_total: 0, hugepages_2mb_free: 0, hugepages_1gb_total: 0, hugepages_1gb_free: 0 }], distances: [[10]] },
  '/api/network/hotplug-readiness': { ready: false, kubevirt: { found: true, version: '1.4.0', gate_enabled: false }, multus: { installed: null }, steps: [{ id: 'gate', title: 'Enable the hotplug feature gate', done: false, action: 'enable-gate' }, { id: 'multus', title: 'Install Multus', done: false, command: 'kubectl apply -f https://raw.githubusercontent.com/k8snetworkplumbingwg/multus-cni/master/deployments/multus-daemonset-thick.yml' }] },
})

const NAME_KEYS = ['name', 'vm_name', 'username', 'rule_name', 'source_vm', 'target_vm_name', 'zone', 'workload', 'service_name', 'check_name', 'resource_name']

/** A dozen copies of the first rows with very long names, or nothing at all. */
function reshape(value, scenario) {
  if (Array.isArray(value)) {
    if (scenario === 'empty') return []
    if (!value.length || typeof value[0] !== 'object' || value[0].check_name) return value
    const extra = Array.from({ length: 12 }, (_, i) => {
      const row = structuredClone(value[i % value.length])
      for (const k of NAME_KEYS) if (typeof row[k] === 'string') row[k] = `${LONG}-${i + 1}`
      if (row.metadata?.name) row.metadata.name = `${LONG}-${i + 1}`
      if (row.id) row.id = `${row.id}-${i}`
      return row
    })
    return [...value, ...extra]
  }
  if (value && typeof value === 'object') {
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, Array.isArray(v) && ['console_pages', 'categories', 'storage_classes'].includes(k) ? v : reshape(v, scenario)]))
  }
  return value
}

export function withScenario(data, scenario) {
  return scenario === 'full' || scenario === 'empty' ? reshape(data, scenario) : data
}

export function fixture(path) {
  return DATA[path] ?? DATA[path.replace(/^\/api\/vms\/[^/]+\//, '/api/vms/*/')]
}
