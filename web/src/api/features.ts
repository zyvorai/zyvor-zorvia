// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { apiGet } from './client'

/** The gated console pages and whether each is switched on (GET /api/v1/features).
    Throws if the answer has no such map, so a previous one is not overwritten. */
export async function getConsolePages(): Promise<Record<string, boolean>> {
  const res = await apiGet<{ console_pages?: Record<string, boolean> } | null>('/api/v1/features')
  if (!res?.console_pages) throw new Error('The server did not report its console pages')
  return res.console_pages
}
