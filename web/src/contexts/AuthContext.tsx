// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { createContext, useContext, useState, useEffect, useCallback, ReactNode } from 'react'
import { login as apiLogin, getMe, UserInfo } from '../api/auth'
import { getToken, setToken, clearToken } from '../api/client'
import { retryWithBackoff } from '../utils/retry'
import { isSessionRejected } from '../utils/sessionRejected'

interface AuthContextType {
  user: UserInfo | null
  token: string | null
  isAuthenticated: boolean
  loading: boolean
  /** True when a stored session was rejected (expired or revoked), so the sign-in page can say why. */
  sessionExpired: boolean
  login: (username: string, password: string, totpCode?: string) => Promise<void>
  logout: () => void
}

const AuthContext = createContext<AuthContextType | undefined>(undefined)

export function AuthProvider({ children }: { children: ReactNode }) {
  const [user, setUser] = useState<UserInfo | null>(null)
  const [token, setTokenState] = useState<string | null>(getToken())
  const [loading, setLoading] = useState(true)
  const [sessionExpired, setSessionExpired] = useState(false)

  useEffect(() => {
    if (token) {
      // Only a 401/403 means the session is invalid. 429/5xx/network errors are
      // transient: back off, and never discard the token because of them.
      retryWithBackoff(() => getMe(), { attempts: 3 })
        .then(setUser)
        .catch((err) => {
          if (isSessionRejected(err)) {
            clearToken()
            setTokenState(null)
            setSessionExpired(true)
          }
          setUser(null)
        })
        .finally(() => setLoading(false))
    } else {
      setLoading(false)
    }
  }, [token])

  const login = useCallback(async (username: string, password: string, totpCode?: string) => {
    const response = await apiLogin({
      username,
      password,
      totp_code: totpCode,
    })
    setToken(response.token)
    setTokenState(response.token)
    setSessionExpired(false)
    setUser({
      id: response.user_id,
      username: response.username,
      role: response.role,
      must_change_password: response.must_change_password === true,
    })
  }, [])

  const logout = useCallback(() => {
    clearToken()
    setTokenState(null)
    setUser(null)
    setSessionExpired(false)
  }, [])

  return (
    <AuthContext.Provider value={{
      user,
      token,
      isAuthenticated: !!user,
      loading,
      sessionExpired,
      login,
      logout,
    }}>
      {children}
    </AuthContext.Provider>
  )
}

export function useAuth(): AuthContextType {
  const context = useContext(AuthContext)
  if (!context) {
    throw new Error('useAuth must be used within an AuthProvider')
  }
  return context
}
