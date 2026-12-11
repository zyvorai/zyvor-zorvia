// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { AssistantMessage, AssistantStep, PendingApproval } from '../api/assistant'

export type ApprovalState = 'open' | 'confirming' | 'confirmed' | 'cancelled' | 'failed'

export interface ChatItem {
  id: number
  role: 'user' | 'assistant'
  text: string
  /** Facts the user acted on (a confirmation outcome); sent to the model as assistant text. */
  steps?: AssistantStep[]
  pending?: PendingApproval
  approval?: ApprovalState
  /** Shown as an error bubble; never sent to the model. */
  error?: boolean
}

/** Mirrors the server caps (src/mcp/assistant.rs). */
export const MAX_MESSAGES = 40
export const MAX_MESSAGE_CHARS = 8000
export const MAX_TOTAL_CHARS = 60000

/**
 * The history to send: text only, empty and error items dropped, consecutive same-role messages
 * merged, trimmed from the front to the server caps, and starting with a user message.
 */
export function toApiMessages(items: ChatItem[]): AssistantMessage[] {
  const out: AssistantMessage[] = []
  for (const it of items) {
    if (it.error) continue
    const text = it.text.trim().slice(0, MAX_MESSAGE_CHARS)
    if (!text) continue
    const last = out[out.length - 1]
    if (last && last.role === it.role) {
      last.content = `${last.content}\n${text}`.slice(0, MAX_MESSAGE_CHARS)
    } else {
      out.push({ role: it.role, content: text })
    }
  }
  let total = out.reduce((n, m) => n + m.content.length, 0)
  while (out.length > MAX_MESSAGES || total > MAX_TOTAL_CHARS || (out.length > 1 && out[0].role !== 'user')) {
    const dropped = out.shift()
    if (!dropped) break
    total -= dropped.content.length
  }
  return out
}

export function isDestructiveTool(tool: string): boolean {
  return /^(delete|revert|remove|destroy)_/.test(tool)
}

/** Seconds until the approval token expires (0 once expired). */
export function secondsLeft(p: Pick<PendingApproval, 'expires_at_unix'>, nowMs: number): number {
  return Math.max(0, Math.floor(p.expires_at_unix - nowMs / 1000))
}

/** A short one-line label for a tool call, such as `get_vm (name=web-1)`. */
export function describeCall(tool: string, args: Record<string, unknown>): string {
  const parts = Object.entries(args)
    .filter(([, v]) => v !== null && v !== undefined && typeof v !== 'object')
    .map(([k, v]) => `${k}=${String(v)}`)
  return parts.length ? `${tool} (${parts.join(', ')})` : tool
}

export function planImpact(plan: Record<string, unknown>): string | null {
  return typeof plan.impact === 'string' ? plan.impact : null
}

export function planCall(plan: Record<string, unknown>): string | null {
  const c = plan.would_call as { method?: unknown; path?: unknown } | undefined
  return c && typeof c.method === 'string' && typeof c.path === 'string' ? `${c.method} ${c.path}` : null
}

/** Text added to the conversation after the user confirms or cancels, so the model knows the outcome. */
export function outcomeText(kind: 'confirmed' | 'cancelled' | 'failed', tool: string, detail?: string): string {
  if (kind === 'cancelled') return `The user cancelled ${tool}. Nothing was changed.`
  if (kind === 'failed') return `The user confirmed ${tool} but it failed: ${detail ?? 'unknown error'}`
  return `The user confirmed ${tool} and it ran. Result: ${detail ?? 'OK'}`
}
