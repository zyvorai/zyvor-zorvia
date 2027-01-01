// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiGet, apiPost } from './client'
import { API_BASE_URL } from './config'
import { vmApi, type VMKey } from '../utils/vmRef'

export interface VmInterface {
  name: string
  network: string | null
  model: string | null
  network_type: 'pod' | 'multus'
  mac_address: string | null
  ip_address: string | null
  ip_addresses: string[]
  interface_name: string | null
}

export async function listInterfaces(vmName: VMKey): Promise<VmInterface[]> {
  return apiGet<VmInterface[]>(vmApi(API_BASE_URL, vmName, '/interfaces'))
}

export interface VmDisk {
  name: string
  boot_order: number | null
  device_type: 'disk' | 'cdrom' | 'lun'
  bus: string | null
  source: 'pvc' | 'dataVolume' | 'containerDisk' | 'blank' | 'cloudInit' | 'unknown'
  size: string | null
  resizable: boolean
}

export async function listDisks(vmName: VMKey): Promise<VmDisk[]> {
  return apiGet<VmDisk[]>(vmApi(API_BASE_URL, vmName, '/disks'))
}

export interface ResizeDiskResponse {
  disk: string
  size?: string
}

export async function resizeDisk(vmName: VMKey, diskName: string, size: string): Promise<ResizeDiskResponse> {
  return apiPost<ResizeDiskResponse>(
    vmApi(API_BASE_URL, vmName, `/disks/${encodeURIComponent(diskName)}/resize`),
    { size },
  )
}
