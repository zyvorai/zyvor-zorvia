// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiGet, apiPost, getToken } from './client'
import { API_BASE_URL } from './config'

/** One role/content pair sent to the server. */
export interface AssistantMessage {
  role: 'user' | 'assistant'
  content: string
}

/** One tool call the assistant made, as shown in the trace. */
export interface AssistantStep {
  tool: string
  arguments: Record<string, unknown>
  ok: boolean
  /** Already truncated by the server. */
  result: string
}

/** A change the assistant wants to make. Nothing has run: the user must confirm. */
export interface PendingApproval {
  tool: string
  arguments: Record<string, unknown>
  plan: Record<string, unknown>
  approval_token: string
  expires_at_unix: number
}

export interface AssistantStatus {
  enabled: boolean
  model: string
}

export type AssistantChatResponse =
  | { status: 'done' | 'max_turns'; reply: string; steps: AssistantStep[]; turns: number }
  | {
      status: 'needs_approval'
      reply: string
      steps: AssistantStep[]
      turns: number
      pending: PendingApproval
    }

export interface AssistantApproveResponse {
  status: 'done' | 'error'
  ok: boolean
  tool: string
  step: AssistantStep
  result: string
}

const BASE = `${API_BASE_URL}/v1/assistant`

let statusCache: { token: string | null; promise: Promise<AssistantStatus | null> } | null = null

/** Forget the cached status so the next call asks the server again. */
export function resetAssistantStatusCache(): void {
  statusCache = null
}

async function fetchAssistantStatus(): Promise<AssistantStatus | null> {
  try {
    const s = await apiGet<AssistantStatus>(`${BASE}/status`)
    return s && s.enabled === true ? s : null
  } catch {
    // 404 means off (the default); any other failure also hides the panel. Never throw into the UI.
    return null
  }
}

/**
 * Whether the assistant is available. Asked at most once per session: the result (including "off")
 * is cached, and the cache is dropped when the signed-in token changes (sign-in, sign-out, expiry).
 * The server answers 404 when the assistant is off; that and every other failure resolve to null.
 */
export function getAssistantStatus(): Promise<AssistantStatus | null> {
  const token = getToken()
  if (!statusCache || statusCache.token !== token) {
    statusCache = { token, promise: fetchAssistantStatus() }
  }
  return statusCache.promise
}

export function assistantChat(messages: AssistantMessage[]): Promise<AssistantChatResponse> {
  return apiPost<AssistantChatResponse>(`${BASE}/chat`, { messages })
}

/** Run the exact call the user confirmed. Call only from the Confirm button. */
export function assistantApprove(p: Pick<PendingApproval, 'tool' | 'arguments' | 'approval_token'>) {
  return apiPost<AssistantApproveResponse>(`${BASE}/approve`, {
    tool: p.tool,
    arguments: p.arguments,
    approval_token: p.approval_token,
  })
}
