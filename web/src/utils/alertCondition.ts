// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

const OPERATORS: Record<string, string> = {
  GreaterThan: '>',
  LessThan: '<',
  Equal: '=',
  GreaterThanOrEqual: '≥',
  LessThanOrEqual: '≤',
  gt: '>',
  lt: '<',
  eq: '=',
  gte: '≥',
  lte: '≤',
}

const str = (v: unknown): string => (typeof v === 'string' || typeof v === 'number' ? String(v) : '?')

/**
 * One-line, human description of an alert rule's condition. The API serialises the Rust enum
 * externally tagged (`{"MetricThreshold": {...}}`); showing that JSON to operators is unreadable.
 */
export function describeCondition(condition: Record<string, unknown> | null | undefined): string {
  if (!condition || typeof condition !== 'object') return '—'
  const [kind, body] = Object.entries(condition)[0] ?? []
  const b = (body && typeof body === 'object' ? body : {}) as Record<string, unknown>
  switch (kind) {
    case 'MetricThreshold':
      return `${str(b.metric_name)} ${OPERATORS[str(b.operator)] ?? str(b.operator)} ${str(b.threshold)}`
    case 'ResourceUsage':
      return `${str(b.resource)} usage ≥ ${str(b.percentage)}%`
    case 'VMState':
      return `VM ${str(b.vm_name)} is ${str(b.state)}`
    case 'ErrorRate':
      return `${str(b.service)} errors > ${str(b.rate_per_minute)}/min`
    case 'Custom':
      return str(b.expression)
    default:
      return kind ? kind : '—'
  }
}
