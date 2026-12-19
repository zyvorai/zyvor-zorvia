// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { ApiError } from '../api/client'

/** True when the server answered 501: the feature is not offered by this server, which is a
 * state to explain, not a failure to report as an error. */
export function isNotImplemented(err: unknown): boolean {
  return err instanceof ApiError && err.status === 501
}
