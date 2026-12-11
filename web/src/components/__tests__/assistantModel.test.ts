// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import {
  MAX_MESSAGES,
  MAX_TOTAL_CHARS,
  describeCall,
  isDestructiveTool,
  outcomeText,
  planCall,
  planImpact,
  secondsLeft,
  toApiMessages,
  type ChatItem,
} from '../assistantModel'

const item = (id: number, role: 'user' | 'assistant', text: string, extra: Partial<ChatItem> = {}): ChatItem => ({
  id,
  role,
  text,
  ...extra,
})

describe('toApiMessages', () => {
  it('keeps text only, drops empty and error items, merges same-role neighbours', () => {
    const out = toApiMessages([
      item(1, 'user', ' hi '),
      item(2, 'assistant', '', { steps: [] }),
      item(3, 'assistant', 'boom', { error: true }),
      item(4, 'assistant', 'one'),
      item(5, 'assistant', 'two'),
      item(6, 'user', 'next'),
    ])
    expect(out).toEqual([
      { role: 'user', content: 'hi' },
      { role: 'assistant', content: 'one\ntwo' },
      { role: 'user', content: 'next' },
    ])
  })

  it('never starts with an assistant message and respects the caps', () => {
    const many: ChatItem[] = []
    for (let i = 0; i < MAX_MESSAGES + 6; i++) many.push(item(i, i % 2 === 0 ? 'user' : 'assistant', `m${i}`))
    const out = toApiMessages(many)
    expect(out.length).toBeLessThanOrEqual(MAX_MESSAGES)
    expect(out[0].role).toBe('user')

    const big = Array.from({ length: 10 }, (_, i) => item(i, i % 2 === 0 ? 'user' : 'assistant', 'x'.repeat(7000)))
    const trimmed = toApiMessages(big)
    expect(trimmed.reduce((n, m) => n + m.content.length, 0)).toBeLessThanOrEqual(MAX_TOTAL_CHARS)
    expect(trimmed[0].role).toBe('user')
  })

  it('includes confirmation outcomes so the model knows what happened', () => {
    const out = toApiMessages([
      item(1, 'user', 'delete web-1'),
      item(2, 'assistant', outcomeText('cancelled', 'delete_vm')),
      item(3, 'user', 'ok, what else?'),
    ])
    expect(out[1].content).toBe('The user cancelled delete_vm. Nothing was changed.')
  })
})

describe('helpers', () => {
  it('flags destructive tools', () => {
    expect(isDestructiveTool('delete_vm')).toBe(true)
    expect(isDestructiveTool('revert_snapshot')).toBe(true)
    expect(isDestructiveTool('start_vm')).toBe(false)
  })

  it('counts down to expiry', () => {
    expect(secondsLeft({ expires_at_unix: 1000 }, 940_000)).toBe(60)
    expect(secondsLeft({ expires_at_unix: 1000 }, 2_000_000)).toBe(0)
  })

  it('describes calls by scalar arguments only', () => {
    expect(describeCall('get_vm', { name: 'web-1' })).toBe('get_vm (name=web-1)')
    expect(describeCall('create_vm', { name: 'a', cpus: 2, tags: ['x'] })).toBe('create_vm (name=a, cpus=2)')
    expect(describeCall('list_vms', {})).toBe('list_vms')
  })

  it('reads plan fields defensively', () => {
    expect(planImpact({ impact: 'Deletes it.' })).toBe('Deletes it.')
    expect(planImpact({})).toBeNull()
    expect(planCall({ would_call: { method: 'DELETE', path: '/api/vms/a' } })).toBe('DELETE /api/vms/a')
    expect(planCall({ would_call: 3 })).toBeNull()
  })

  it('words outcomes', () => {
    expect(outcomeText('confirmed', 'start_vm', 'OK (200)')).toContain('it ran')
    expect(outcomeText('failed', 'start_vm', 'HTTP 403')).toContain('failed: HTTP 403')
  })
})
