// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiGet, apiPostVoid, apiDelete } from './client'
import { API_BASE_URL } from './config'
import { vmApi, type VMKey } from '../utils/vmRef'

// USB Passthrough
export interface USBDevice {
  bus: number
  device: number
  vendor_id: string
  product_id: string
  vendor_name: string
  product_name: string
  speed: string
  attached_to?: string
}

export interface USBAttachRequest {
  vendor_id: string
  product_id: string
}

export async function listUSBDevices(): Promise<USBDevice[]> {
  return apiGet<USBDevice[]>(`${API_BASE_URL}/system/usb-devices`)
}

export async function attachUSB(vmName: VMKey, req: USBAttachRequest): Promise<void> {
  return apiPostVoid(vmApi(API_BASE_URL, vmName, '/devices/usb'), req)
}

export async function detachUSB(vmName: VMKey, vendorId: string, productId: string): Promise<void> {
  return apiDelete(vmApi(API_BASE_URL, vmName, `/devices/usb/${vendorId}:${productId}`))
}

// PCI Passthrough
export interface PCIDevice {
  address: string
  vendor_id: string
  device_id: string
  vendor_name: string
  device_name: string
  class_name: string
  iommu_group: number
  driver: string
  numa_node: number
  attached_to?: string
}

export interface PCIAttachRequest {
  address: string
  rombar?: boolean
}

export async function listPCIDevices(): Promise<PCIDevice[]> {
  return apiGet<PCIDevice[]>(`${API_BASE_URL}/system/pci-devices`)
}

export async function attachPCI(vmName: VMKey, req: PCIAttachRequest): Promise<void> {
  return apiPostVoid(vmApi(API_BASE_URL, vmName, '/devices/pci'), req)
}

export async function detachPCI(vmName: VMKey, address: string): Promise<void> {
  return apiDelete(vmApi(API_BASE_URL, vmName, `/devices/pci/${encodeURIComponent(address)}`))
}

// Display/Graphics
export interface DisplayConfig {
  type: 'vnc' | 'spice'
  listen_address: string
  port: number
  tls_port?: number
  password?: string
  keymap?: string
}

export async function getDisplay(vmName: VMKey): Promise<DisplayConfig> {
  return apiGet<DisplayConfig>(vmApi(API_BASE_URL, vmName, '/display'))
}

export async function updateDisplay(vmName: VMKey, config: Partial<DisplayConfig>): Promise<void> {
  return apiPostVoid(vmApi(API_BASE_URL, vmName, '/display'), config)
}

// Boot Configuration
export interface BootConfig {
  boot_order: string[]
  firmware: 'bios' | 'uefi'
  secure_boot: boolean
  kernel?: string
  initrd?: string
  kernel_args?: string
}

export async function getBootConfig(vmName: VMKey): Promise<BootConfig> {
  return apiGet<BootConfig>(vmApi(API_BASE_URL, vmName, '/boot'))
}

export async function updateBootConfig(vmName: VMKey, config: Partial<BootConfig>): Promise<void> {
  return apiPostVoid(vmApi(API_BASE_URL, vmName, '/boot'), config)
}

// CPU Model & Features
export interface CPUModelConfig {
  model: string
  mode: 'custom' | 'host-model' | 'host-passthrough'
  features_add: string[]
  features_remove: string[]
  vendor?: string
}

export interface CPUModel {
  name: string
  vendor: string
  features: string[]
}

export async function listCPUModels(): Promise<CPUModel[]> {
  return apiGet<CPUModel[]>(`${API_BASE_URL}/system/cpu-models`)
}

export async function getCPUConfig(vmName: VMKey): Promise<CPUModelConfig> {
  return apiGet<CPUModelConfig>(vmApi(API_BASE_URL, vmName, '/cpu-model'))
}

export async function updateCPUConfig(vmName: VMKey, config: Partial<CPUModelConfig>): Promise<void> {
  return apiPostVoid(vmApi(API_BASE_URL, vmName, '/cpu-model'), config)
}

// VM Watchdog
export interface WatchdogConfig {
  model: 'i6300esb' | 'ib700'
  action: 'reset' | 'shutdown' | 'poweroff' | 'pause' | 'none'
}

export async function getWatchdog(vmName: VMKey): Promise<WatchdogConfig | null> {
  return apiGet<WatchdogConfig | null>(vmApi(API_BASE_URL, vmName, '/watchdog'))
}

export async function setWatchdog(vmName: VMKey, config: WatchdogConfig): Promise<void> {
  return apiPostVoid(vmApi(API_BASE_URL, vmName, '/watchdog'), config)
}

// VM Serial Console
export interface SerialConfig {
  type: 'pty' | 'unix' | 'tcp'
  path?: string
  source_host?: string
  source_port?: number
}

export async function listSerials(vmName: VMKey): Promise<SerialConfig[]> {
  return apiGet<SerialConfig[]>(vmApi(API_BASE_URL, vmName, '/serials'))
}

export async function addSerial(vmName: VMKey, config: SerialConfig): Promise<void> {
  return apiPostVoid(vmApi(API_BASE_URL, vmName, '/serials'), config)
}
