// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useState, useEffect, useCallback } from 'react'
import { Lightbulb, Loader2, Sparkles } from 'lucide-react'
import { getOptimizationRecommendations, OptimizationRecommendation } from '../api/optimization'
import { explainAdvice, type AiExplanation } from '../api/ai'
import AiExplanationCard from '../components/AiExplanationCard'
import ErrorBanner from '../components/ErrorBanner'
import { PageHeader, EmptyState } from '../components/ui'
import { formatUserError } from '../utils/apiError'
import { toastFailure } from '../utils/toastError'
import { hintsForError } from '../utils/daemonHints'
import { useToastContext } from '../contexts/ToastContext'

function priorityBadge(p: string): string {
  switch (p) {
    case 'Critical': return 'text-[var(--zf-danger)] bg-[var(--zf-danger)]/10 border-[var(--zf-danger)]/25'
    case 'High': return 'text-[var(--zf-warning)] bg-[var(--zf-warning)]/10 border-[var(--zf-warning)]/25'
    case 'Medium': return 'text-[var(--zf-link)] bg-[var(--zf-link)]/10 border-[var(--zf-link)]/25'
    default: return 'text-[var(--zf-muted)] bg-[var(--zf-canvas)] border-[var(--zf-hairline)]'
  }
}

export default function ResourceOptimizer() {
  const toast = useToastContext()
  const [recommendations, setRecommendations] = useState<OptimizationRecommendation[]>([])
  const [unmeasured, setUnmeasured] = useState(0)
  const [note, setNote] = useState('')
  const [collecting, setCollecting] = useState(0)
  const [minHours, setMinHours] = useState(24)
  const [explanation, setExplanation] = useState<AiExplanation | null>(null)
  const [explaining, setExplaining] = useState(false)
  const [loading, setLoading] = useState(true)
  const [loadError, setLoadError] = useState<string | null>(null)

  const fetchRecs = useCallback(async () => {
    setLoading(true)
    setLoadError(null)
    try {
      const result = await getOptimizationRecommendations()
      setRecommendations(result.recommendations)
      setUnmeasured(result.unmeasured_vms)
      setNote(result.cost_basis.note)
      setCollecting(result.collecting_vms)
      setMinHours(result.min_hours)
      setExplanation(null)
    } catch (err) {
      setLoadError(formatUserError(err))
      toastFailure(toast, 'Failed to load recommendations', err)
    } finally {
      setLoading(false)
    }
  }, [toast])

  useEffect(() => { fetchRecs() }, [fetchRecs])

  const explain = async () => {
    setExplaining(true)
    try {
      setExplanation(await explainAdvice())
    } catch (err) {
      toastFailure(toast, 'Could not explain the recommendations', err)
    } finally {
      setExplaining(false)
    }
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="Resource Optimizer"
        description="Right-sizing and idle-VM recommendations from real VM specs and real usage — potential savings are estimated, not real billing data"
        onRefresh={fetchRecs}
        refreshing={loading}
      />

      {loadError && (
        <ErrorBanner title="Could not load recommendations" headline={loadError} hints={hintsForError(loadError)} onRetry={fetchRecs} />
      )}

      {!loading && !loadError && unmeasured > 0 && (
        <p className="text-sm text-[var(--zf-warning)]" role="status">
          {unmeasured} VM{unmeasured === 1 ? ' is' : 's are'} left out: no CPU usage is measured for {unmeasured === 1 ? 'it' : 'them'}.
        </p>
      )}

      {!loading && !loadError && collecting > 0 && (
        <p className="text-sm text-[var(--zf-muted)]" role="status">
          Still measuring {collecting} VM{collecting === 1 ? '' : 's'}: advice needs {minHours} hours of usage.
        </p>
      )}

      {!loading && !loadError && recommendations.length > 0 && (
        <button type="button" onClick={() => void explain()} disabled={explaining} className="zf-btn zf-btn-ghost zf-btn-sm">
          {explaining ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : <Sparkles className="w-3.5 h-3.5" />}
          Explain with AI
        </button>
      )}

      {explanation && <AiExplanationCard result={explanation} onClose={() => setExplanation(null)} />}

      {loading && !loadError ? (
        <div className="flex items-center justify-center h-64 text-[var(--zf-muted)]">
          <div className="animate-spin w-6 h-6 border-2 border-[var(--zf-ink)] border-t-transparent rounded-full mr-3" />
          Analyzing…
        </div>
      ) : !loadError && recommendations.length === 0 ? (
        <EmptyState icon={<Lightbulb className="w-8 h-8" />} title="No recommendations" description={unmeasured + collecting > 0 ? 'No VM with enough history needs resizing right now.' : 'Every VM looks appropriately sized.'} />
      ) : !loadError ? (
        <>
          <p className="text-xs text-[var(--zf-muted)]">{note}</p>
          <div className="bg-[var(--zf-surface)] rounded-xl border border-[var(--zf-hairline)] divide-y divide-[var(--zf-hairline)]/30">
            {recommendations.map(rec => (
              <div key={rec.id} className="px-5 py-4 flex items-start gap-3">
                <span className={`px-2 py-0.5 rounded-full text-xs font-medium border shrink-0 mt-0.5 ${priorityBadge(rec.priority)}`}>{rec.priority}</span>
                <div className="flex-1 min-w-0">
                  <div className="text-sm font-medium text-[var(--zf-ink)]">{rec.vm_name} — {rec.recommendation_type}</div>
                  <div className="text-xs text-[var(--zf-muted)] mt-0.5">{rec.description}</div>
                  <ul className="text-xs text-[var(--zf-muted)] mt-1.5 list-disc list-inside space-y-0.5">
                    {rec.action_items.map((a, i) => <li key={i}>{a}</li>)}
                  </ul>
                </div>
                <div className="text-right shrink-0">
                  <div className="text-sm font-semibold text-[var(--zf-success)]">${rec.potential_savings.toFixed(0)}/mo</div>
                  <div className="text-[10px] text-[var(--zf-muted)]">est. {rec.savings_percent.toFixed(0)}% savings</div>
                </div>
              </div>
            ))}
          </div>
        </>
      ) : null}
    </div>
  )
}
