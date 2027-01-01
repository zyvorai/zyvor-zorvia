// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { FormEvent, useCallback, useEffect, useState } from 'react'
import { KeyRound } from 'lucide-react'
import { ApiToken, createApiToken, deleteApiToken, listApiTokens, revokeApiToken } from '../api/apiTokens'
import type { UserRole } from '../api/users'
import { useToastContext } from '../contexts/ToastContext'
import { useConfirm } from '../hooks/useConfirm'
import ConfirmDialog from '../components/ConfirmDialog'
import CopyButton from '../components/CopyButton'
import ErrorBanner from '../components/ErrorBanner'
import { PageHeader, EmptyState, DataTable } from '../components/ui'
import { formatUserError } from '../utils/apiError'
import { toastFailure } from '../utils/toastError'

const ROLES: UserRole[] = ['viewer', 'user', 'admin']
const LIFETIMES = [
  { days: 30, label: '30 days' },
  { days: 90, label: '90 days' },
  { days: 365, label: '1 year' },
  { days: 0, label: 'Never expires' },
]
const inputCls = 'w-full bg-[var(--zf-surface)] border border-[var(--zf-hairline)] rounded px-3 py-1.5 text-sm'
const labelCls = 'block text-xs font-medium text-[var(--zf-muted)] mb-1'

const when = (ts?: string | null) => (ts ? new Date(ts).toLocaleDateString() : 'Never')

function status(t: ApiToken): string {
  if (t.revoked) return 'Revoked'
  if (t.expires_at && Date.parse(t.expires_at) <= Date.now()) return 'Expired'
  return 'Active'
}

export default function ApiTokens() {
  const toast = useToastContext()
  const { confirmState, confirm, cancel } = useConfirm()
  const [tokens, setTokens] = useState<ApiToken[]>([])
  const [loading, setLoading] = useState(true)
  const [loadError, setLoadError] = useState<string | null>(null)
  const [name, setName] = useState('')
  const [role, setRole] = useState<UserRole>('viewer')
  const [days, setDays] = useState(90)
  const [namespaces, setNamespaces] = useState('')
  const [creating, setCreating] = useState(false)
  const [secret, setSecret] = useState<{ name: string; token: string } | null>(null)

  const load = useCallback(async () => {
    setLoading(true)
    setLoadError(null)
    try {
      setTokens(await listApiTokens())
    } catch (e) {
      setLoadError(formatUserError(e))
    } finally {
      setLoading(false)
    }
  }, [])

  useEffect(() => { void load() }, [load])

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    setCreating(true)
    const list = namespaces.split(',').map((n) => n.trim()).filter(Boolean)
    try {
      const created = await createApiToken({
        name: name.trim(),
        role,
        expires_at: days ? new Date(Date.now() + days * 86_400_000).toISOString() : undefined,
        namespaces: list.length ? list : undefined,
      })
      setSecret({ name: created.name, token: created.token })
      setName('')
      setNamespaces('')
      void load()
    } catch (err) {
      toastFailure(toast, 'Failed to create token', err)
    } finally {
      setCreating(false)
    }
  }

  const remove = async (t: ApiToken) => {
    const revoke = !t.revoked
    const verb = revoke ? 'Revoke' : 'Delete'
    if (!await confirm(`${verb} token`, `${verb} "${t.name}"? Anything using it stops working.`, { variant: 'danger', confirmLabel: verb })) return
    try {
      await (revoke ? revokeApiToken(t.id) : deleteApiToken(t.id))
      toast.success(`Token "${t.name}" ${revoke ? 'revoked' : 'deleted'}`)
      void load()
    } catch (err) {
      toastFailure(toast, `Failed to ${verb.toLowerCase()} token`, err)
    }
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="API tokens"
        description="Keys for scripts and CI. Send one as an Authorization: Bearer header."
        onRefresh={() => void load()}
        refreshing={loading}
      />

      {secret && (
        <div className="bg-[var(--zf-surface)] rounded-xl border border-[var(--zf-warning)]/40 p-5 space-y-3" role="status">
          <p className="text-sm text-[var(--zf-ink)]">
            Copy the token for <strong>{secret.name}</strong> now. It is not shown again.
          </p>
          <div className="flex flex-wrap items-center gap-2">
            <code className="font-mono text-sm text-[var(--zf-ink)] break-all">{secret.token}</code>
            <CopyButton text={secret.token} />
            <button type="button" className="zf-btn zf-btn-ghost zf-btn-xs" onClick={() => setSecret(null)}>Done</button>
          </div>
        </div>
      )}

      <form onSubmit={(e) => void submit(e)} className="bg-[var(--zf-surface)] rounded-xl border border-[var(--zf-hairline)] p-5 grid gap-3 md:grid-cols-4">
        <div>
          <label htmlFor="token-name" className={labelCls}>Name</label>
          <input id="token-name" className={inputCls} value={name} onChange={(e) => setName(e.target.value)} placeholder="ci-deploy" />
        </div>
        <div>
          <label htmlFor="token-role" className={labelCls}>Role</label>
          <select id="token-role" className={inputCls} value={role} onChange={(e) => setRole(e.target.value as UserRole)}>
            {ROLES.map((r) => <option key={r} value={r}>{r}</option>)}
          </select>
        </div>
        <div>
          <label htmlFor="token-life" className={labelCls}>Lifetime</label>
          <select id="token-life" className={inputCls} value={days} onChange={(e) => setDays(Number(e.target.value))}>
            {LIFETIMES.map((l) => <option key={l.days} value={l.days}>{l.label}</option>)}
          </select>
        </div>
        <div>
          <label htmlFor="token-ns" className={labelCls}>Namespaces (optional, comma-separated)</label>
          <input id="token-ns" className={inputCls} value={namespaces} onChange={(e) => setNamespaces(e.target.value)} placeholder="all" />
        </div>
        <div className="md:col-span-4">
          <button type="submit" className="zf-btn zf-btn-primary zf-btn-sm" disabled={creating || !name.trim()}>
            {creating ? 'Creating…' : 'Create token'}
          </button>
        </div>
      </form>

      {loadError ? (
        <ErrorBanner title="Could not load API tokens" headline={loadError} onRetry={() => void load()} />
      ) : (
        <DataTable<ApiToken>
          rows={tokens}
          loading={loading}
          getRowKey={(t) => t.id}
          emptyState={<EmptyState icon={<KeyRound className="w-8 h-8" />} title="No API tokens" description="Create one above for a script or pipeline." />}
          columns={[
            { key: 'name', header: 'Name', render: (t) => t.name },
            { key: 'role', header: 'Role', render: (t) => t.role },
            { key: 'namespaces', header: 'Namespaces', render: (t) => t.namespaces?.join(', ') ?? 'All' },
            { key: 'expires', header: 'Expires', render: (t) => when(t.expires_at) },
            { key: 'used', header: 'Last used', render: (t) => when(t.last_used) },
            { key: 'status', header: 'Status', render: status },
            {
              key: 'actions',
              header: '',
              render: (t) => (
                <button type="button" className="zf-btn zf-btn-danger zf-btn-xs" onClick={() => void remove(t)}>
                  {t.revoked ? 'Delete' : 'Revoke'}
                </button>
              ),
            },
          ]}
        />
      )}

      {confirmState && (
        <ConfirmDialog
          title={confirmState.title}
          message={confirmState.message}
          confirmLabel={confirmState.confirmLabel}
          variant={confirmState.variant ?? 'danger'}
          onConfirm={confirmState.onConfirm}
          onCancel={cancel}
        />
      )}
    </div>
  )
}
