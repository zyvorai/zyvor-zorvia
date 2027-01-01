// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useState } from 'react'
import { Cloud, Loader2 } from 'lucide-react'
import type { VM } from '../../api/vm'
import { configureCloudInit } from '../../api/cloudInit'
import ErrorBanner from '../../components/ErrorBanner'
import { TerminalTextarea } from '../../components/AppleTerminalFrame'
import { formatUserError } from '../../utils/apiError'
import { toastFailure } from '../../utils/toastError'
import { useToastContext } from '../../contexts/ToastContext'
import { usePermissions } from '../../hooks/usePermissions'
import { ZYVOR_AGENT_INSTALL } from '../../utils/guestAgentInstall'
import { vmKey } from '../../utils/vmRef'

// Installs the Zyvor guest agent, falling back to qemu-guest-agent. The guest downloads it
// from the pinned GitHub release, so it needs outbound HTTPS.
function buildDefaultUserData(): string {
  return `#cloud-config
users:
  - name: admin
    sudo: ALL=(ALL) NOPASSWD:ALL
    shell: /bin/bash
runcmd:
  - |
    ${ZYVOR_AGENT_INSTALL}
`
}

export default function CloudInitTab({ vm }: { vm: VM }) {
  const toast = useToastContext()
  const { canWrite } = usePermissions()
  const [instanceId, setInstanceId] = useState(vm.name)
  const [hostname, setHostname] = useState(vm.name)
  const [userData, setUserData] = useState(buildDefaultUserData)
  const [networkConfig, setNetworkConfig] = useState('')
  const [submitError, setSubmitError] = useState<string | null>(null)
  const [saving, setSaving] = useState(false)

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    if (!canWrite) return
    setSaving(true)
    setSubmitError(null)
    try {
      await configureCloudInit(vmKey(vm), {
        instance_id: instanceId.trim(),
        hostname: hostname.trim(),
        user_data: userData.trim() || null,
        network_config: networkConfig.trim()
          ? (JSON.parse(networkConfig) as Record<string, unknown>)
          : null,
      })
      toast.success(
        vm.state === 'running'
          ? 'Cloud-init settings saved — restart the VM to apply them'
          : 'Cloud-init settings saved — will apply on next start',
      )
    } catch (err) {
      const msg = formatUserError(err)
      setSubmitError(msg)
      toastFailure(toast, 'Failed to configure cloud-init', err)
    } finally {
      setSaving(false)
    }
  }

  return (
    <div className="w-full space-y-4">
      {!canWrite && (
        <p className="text-sm text-[var(--zf-warning)] bg-[var(--zf-warning)]/10 border border-[var(--zf-warning)]/20 rounded-lg px-3 py-2">
          Viewer accounts cannot configure cloud-init.
        </p>
      )}

      {submitError && (
        <ErrorBanner title="Could not configure cloud-init" headline={submitError} />
      )}

      <form onSubmit={handleSubmit} className="bg-[var(--zf-canvas)] rounded-xl border border-[var(--zf-hairline)] p-5 space-y-4">
        <div className="flex items-center gap-2 text-sm font-medium text-[var(--zf-ink)]">
          <Cloud className="w-4 h-4 text-sky-400" />
          NoCloud datasource
        </div>

        <p className="text-xs text-[var(--zf-muted)] -mt-2">
          Hostname and, from User data, any <code className="text-[var(--zf-muted)]">ssh_authorized_keys</code>,{' '}
          <code className="text-[var(--zf-muted)]">packages</code>, <code className="text-[var(--zf-muted)]">runcmd</code>, and{' '}
          <code className="text-[var(--zf-muted)]">write_files</code> are applied on this VM's next (re)start. Instance ID
          and Network config below are not currently applied to a live guest.
        </p>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div>
            <label className="block text-xs text-[var(--zf-muted)] mb-1">Instance ID</label>
            <input
              value={instanceId}
              onChange={(e) => setInstanceId(e.target.value)}
              disabled={!canWrite}
              className="w-full bg-[var(--zf-surface)] border border-[var(--zf-hairline)] rounded-lg px-3 py-2 text-sm text-[var(--zf-ink)] disabled:opacity-50"
              required
            />
          </div>
          <div>
            <label className="block text-xs text-[var(--zf-muted)] mb-1">Hostname</label>
            <input
              value={hostname}
              onChange={(e) => setHostname(e.target.value)}
              disabled={!canWrite}
              className="w-full bg-[var(--zf-surface)] border border-[var(--zf-hairline)] rounded-lg px-3 py-2 text-sm text-[var(--zf-ink)] disabled:opacity-50"
              required
            />
          </div>
        </div>

        <div>
          <label className="block text-xs text-[var(--zf-muted)] mb-1.5">User data (cloud-config YAML)</label>
          <TerminalTextarea
            title="user-data — cloud-config"
            value={userData}
            onChange={(e) => setUserData(e.target.value)}
            disabled={!canWrite}
            rows={14}
          />
        </div>

        <div>
          <label className="block text-xs text-[var(--zf-muted)] mb-1.5">Network config (JSON, optional)</label>
          <TerminalTextarea
            title="network-config — JSON"
            value={networkConfig}
            onChange={(e) => setNetworkConfig(e.target.value)}
            disabled={!canWrite}
            rows={6}
            placeholder='{"version": 2, "ethernets": { ... }}'
          />
        </div>

        <button
          type="submit"
          disabled={!canWrite || saving}
          className="zf-btn zf-btn-primary zf-btn-sm"
        >
          {saving && <Loader2 className="w-4 h-4 animate-spin" />}
          Generate and attach ISO
        </button>
      </form>
    </div>
  )
}
