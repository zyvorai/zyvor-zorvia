// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

/**
 * Which VM a call means. Two VMs can share a name in different namespaces, so every per-VM
 * request takes this key and never a bare name; the brand makes the compiler insist on it.
 * `namespace/name`, or just `name` for the server's own namespace (old links). Kubernetes
 * names cannot contain `/`.
 */
export type VMKey = string & { readonly __vmKey: unique symbol }

export interface VMRef {
  name: string
  namespace?: string | null
}

export function vmKey({ name, namespace }: VMRef): VMKey {
  // A name from a hand-typed URL must not be able to smuggle in a namespace.
  const safe = name.replace(/\//g, '%2F')
  return (namespace ? `${namespace}/${safe}` : safe) as VMKey
}

export function parseVmKey(key: VMKey): { name: string; namespace?: string } {
  const slash = key.indexOf('/')
  return slash < 0 ? { name: key } : { namespace: key.slice(0, slash), name: key.slice(slash + 1) }
}

/** `${prefix}/${name}${suffix}` with the VM's namespace and any other parameters as the query. */
function vmUrl(prefix: string, key: VMKey, suffix: string, query: Record<string, string>): string {
  const { name, namespace } = parseVmKey(key)
  const params = new URLSearchParams(query)
  if (namespace) params.set('namespace', namespace)
  const qs = params.toString()
  return `${prefix}/${encodeURIComponent(name)}${suffix}${qs ? `?${qs}` : ''}`
}

/** API URL under one VM, e.g. `vmApi('/api', key, '/start')`. */
export function vmApi(base: string, key: VMKey, suffix = '', query: Record<string, string> = {}): string {
  return vmUrl(`${base}/vms`, key, suffix, query)
}

/** Console route of a VM: `/app/vms/web?namespace=team-a`. */
export function vmPath(vm: VMRef, suffix: '' | '/console' = ''): string {
  return vmUrl('/app/vms', vmKey(vm), suffix, {})
}

/** Path of a console WebSocket (`console`, `vnc` or `ssh`). */
export function vmSocketPath(kind: string, key: VMKey, query: Record<string, string> = {}): string {
  return vmUrl(`/ws/${kind}`, key, '', query)
}

/** False only when the server says the VM lives outside its own namespace. Backups, schedules,
 * alerts and the like work in that namespace alone. */
export function isLocalVM(vm: { local?: boolean }): boolean {
  return vm.local !== false
}

/** `name`, followed by the namespace when the VM is not in the server's own. */
export function vmLabel(vm: VMRef & { local?: boolean }): string {
  return isLocalVM(vm) || !vm.namespace ? vm.name : `${vm.name} (${vm.namespace})`
}

/** ` in namespace 'x'` for confirmations, or nothing when the namespace is unknown. */
export function inNamespace(vm: VMRef): string {
  return vm.namespace ? ` in namespace '${vm.namespace}'` : ''
}

/** Whether a record (audit entry) is about this VM's namespace. An unknown side matches. */
export function sameNamespace(record: { namespace?: string }, vm: { namespace?: string }): boolean {
  return !record.namespace || !vm.namespace || record.namespace === vm.namespace
}
