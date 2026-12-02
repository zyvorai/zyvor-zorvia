// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useEffect } from 'react'

interface ShortcutOptions {
  key: string
  ctrl?: boolean
  meta?: boolean
  handler: (e: KeyboardEvent) => void
  enabled?: boolean
  /** Leave the key alone (no preventDefault, no handler) while a text field has focus, so users can still type it. */
  ignoreInInputs?: boolean
}

function isInputFocused(): boolean {
  const el = document.activeElement
  if (!el) return false
  const tag = el.tagName.toLowerCase()
  if (tag === 'input' || tag === 'textarea' || tag === 'select') return true
  if ((el as HTMLElement).isContentEditable) return true
  return false
}

export function useKeyboardShortcut({ key, ctrl, meta, handler, enabled = true, ignoreInInputs = false }: ShortcutOptions) {
  useEffect(() => {
    if (!enabled) return

    const onKeyDown = (e: KeyboardEvent) => {
      const wantCtrl = ctrl || false
      const wantMeta = meta || false

      if (wantCtrl && !e.ctrlKey && !e.metaKey) return
      if (wantMeta && !e.metaKey && !e.ctrlKey) return
      if (e.key.toLowerCase() !== key.toLowerCase()) return
      if (ignoreInInputs && (isInputFocused() || e.altKey)) return

      e.preventDefault()
      handler(e)
    }

    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [key, ctrl, meta, handler, enabled, ignoreInInputs])
}

export { isInputFocused }
