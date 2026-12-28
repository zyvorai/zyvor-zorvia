// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useState, type ReactNode } from 'react'
import type { GuestInventory } from '../../api/guestAgent'

interface GuestUser {
  name: string
  uid: number
  shell: string
  is_system: boolean
  can_login: boolean
}

const strings = (v: unknown): string[] => (Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string') : [])

const isUser = (v: unknown): v is GuestUser =>
  typeof v === 'object' && v !== null && typeof (v as GuestUser).name === 'string' && typeof (v as GuestUser).uid === 'number'

function Facts({ rows }: { rows: [string, ReactNode][] }) {
  return (
    <dl className="grid grid-cols-[max-content_1fr] gap-x-6 gap-y-1 text-sm">
      {rows.map(([label, value]) => (
        <div key={label} className="contents">
          <dt className="text-[var(--zf-muted)]">{label}</dt>
          <dd className="text-[var(--zf-ink)] break-words">{value}</dd>
        </div>
      ))}
    </dl>
  )
}

function Packages({ data }: { data: Record<string, unknown> }) {
  const kernels = strings(data.kernels)
  return (
    <Facts
      rows={[
        ['Package manager', String(data.manager ?? 'unknown')],
        ['Installed packages', String(data.installed_count ?? 'unknown')],
        ['Running kernel', String(data.running_kernel ?? 'unknown')],
        ['Installed kernels', kernels.length ? kernels.join(', ') : 'none reported'],
      ]}
    />
  )
}

function Users({ data }: { data: Record<string, unknown> }) {
  const [showSystem, setShowSystem] = useState(false)
  const all = (Array.isArray(data.users) ? data.users : []).filter(isUser)
  const users = all.filter((u) => showSystem || !u.is_system)
  const sudoers = new Set(strings(data.sudoers))
  const emptyPassword = strings(data.empty_password_accounts)

  return (
    <div className="space-y-3">
      <Facts
        rows={[
          ['Root SSH login', String(data.root_ssh_login ?? 'unknown')],
          ['SSH authorized keys', String(data.authorized_keys_total ?? 'unknown')],
          ['Accounts with an empty password', emptyPassword.length ? emptyPassword.join(', ') : 'none'],
        ]}
      />
      <label className="flex items-center gap-2 text-sm text-[var(--zf-muted)]">
        <input type="checkbox" checked={showSystem} onChange={(e) => setShowSystem(e.target.checked)} />
        Show system accounts
      </label>
      <div className="overflow-auto max-h-[28rem]">
        <table className="w-full text-sm text-left">
          <thead className="text-[var(--zf-muted)]">
            <tr>
              <th className="py-1 pr-4 font-medium">User</th>
              <th className="py-1 pr-4 font-medium">UID</th>
              <th className="py-1 pr-4 font-medium">Shell</th>
              <th className="py-1 pr-4 font-medium">Can log in</th>
              <th className="py-1 font-medium">Sudo group</th>
            </tr>
          </thead>
          <tbody className="text-[var(--zf-ink)]">
            {users.map((u) => (
              <tr key={u.name} className="border-t border-[var(--zf-hairline)]">
                <td className="py-1 pr-4">{u.name}</td>
                <td className="py-1 pr-4">{u.uid}</td>
                <td className="py-1 pr-4">{u.shell}</td>
                <td className="py-1 pr-4">{u.can_login ? 'yes' : 'no'}</td>
                <td className="py-1">{sudoers.has(u.name) ? 'yes' : 'no'}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {users.length === 0 && <p className="text-sm text-[var(--zf-muted)] py-2">No accounts to show.</p>}
      </div>
    </div>
  )
}

/** Packages and users as tables; the other kinds as the agent sent them. */
export default function GuestInventoryView({ inv }: { inv: GuestInventory }) {
  if (inv.kind === 'packages') return <Packages data={inv.inventory} />
  if (inv.kind === 'users') return <Users data={inv.inventory} />
  return (
    <pre className="text-xs text-[var(--zf-ink)] overflow-auto max-h-[28rem] whitespace-pre-wrap break-words">
      {JSON.stringify(inv.inventory, null, 2)}
    </pre>
  )
}
