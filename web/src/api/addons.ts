// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiDelete, apiGet, apiPost } from './client'

export type AddonState = 'not_installed' | 'installed' | 'partial' | 'conflict' | 'unknown'

export interface Addon {
  id: string
  name: string
  description: string
  version: string
  namespace: string
  creates: string[]
  warnings: string[]
  after_install: string
  on_uninstall: string
  state: AddonState
  ready: boolean
  components: { kind: string; name: string; ready: number; desired: number }[]
  detail: string | null
}

export interface AddonList {
  enabled: boolean
  addons: Addon[]
}

export function listAddons(): Promise<AddonList> {
  return apiGet('/api/v1/addons')
}

export function installAddon(id: string): Promise<unknown> {
  return apiPost(`/api/v1/addons/${encodeURIComponent(id)}/install`)
}

export function uninstallAddon(id: string): Promise<void> {
  return apiDelete(`/api/v1/addons/${encodeURIComponent(id)}`)
}
