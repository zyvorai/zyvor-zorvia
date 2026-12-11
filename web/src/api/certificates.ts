// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { featureJson } from './experimental'
import { asList } from '../utils/asList'

/** Certificate lifecycle (Experimental, ZORVIA_EXPERIMENTAL=1, cluster.admin).
    See docs/CERTIFICATE_LIFECYCLE.md. Responses carry certificate metadata only,
    never PEM text or keys. */
const BASE = '/api/certificates'

export interface CertificateInfo {
  source: 'tls-secret' | 'serving-cert' | 'ca-file'
  namespace: string | null
  name: string
  key: string
  role: 'leaf' | 'chain' | 'ca'
  index: number
  subject: string
  issuer: string
  sans: string[]
  not_before: string
  not_after: string
  days_remaining: number
  expired: boolean
  not_yet_valid: boolean
  key_type: string
  key_bits: number
  curve: string | null
  signature_algorithm: string
  self_signed: boolean
  fingerprint_sha256: string
  weak: string[]
  flags: string[]
}

export interface CertificateInventory {
  generated_at: string
  certificates: CertificateInfo[]
  summary: { total: number; expired: number; expiring_30d: number; self_signed: number; weak: number }
  skipped: string[]
}

export interface CertificateStatus {
  feature: string
  maturity: string
  alert_thresholds_days: number[]
  check_interval_secs: number
  scheduler_leader: boolean
  last_check: string | null
  last_certificates: number
  last_alerts: number
  last_error: string | null
  watched_files: { name: string; env: string }[]
}

export interface CertificateAlert {
  id: string
  message: string
  notification_type: 'Success' | 'Info' | 'Warning' | 'Error'
  created_at: string
}

export interface CertManagerCertificate {
  namespace: string
  name: string
  secret_name: string | null
  ready: 'True' | 'False' | 'Unknown' | 'Absent' | string
  ready_reason: string | null
  ready_message: string | null
  issuing: boolean
  not_after: string | null
  renewal_time: string | null
  issuer: string | null
  dns_names: string[]
}

export interface CertManagerList {
  installed: boolean
  certificates: CertManagerCertificate[]
}

const obj = <T extends object>(v: unknown): Partial<T> =>
  v && typeof v === 'object' && !Array.isArray(v) ? (v as Partial<T>) : {}

export const getCertificateStatus = async (): Promise<CertificateStatus> => {
  const s = obj<CertificateStatus>(await featureJson<unknown>(`${BASE}/status`))
  return {
    feature: s.feature ?? '',
    maturity: s.maturity ?? '',
    alert_thresholds_days: asList<number>(s.alert_thresholds_days, ''),
    check_interval_secs: s.check_interval_secs ?? 0,
    scheduler_leader: s.scheduler_leader ?? false,
    last_check: s.last_check ?? null,
    last_certificates: s.last_certificates ?? 0,
    last_alerts: s.last_alerts ?? 0,
    last_error: s.last_error ?? null,
    watched_files: asList<{ name: string; env: string }>(s.watched_files, ''),
  }
}
export const getCertificateInventory = async (namespace?: string): Promise<CertificateInventory> => {
  const raw = await featureJson<unknown>(
    namespace ? `${BASE}/inventory?namespace=${encodeURIComponent(namespace)}` : `${BASE}/inventory`,
  )
  const inv = obj<CertificateInventory>(raw)
  const certificates = asList<CertificateInfo>(inv.certificates, 'certificates').map((c) => ({
    ...c,
    sans: Array.isArray(c.sans) ? c.sans : [],
    weak: Array.isArray(c.weak) ? c.weak : [],
    flags: Array.isArray(c.flags) ? c.flags : [],
  }))
  return {
    generated_at: inv.generated_at ?? '',
    certificates,
    summary: {
      total: inv.summary?.total ?? certificates.length,
      expired: inv.summary?.expired ?? 0,
      expiring_30d: inv.summary?.expiring_30d ?? 0,
      self_signed: inv.summary?.self_signed ?? 0,
      weak: inv.summary?.weak ?? 0,
    },
    skipped: asList<string>(inv.skipped, ''),
  }
}
export const getCertificateAlerts = async (): Promise<CertificateAlert[]> =>
  asList<CertificateAlert>(await featureJson<unknown>(`${BASE}/alerts`), 'alerts')
export const listCertManagerCertificates = async (): Promise<CertManagerList> => {
  const l = obj<CertManagerList>(await featureJson<unknown>(`${BASE}/cert-manager`))
  return {
    installed: l.installed ?? false,
    certificates: asList<CertManagerCertificate>(l.certificates, 'certificates').map((c) => ({
      ...c,
      dns_names: Array.isArray(c.dns_names) ? c.dns_names : [],
    })),
  }
}
export const renewCertManagerCertificate = (namespace: string, name: string, confirm: string) =>
  featureJson<{ renewing: boolean; certificate: CertManagerCertificate }>(`${BASE}/cert-manager/renew`, 'POST', {
    namespace,
    name,
    confirm,
  })
