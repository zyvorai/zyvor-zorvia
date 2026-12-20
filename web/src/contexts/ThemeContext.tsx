// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { createContext, useContext, useState, useEffect, useCallback, ReactNode } from 'react'
import '../styles/palettes.css'
import { DEFAULT_PALETTE, isPaletteId, type PaletteId } from '../utils/palettes'

export type AppTheme = 'light' | 'dark'

const STORAGE_KEY = 'zorvia-theme'
const PALETTE_KEY = 'zorvia-palette'

interface ThemeContextType {
  theme: AppTheme
  toggleTheme: () => void
  setTheme: (t: AppTheme) => void
  palette: PaletteId
  setPalette: (p: PaletteId) => void
}

const ThemeContext = createContext<ThemeContextType>({
  theme: 'light',
  toggleTheme: () => {},
  setTheme: () => {},
  palette: DEFAULT_PALETTE,
  setPalette: () => {},
})

function initialTheme(): AppTheme {
  if (typeof document !== 'undefined' && document.documentElement.getAttribute('data-theme') === 'dark') {
    return 'dark'
  }
  return 'light'
}

function initialPalette(): PaletteId {
  if (typeof document === 'undefined') return DEFAULT_PALETTE
  const attr = document.documentElement.getAttribute('data-palette')
  return isPaletteId(attr) ? attr : DEFAULT_PALETTE
}

export function ThemeProvider({ children }: { children: ReactNode }) {
  const [theme, setThemeState] = useState<AppTheme>(initialTheme)
  const [palette, setPaletteState] = useState<PaletteId>(initialPalette)

  useEffect(() => {
    const root = document.documentElement
    if (theme === 'dark') {
      root.setAttribute('data-theme', 'dark')
    } else {
      root.removeAttribute('data-theme')
    }
    try {
      localStorage.setItem(STORAGE_KEY, theme)
    } catch {
      // localStorage unavailable (private mode, etc.) — theme just won't persist
    }
  }, [theme])

  useEffect(() => {
    const root = document.documentElement
    if (palette === DEFAULT_PALETTE) {
      root.removeAttribute('data-palette')
    } else {
      root.setAttribute('data-palette', palette)
    }
    try {
      localStorage.setItem(PALETTE_KEY, palette)
    } catch {
      // not persisted
    }
  }, [palette])

  const setTheme = useCallback((t: AppTheme) => setThemeState(t), [])
  const toggleTheme = useCallback(() => setThemeState((t) => (t === 'dark' ? 'light' : 'dark')), [])
  const setPalette = useCallback((p: PaletteId) => setPaletteState(p), [])

  return (
    <ThemeContext.Provider value={{ theme, toggleTheme, setTheme, palette, setPalette }}>
      {children}
    </ThemeContext.Provider>
  )
}

export function useTheme() {
  return useContext(ThemeContext)
}
