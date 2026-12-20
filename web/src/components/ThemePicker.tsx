// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useEffect, useId, useRef, useState } from 'react'
import { Check, Palette } from 'lucide-react'
import { useTheme } from '../contexts/ThemeContext'
import { PALETTES } from '../utils/palettes'
import '../styles/palettes.css'

/** Button + popover to choose the colour palette. Light/dark stays on ThemeToggle. */
export default function ThemePicker({ className = '' }: { className?: string }) {
  const { palette, setPalette } = useTheme()
  const [open, setOpen] = useState(false)
  const wrap = useRef<HTMLDivElement>(null)
  const titleId = useId()

  useEffect(() => {
    if (!open) return
    const onDown = (e: MouseEvent) => {
      if (wrap.current && !wrap.current.contains(e.target as Node)) setOpen(false)
    }
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setOpen(false)
    }
    document.addEventListener('mousedown', onDown)
    document.addEventListener('keydown', onKey)
    return () => {
      document.removeEventListener('mousedown', onDown)
      document.removeEventListener('keydown', onKey)
    }
  }, [open])

  return (
    <div className="zp-wrap" ref={wrap}>
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        className={`console-icon-btn ${className}`.trim()}
        title="Colour theme"
        aria-label="Colour theme"
        aria-haspopup="menu"
        aria-expanded={open}
      >
        <Palette className="w-4 h-4" />
      </button>
      {open && (
        <div className="zp-pop" role="dialog" aria-labelledby={titleId}>
          <p className="zp-title" id={titleId}>
            Colour theme
          </p>
          <ul className="zp-list" role="radiogroup" aria-label="Colour theme">
            {PALETTES.map((p) => (
              <li key={p.id}>
                <button
                  type="button"
                  role="radio"
                  aria-checked={palette === p.id}
                  className="zp-opt"
                  onClick={() => {
                    setPalette(p.id)
                    setOpen(false)
                  }}
                >
                  <span className="zp-chip" aria-hidden>
                    {p.swatch.map((c) => (
                      <i key={c} style={{ background: c }} />
                    ))}
                  </span>
                  {p.label}
                  {palette === p.id && <Check className="zp-check" aria-hidden />}
                </button>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  )
}
