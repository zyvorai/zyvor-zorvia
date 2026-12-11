// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiGet } from './client'
import { asList } from '../utils/asList'

/** Mirrors src/api/http_server/web/capacity_handlers.rs -- built from the
 * same real Node/VM data Phase 5's Placement Advisor already computes. */
export interface CapacityNode {
  name: string
  allocatable_cpu: number
  allocatable_memory_gib: number
  used_cpu: number
  used_memory_gib: number
  vm_count: number
  unschedulable: boolean
}

export interface CapacityOverview {
  node_count: number
  vm_count: number
  total_cpu: number
  total_memory_gib: number
  used_cpu: number
  used_memory_gib: number
  free_cpu: number
  free_memory_gib: number
  nodes: CapacityNode[]
}

export interface CapacityFit {
  requested_cpu: number
  requested_memory_gib: number
  estimated_additional_vms: number
}

const API_BASE = '/api'

export async function getCapacityOverview(): Promise<CapacityOverview> {
  const raw = await apiGet<Partial<CapacityOverview> | null>(`${API_BASE}/capacity/overview`)
  const o: Partial<CapacityOverview> = raw && !Array.isArray(raw) ? raw : {}
  const num = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) ? v : 0)
  const nodes = asList<Partial<CapacityNode>>(o.nodes, 'nodes').map((n) => ({
    name: n.name ?? '',
    allocatable_cpu: num(n.allocatable_cpu),
    allocatable_memory_gib: num(n.allocatable_memory_gib),
    used_cpu: num(n.used_cpu),
    used_memory_gib: num(n.used_memory_gib),
    vm_count: num(n.vm_count),
    unschedulable: !!n.unschedulable,
  }))
  return {
    node_count: num(o.node_count),
    vm_count: num(o.vm_count),
    total_cpu: num(o.total_cpu),
    total_memory_gib: num(o.total_memory_gib),
    used_cpu: num(o.used_cpu),
    used_memory_gib: num(o.used_memory_gib),
    free_cpu: num(o.free_cpu),
    free_memory_gib: num(o.free_memory_gib),
    nodes,
  }
}

export async function getCapacityFit(cpu: number, memoryGib: number): Promise<CapacityFit> {
  const raw = await apiGet<Partial<CapacityFit> | null>(`${API_BASE}/capacity/fit?cpu=${cpu}&memory_gib=${memoryGib}`)
  return {
    requested_cpu: raw?.requested_cpu ?? cpu,
    requested_memory_gib: raw?.requested_memory_gib ?? memoryGib,
    estimated_additional_vms: raw?.estimated_additional_vms ?? 0,
  }
}
