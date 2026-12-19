// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { errorStatus } from './retry'

/** A 401/403 means the stored session is no longer valid (expired or revoked).
 *  429, 5xx and network errors are transient and must never discard it. */
export function isSessionRejected(err: unknown): boolean {
  const status = errorStatus(err)
  return status === 401 || status === 403
}
