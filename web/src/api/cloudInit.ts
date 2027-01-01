// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiPostVoid } from './client'
import { API_BASE_URL } from './config'
import { vmApi, type VMKey } from '../utils/vmRef'

export interface CloudInitConfig {
  instance_id: string
  hostname: string
  user_data?: string | null
  meta_data?: Record<string, unknown> | null
  network_config?: Record<string, unknown> | null
}

export async function configureCloudInit(vmName: VMKey, config: CloudInitConfig): Promise<void> {
  return apiPostVoid(vmApi(API_BASE_URL, vmName, '/cloud-init'), config)
}
