// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiPost } from './client'
import { API_BASE_URL } from './config'
import { vmApi, type VMKey } from '../utils/vmRef'

export interface AiDiagnosis {
  vm: string
  model: string
  /** Markdown from the model. */
  diagnosis: string
  /** The exact redacted evidence that was sent to the provider. */
  evidence_sent: unknown
}

export async function diagnoseVm(name: VMKey): Promise<AiDiagnosis> {
  return apiPost<AiDiagnosis>(vmApi(API_BASE_URL, name, '/ai/diagnose'))
}

export interface AiExplanation {
  subject: string
  model: string
  /** Markdown from the model. */
  explanation: string
  /** The exact redacted evidence that was sent to the provider. */
  evidence_sent: unknown
}

export function explainAlert(id: string): Promise<AiExplanation> {
  return apiPost<AiExplanation>(`${API_BASE_URL}/alerts/${encodeURIComponent(id)}/ai/explain`)
}

export function explainAdvice(): Promise<AiExplanation> {
  return apiPost<AiExplanation>(`${API_BASE_URL}/optimization/ai/explain`)
}
