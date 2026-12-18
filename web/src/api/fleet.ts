// Copyright 2026 Zyvor AI Labs · SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
import { featureJson } from './experimental'
import { asList } from '../utils/asList'

export interface FleetVm {
  namespace: string
  name: string
  status: string
  ready: boolean | null
}
export interface FleetCluster {
  name: string
  namespaces: string[]
  environment: string
  region: string
  observed_at: string
  health: 'healthy' | 'degraded' | 'unknown'
  node_count: number | null
  ready_nodes: number | null
  vm_count: number | null
  ready_vms: number | null
  vms: FleetVm[] | null
  issues: string[]
}
export interface FleetSnapshot {
  observed_at: string
  clusters: FleetCluster[]
  totals: {
    configured_clusters: number
    complete_clusters: number
    partial: boolean
    observed_vms: number
    observed_nodes: number
  }
}
export async function getFleet(): Promise<FleetSnapshot> {
  const response = await featureJson<{ success: boolean; data?: Partial<FleetSnapshot> | null } | null>('/api/v1/enterprise/fleet')
  const raw = response && !Array.isArray(response) && response.data && !Array.isArray(response.data) ? response.data : {}
  const clusters = asList<Partial<FleetCluster>>(raw.clusters, 'clusters').map((c) => ({
    ...c,
    name: c.name ?? '',
    namespaces: Array.isArray(c.namespaces) ? c.namespaces : [],
    environment: c.environment ?? '',
    region: c.region ?? '',
    observed_at: c.observed_at ?? '',
    health: c.health ?? 'unknown',
    node_count: c.node_count ?? null,
    ready_nodes: c.ready_nodes ?? null,
    vm_count: c.vm_count ?? null,
    ready_vms: c.ready_vms ?? null,
    vms: Array.isArray(c.vms) ? c.vms : null,
    issues: Array.isArray(c.issues) ? c.issues : [],
  })) as FleetCluster[]
  return {
    observed_at: raw.observed_at ?? '',
    clusters,
    totals: {
      configured_clusters: raw.totals?.configured_clusters ?? clusters.length,
      complete_clusters: raw.totals?.complete_clusters ?? 0,
      partial: raw.totals?.partial ?? false,
      observed_vms: raw.totals?.observed_vms ?? 0,
      observed_nodes: raw.totals?.observed_nodes ?? 0,
    },
  }
}
