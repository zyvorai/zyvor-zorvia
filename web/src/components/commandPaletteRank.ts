// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

export interface Rankable {
  label: string
  description?: string
  keywords?: string[]
}

/** Score `pattern` against `text`: 100+ for substring (more for prefix / word start), a fuzzy subsequence score, or 0. */
export function fuzzyScore(text: string, pattern: string): number {
  const t = text.toLowerCase()
  const p = pattern.toLowerCase()
  if (!p) return 0
  const at = t.indexOf(p)
  if (at === 0) return 130
  if (at > 0) return /[\s\-_/:]/.test(t[at - 1]) ? 115 : 100
  let score = 0
  let pi = 0
  let consecutive = 0
  for (let ti = 0; ti < t.length && pi < p.length; ti++) {
    if (t[ti] === p[pi]) {
      score += 10
      consecutive++
      score += consecutive * 5
      if (ti === 0 || /[\s\-_/:]/.test(t[ti - 1])) score += 15
      pi++
    } else {
      consecutive = 0
    }
  }
  return pi === p.length ? Math.min(score, 99) : 0
}

/** Best score of an item: label counts fully, keywords and description slightly less. */
export function scoreItem(item: Rankable, query: string): number {
  const label = fuzzyScore(item.label, query)
  const kw = Math.max(0, ...(item.keywords ?? []).map((k) => fuzzyScore(k, query) * 0.9))
  const desc = item.description ? fuzzyScore(item.description, query) * 0.8 : 0
  return Math.max(label, kw, desc)
}

/** Filter and rank items for a query (stable for ties); an empty query keeps the original order. */
export function rankCommands<T extends Rankable>(items: T[], query: string): T[] {
  const q = query.trim()
  if (!q) return items
  return items
    .map((item, i) => ({ item, i, score: scoreItem(item, q) }))
    .filter((r) => r.score > 0)
    .sort((a, b) => b.score - a.score || a.i - b.i)
    .map((r) => r.item)
}
