// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { RookLoadProblem } from '../../utils/rookError'

type Props = {
  namespace: string
  problem: RookLoadProblem
  onNamespace: (namespace: string) => void
  onRetry: () => void
}

/** Shown instead of the Rook-Ceph forms when no cluster can be read: a setup state, not a fault. */
export default function RookUnavailable({ namespace, problem, onNamespace, onRetry }: Props) {
  return (
    <div role="status" className="bg-[var(--zf-surface)] rounded-lg border border-[var(--zf-hairline)] p-6 space-y-3">
      <h2 className="text-sm font-semibold text-[var(--zf-ink)]">Rook-Ceph is not set up here</h2>
      <p className="text-sm text-[var(--zf-muted)]">
        Zorvia found no Rook-Ceph cluster it can read in the &quot;{namespace}&quot; namespace. If you do not use
        Rook-Ceph, there is nothing to do. This page checks again every few seconds.
      </p>
      <div>
        <label className="block text-xs text-[var(--zf-muted)] mb-1">Namespace</label>
        <input
          value={namespace}
          aria-label="Namespace"
          onChange={(e) => onNamespace(e.target.value)}
          className="w-48 px-3 py-1.5 bg-[var(--zf-surface)] border border-[var(--zf-hairline)] rounded-md text-sm font-mono"
        />
      </div>
      {problem.hints.length > 1 && (
        <ul className="text-sm text-[var(--zf-muted)] list-disc pl-4 space-y-1">
          {problem.hints.slice(1).map((h) => (
            <li key={h}>{h}</li>
          ))}
        </ul>
      )}
      {problem.technicalDetail && (
        <details className="text-xs text-[var(--zf-muted)]">
          <summary className="cursor-pointer">Technical details</summary>
          <pre className="mt-2 whitespace-pre-wrap break-words font-mono">{problem.technicalDetail}</pre>
        </details>
      )}
      <button type="button" className="zf-btn zf-btn-ghost zf-btn-sm" onClick={onRetry}>
        Check again
      </button>
    </div>
  )
}
