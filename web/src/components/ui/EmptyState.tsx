// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { ReactNode } from 'react'

interface EmptyStateProps {
  icon?: ReactNode
  title: string
  description?: string
  action?: ReactNode
}

/** Netra-style list empty: title + one sentence + next action. */
export function EmptyState({ icon, title, description, action }: EmptyStateProps) {
  return (
    <div className="list-empty">
      {icon ? (
        <div className="list-empty-art" aria-hidden>
          <svg className="list-empty-stage" viewBox="0 0 160 120" fill="none">
            <ellipse cx="80" cy="102" rx="46" ry="6" className="le-shadow" />
            <circle cx="80" cy="56" r="44" className="le-glow" />
            <circle cx="80" cy="56" r="44" className="le-ring" strokeDasharray="3 7" strokeLinecap="round" />
            <circle cx="30" cy="30" r="3" className="le-dot" />
            <circle cx="136" cy="78" r="2.5" className="le-dot" />
            <circle cx="124" cy="22" r="2" className="le-dot-soft" />
          </svg>
          <div className="list-empty-icon">{icon}</div>
        </div>
      ) : null}
      <h3>{title}</h3>
      {description ? <p>{description}</p> : null}
      {action ? <div className="list-empty-action">{action}</div> : null}
    </div>
  )
}
