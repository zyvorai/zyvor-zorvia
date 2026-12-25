// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from 'react'
import { getCapabilities, type Capabilities } from '../api/capabilities'
import { getConsolePages } from '../api/features'
import type { ConsolePages } from '../navigation/navConfig'
import { useAuth } from './AuthContext'

export interface PlatformInfoContextValue {
  capabilities: Capabilities | null
  loading: boolean
  /** Gated pages that are on; null until read. A failed refresh keeps the last answer. */
  consolePages: ConsolePages
  refresh: () => Promise<void>
}

const DEFAULT: PlatformInfoContextValue = {
  capabilities: null,
  loading: true,
  consolePages: null,
  refresh: async () => {},
}

const PlatformInfoContext = createContext<PlatformInfoContextValue>(DEFAULT)

export function PlatformInfoProvider({ children }: { children: ReactNode }) {
  const { user } = useAuth()
  const signedIn = Boolean(user)
  const [capabilities, setCapabilities] = useState<Capabilities | null>(null)
  const [loading, setLoading] = useState(true)
  const [consolePages, setConsolePages] = useState<ConsolePages>(null)

  const refresh = useCallback(async () => {
    void getConsolePages().then(setConsolePages, () => {})
    try {
      setCapabilities(await getCapabilities())
    } catch {
      setCapabilities(null)
    } finally {
      setLoading(false)
    }
  }, [])

  useEffect(() => {
    // /api/capabilities needs a session: its 401 would send public-page visitors to sign-in.
    if (!signedIn) return
    refresh()
    const interval = setInterval(refresh, 30_000)
    return () => clearInterval(interval)
  }, [signedIn, refresh])

  const value = useMemo(
    () => ({
      capabilities: signedIn ? capabilities : null,
      loading: signedIn && loading,
      consolePages,
      refresh,
    }),
    [signedIn, capabilities, loading, consolePages, refresh],
  )

  return <PlatformInfoContext.Provider value={value}>{children}</PlatformInfoContext.Provider>
}

export function usePlatformInfo(): PlatformInfoContextValue {
  return useContext(PlatformInfoContext)
}
