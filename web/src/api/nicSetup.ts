// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiGet, apiPost } from './client'

export interface ReadinessStep {
  id: string
  title: string
  done: boolean
  /** The cluster would not let Zorvia look (so it is neither done nor known missing). */
  unknown?: boolean
  /** Set when Zorvia can do this step itself. */
  action?: 'enable-gate' | null
  /** Set when an administrator has to run something. */
  command?: string | null
}

export interface HotplugReadiness {
  ready: boolean
  kubevirt: { found: boolean; version?: string | null; gate_enabled: boolean }
  multus: { installed: boolean | null }
  steps: ReadinessStep[]
}

export const getHotplugReadiness = () => apiGet<HotplugReadiness>('/api/v1/network/hotplug-readiness')

export const enableHotplugGate = () =>
  apiPost<{ gate: string; changed: boolean }>('/api/v1/network/hotplug-readiness/enable-gate')
