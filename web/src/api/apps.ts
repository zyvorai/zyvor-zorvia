// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiDelete, apiGet, apiPost, apiPut } from './client'
import type { PodSummary } from './pods'

export type AppTemplate = 'nginx' | 'redis' | 'postgres' | 'custom'
export type ExposeType = 'ClusterIP' | 'NodePort'
export type VolumeChoice = 'keep' | 'delete'

export interface EnvEntry {
  name: string
  value: string
}

export interface AppSummary {
  name: string
  namespace: string
  template: AppTemplate
  kind: 'Deployment' | 'StatefulSet'
  image: string
  replicas: number
  ready: number
  max_replicas: number
  port: number | null
  env: EnvEntry[]
  secret_name: string | null
  service_type: string | null
  cluster_ip: string | null
  node_port: number | null
  volume_size: string | null
  created: string | null
  /** When the app removes itself; null means never. */
  expires_at: string | null
  removing: boolean
  undo: UndoInfo | null
}

export interface UndoInfo {
  id: string
  action: 'scale' | 'stop' | 'start' | 'edit'
  restores: string[]
  keeps: string[]
}

export interface CreateApp {
  name: string
  namespace: string
  template: AppTemplate
  image?: string
  port?: number
  env: EnvEntry[]
  replicas: number
  volume_gb: number
  mount_path?: string
  keep_hours?: number
}

export interface AppEvent {
  type: string
  reason: string
  message: string
  count: number
  object: string
  last_seen: string | null
}

const appPath = (namespace: string, name: string) =>
  `/api/v1/apps/${encodeURIComponent(namespace)}/${encodeURIComponent(name)}`
const nsQuery = (namespace?: string) => (namespace ? `?namespace=${encodeURIComponent(namespace)}` : '')

export async function listApps(namespace?: string): Promise<AppSummary[]> {
  const res = await apiGet<{ apps: AppSummary[] }>(`/api/v1/apps${nsQuery(namespace)}`)
  return res.apps ?? []
}

export function appCapabilities(namespace?: string): Promise<{ manage: boolean }> {
  return apiGet(`/api/v1/apps/capabilities${nsQuery(namespace)}`)
}

export function createApp(req: CreateApp): Promise<{ secret: string | null; reused_volume: boolean }> {
  return apiPost('/api/v1/apps', req)
}

export async function appPods(namespace: string, name: string): Promise<PodSummary[]> {
  const res = await apiGet<{ pods: PodSummary[] }>(`${appPath(namespace, name)}/pods`)
  return res.pods ?? []
}

export async function appEvents(namespace: string, name: string): Promise<AppEvent[]> {
  const res = await apiGet<{ events: AppEvent[] }>(`${appPath(namespace, name)}/events`)
  return res.events ?? []
}

export function scaleApp(namespace: string, name: string, replicas: number): Promise<unknown> {
  return apiPost(`${appPath(namespace, name)}/scale`, { replicas })
}

export function appAction(namespace: string, name: string, action: 'stop' | 'start' | 'restart'): Promise<unknown> {
  return apiPost(`${appPath(namespace, name)}/${action}`)
}

export function editApp(namespace: string, name: string, change: { image?: string; env?: EnvEntry[] }): Promise<unknown> {
  return apiPut(appPath(namespace, name), change)
}

export function exposeApp(namespace: string, name: string, type: ExposeType): Promise<{ node_port: number | null }> {
  return apiPost(`${appPath(namespace, name)}/expose`, { type })
}

export function undoApp(namespace: string, name: string, id: string): Promise<unknown> {
  return apiPost(`${appPath(namespace, name)}/undo`, { id })
}

/** `null` keeps the app forever; a number adds that many hours. */
export function setAppExpiry(namespace: string, name: string, hours: number | null): Promise<unknown> {
  return apiPost(`${appPath(namespace, name)}/expiry`, { hours })
}

export function deleteApp(namespace: string, name: string, volumes: VolumeChoice): Promise<void> {
  return apiDelete(`${appPath(namespace, name)}?volumes=${volumes}`)
}
