// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiGet, apiPost, apiPostVoid, apiDelete, apiFetch } from './client'
import { API_BASE_URL } from './config'
import { formatHttpErrorBody } from '../utils/apiError'
import { parseJsonResponse } from '../utils/parseJsonResponse'
import { vmApi, type VMKey } from '../utils/vmRef'

export interface VMSnapshot {
  id: string
  vm_name: string
  /** Set by the all-VMs list; `local` is false outside the server's own namespace. */
  namespace?: string
  local?: boolean
  name: string
  description: string | null
  snapshot_type: 'Disk' | 'Full'
  parent_id: string | null
  size_bytes: number
  created: string
  /** Set when the source VM has no PVC/DataVolume-backed disks, so this
   * snapshot captured only VM configuration -- nothing to restore from disk. */
  warning?: string | null
}

export interface CreateSnapshotRequest {
  name: string
  description?: string
  snapshot_type?: 'Disk' | 'Full'
}

export async function listSnapshots(vmName: VMKey): Promise<VMSnapshot[]> {
  return apiGet<VMSnapshot[]>(vmApi(API_BASE_URL, vmName, '/snapshots'))
}

/** Every VM's snapshots that the caller may see, in one request. */
export async function listAllSnapshots(): Promise<VMSnapshot[]> {
  return apiGet<VMSnapshot[]>(`${API_BASE_URL}/snapshots`)
}

export async function createSnapshot(vmName: VMKey, req: CreateSnapshotRequest): Promise<VMSnapshot> {
  return apiPost<VMSnapshot>(vmApi(API_BASE_URL, vmName, '/snapshots'), req)
}

/**
 * Create a snapshot, retrying briefly on 409 (QMP not ready yet after start).
 * Full snapshots can take minutes — callers should show progress messaging.
 */
export async function createSnapshotWithRetry(
  vmName: VMKey,
  req: CreateSnapshotRequest,
  opts?: { retries?: number; delayMs?: number; onRetry?: (attempt: number, message: string) => void },
): Promise<VMSnapshot> {
  const retries = opts?.retries ?? 5
  const delayMs = opts?.delayMs ?? 2000
  let lastErr: Error | null = null

  for (let attempt = 0; attempt <= retries; attempt++) {
    const res = await apiFetch(vmApi(API_BASE_URL, vmName, '/snapshots'), {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(req),
    })
    if (res.ok) {
      return parseJsonResponse<VMSnapshot>(res)
    }
    const body = await res.text().catch(() => '')
    const msg = formatHttpErrorBody(res.status, res.statusText, body)
    lastErr = new Error(msg)
    const retryable =
      res.status === 409 ||
      /could not reach the VM monitor|QMP control socket isn't available/i.test(msg)
    if (!retryable || attempt === retries) {
      throw lastErr
    }
    opts?.onRetry?.(attempt + 1, msg)
    await new Promise((r) => setTimeout(r, delayMs))
  }
  throw lastErr ?? new Error('Failed to create snapshot')
}

export async function getSnapshot(vmName: VMKey, id: string): Promise<VMSnapshot> {
  return apiGet<VMSnapshot>(vmApi(API_BASE_URL, vmName, `/snapshots/${id}`))
}

export async function deleteSnapshot(vmName: VMKey, id: string): Promise<void> {
  return apiDelete(vmApi(API_BASE_URL, vmName, `/snapshots/${id}`))
}

export async function revertSnapshot(vmName: VMKey, id: string): Promise<void> {
  return apiPostVoid(vmApi(API_BASE_URL, vmName, `/snapshots/${id}/revert`))
}

// ─── Scheduled snapshots ────────────────────────────────────────────────────────

export type SnapshotScheduleFrequency = 'hourly' | 'daily' | 'weekly' | 'monthly'

export interface SnapshotSchedule {
  id: string
  name: string
  /** Empty means every VM in the namespace. */
  vm_names: string[]
  schedule_type: SnapshotScheduleFrequency | 'cron'
  /** Readable timing such as "daily at 02:00 UTC"; absent on servers older than this field. */
  schedule_text?: string
  retention: {
    max_snapshots: number | null
    max_age_days: number | null
    keep_last_n: number | null
  }
  enabled: boolean
  last_run: string | null
  next_run: string | null
  /** Per-VM failures from the most recent run; null after a clean run. */
  last_error: string | null
}

export interface CreateSnapshotScheduleRequest {
  name: string
  schedule_type: SnapshotScheduleFrequency
  hour?: number
  minute?: number
  weekday?: string
  day_of_month?: number
  vm_names?: string[]
  max_snapshots?: number
  max_age_days?: number
  keep_last_n?: number
  enabled?: boolean
}

export async function listVMSnapshotSchedules(vmName: VMKey): Promise<SnapshotSchedule[]> {
  return apiGet<SnapshotSchedule[]>(vmApi(API_BASE_URL, vmName, '/snapshot-schedules'))
}

export async function createSnapshotSchedule(req: CreateSnapshotScheduleRequest): Promise<SnapshotSchedule> {
  return apiPost<SnapshotSchedule>(`${API_BASE_URL}/snapshot-schedules`, req)
}

export async function deleteSnapshotSchedule(name: string): Promise<void> {
  return apiDelete(`${API_BASE_URL}/snapshot-schedules/${name}`)
}

export async function setSnapshotScheduleEnabled(name: string, enabled: boolean): Promise<void> {
  return apiPostVoid(`${API_BASE_URL}/snapshot-schedules/${name}/${enabled ? 'enable' : 'disable'}`)
}
