// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiGet, apiPost } from './client'
import { asList } from '../utils/asList'

/** Mirrors the backend's real per-VM compliance scan
 * (src/api/http_server/web/compliance_handlers.rs), backed by
 * crate::security::compliance::ComplianceChecker inspecting actual VM
 * specs for PCI-DSS/HIPAA/SOC2 controls. Computed fresh on every request --
 * there is no stored scan history to go stale. */
export interface ComplianceCheck {
  id: string
  category: string
  name: string
  status: 'pass' | 'warning' | 'fail'
  description: string
  remediation?: string | null
}

export interface ComplianceSummary {
  score: number
  total: number
  passed: number
  warnings: number
  failed: number
  categories: string[]
  checks: ComplianceCheck[]
  last_scan: string
}

const API_BASE = '/api'

function normalizeSummary(raw: Partial<ComplianceSummary> | null | undefined): ComplianceSummary {
  const s: Partial<ComplianceSummary> = raw && !Array.isArray(raw) ? raw : {}
  const checks = asList<ComplianceCheck>(s.checks, 'checks')
  const categories = Array.isArray(s.categories)
    ? s.categories
    : Array.from(new Set(checks.map((c) => c.category).filter(Boolean)))
  return {
    score: s.score ?? 0,
    total: s.total ?? checks.length,
    passed: s.passed ?? 0,
    warnings: s.warnings ?? 0,
    failed: s.failed ?? 0,
    categories,
    checks,
    last_scan: s.last_scan ?? '',
  }
}

export async function getComplianceSummary(): Promise<ComplianceSummary> {
  return normalizeSummary(await apiGet<Partial<ComplianceSummary>>(`${API_BASE}/system/compliance`))
}

export async function rescan(): Promise<ComplianceSummary> {
  return normalizeSummary(await apiPost<Partial<ComplianceSummary>>(`${API_BASE}/system/compliance/scan`))
}
