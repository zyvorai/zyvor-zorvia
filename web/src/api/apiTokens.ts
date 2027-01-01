// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiDelete, apiGet, apiPost, apiPostVoid } from './client'
import type { UserRole } from './users'

export interface ApiToken {
  id: string
  name: string
  role: string
  expires_at?: string | null
  created_by?: string | null
  created: string
  last_used?: string | null
  revoked: boolean
  namespaces?: string[] | null
}

export interface CreateApiToken {
  name: string
  role: UserRole
  expires_at?: string
  namespaces?: string[]
}

const BASE = '/api/v1/api-tokens'

export const listApiTokens = () => apiGet<ApiToken[]>(BASE)
/** The reply carries the token itself, once. */
export const createApiToken = (req: CreateApiToken) => apiPost<ApiToken & { token: string }>(BASE, req)
export const revokeApiToken = (id: string) => apiPostVoid(`${BASE}/${encodeURIComponent(id)}`)
export const deleteApiToken = (id: string) => apiDelete(`${BASE}/${encodeURIComponent(id)}`)
