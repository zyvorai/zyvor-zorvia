// Atlas job errors can be a wall of raw Kubernetes text (a whole diff, then the same message
// again as a debug dump). The job row shows a short summary and keeps the full text behind a
// "Show details" toggle.

export const ATLAS_ERROR_SUMMARY_MAX = 160

export interface AtlasErrorSummary {
  /** One short line that says what went wrong. */
  summary: string
  /** True when `summary` is shorter than the original, so the full text is worth showing. */
  truncated: boolean
}

export function summarizeAtlasError(error: string, max = ATLAS_ERROR_SUMMARY_MAX): AtlasErrorSummary {
  const full = error.trim()
  // The first line only, and nothing from the first diff marker on.
  let text = full.split(/\r?\n/, 1)[0] ?? ''
  const diff = text.indexOf(' @@ ')
  if (diff >= 0) text = text.slice(0, diff)
  text = text.replace(/\s*:\s*$/, '').trim()
  if (text.length > max) {
    text = `${text.slice(0, max - 1).trimEnd()}…`
  }
  return { summary: text, truncated: text !== full }
}
