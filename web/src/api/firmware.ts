// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiGet, apiPostVoid, apiDelete } from './client'
import { API_BASE_URL } from './config'
import { vmApi, type VMKey } from '../utils/vmRef'

export interface FirmwareStatus {
  firmware_type: string
  code_path: string
  vars_path: string
  secure_boot_enabled: boolean
  tpm_enabled: boolean
  tpm_version: string | null
}

export interface EnableUefiRequest {
  secure_boot: boolean
  tpm_version?: 'V1_2' | 'V2_0'
}

export interface FirmwareCapabilities {
  ovmf_available: boolean
  secureboot_available: boolean
  tpm_available: boolean
}

// Get firmware status for a VM
export async function getFirmwareStatus(vmName: VMKey): Promise<FirmwareStatus> {
  return apiGet<FirmwareStatus>(vmApi(API_BASE_URL, vmName, '/firmware/status'))
}

// Enable UEFI firmware for a VM
export async function enableUefi(vmName: VMKey, request: EnableUefiRequest): Promise<void> {
  return apiPostVoid(vmApi(API_BASE_URL, vmName, '/firmware/uefi'), request)
}

// Enable Secure Boot for a VM
export async function enableSecureBoot(vmName: VMKey): Promise<void> {
  return apiPostVoid(vmApi(API_BASE_URL, vmName, '/firmware/secureboot'))
}

// Disable Secure Boot for a VM
export async function disableSecureBoot(vmName: VMKey): Promise<void> {
  return apiDelete(vmApi(API_BASE_URL, vmName, '/firmware/secureboot'))
}

// Reset NVRAM to defaults
export async function resetNvram(vmName: VMKey): Promise<void> {
  return apiPostVoid(vmApi(API_BASE_URL, vmName, '/firmware/reset'))
}

// Get system firmware capabilities
export async function getFirmwareCapabilities(): Promise<FirmwareCapabilities> {
  return apiGet<FirmwareCapabilities>(`${API_BASE_URL}/system/firmware/capabilities`)
}
