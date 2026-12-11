// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

/** Coerce an API list response to an array. Accepts a bare array or an object
    wrapping one under `key` (default `items`); anything else yields []. */
export function asList<T>(value: unknown, key = 'items'): T[] {
  if (Array.isArray(value)) return value as T[]
  const inner = (value as Record<string, unknown> | null | undefined)?.[key]
  return Array.isArray(inner) ? (inner as T[]) : []
}
