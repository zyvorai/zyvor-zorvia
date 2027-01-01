// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiGet } from './client'
import { asList } from '../utils/asList'

/** Mirrors src/api/http_server/web/resource_optimizer_handlers.rs, backed
 * by the real crate::cost::optimization::OptimizationEngine fed real VM
 * specs and real usage. `potential_savings` is estimated from allocated
 * CPU/memory at a configurable rate, not real billing data -- see
 * `cost_basis` on the response. */
export interface OptimizationRecommendation {
  id: string
  vm_name: string
  recommendation_type: 'RightSize' | 'Shutdown' | 'Schedule' | string
  priority: 'Low' | 'Medium' | 'High' | 'Critical'
  potential_savings: number
  savings_percent: number
  description: string
  action_items: string[]
  impact: 'Low' | 'Medium' | 'High'
  generated_at: string
}

export interface CostBasis {
  cpu_per_core_hour: number
  memory_per_gb_hour: number
  note: string
}

export interface OptimizationResult {
  recommendations: OptimizationRecommendation[]
  cost_basis: CostBasis
  /** VMs left out because nothing measured their CPU usage. */
  unmeasured_vms: number
  /** VMs measured, but not yet for `min_hours`. */
  collecting_vms: number
  min_hours: number
}

const API_BASE = '/api'

export async function getOptimizationRecommendations(): Promise<OptimizationResult> {
  const raw = await apiGet<Partial<OptimizationResult> | OptimizationRecommendation[] | null>(`${API_BASE}/optimization/recommendations`)
  const obj: Partial<OptimizationResult> = raw && !Array.isArray(raw) ? raw : {}
  const recommendations = asList<Partial<OptimizationRecommendation>>(raw, 'recommendations').map((r) => ({
    ...r,
    id: r.id ?? '',
    vm_name: r.vm_name ?? '',
    recommendation_type: r.recommendation_type ?? '',
    priority: r.priority ?? 'Low',
    potential_savings: r.potential_savings ?? 0,
    savings_percent: r.savings_percent ?? 0,
    description: r.description ?? '',
    action_items: Array.isArray(r.action_items) ? r.action_items : [],
    impact: r.impact ?? 'Low',
    generated_at: r.generated_at ?? '',
  })) as OptimizationRecommendation[]
  return {
    recommendations,
    unmeasured_vms: obj.unmeasured_vms ?? 0,
    collecting_vms: obj.collecting_vms ?? 0,
    min_hours: obj.min_hours ?? 24,
    cost_basis: {
      cpu_per_core_hour: obj.cost_basis?.cpu_per_core_hour ?? 0,
      memory_per_gb_hour: obj.cost_basis?.memory_per_gb_hour ?? 0,
      note: obj.cost_basis?.note ?? '',
    },
  }
}
