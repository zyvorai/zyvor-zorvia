// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useCallback, useEffect, useState } from 'react'
import { CheckCircle2, Circle, HelpCircle, Loader2 } from 'lucide-react'
import { getHotplugReadiness, enableHotplugGate, type HotplugReadiness } from '../../api/nicSetup'
import { useToastContext } from '../../contexts/ToastContext'
import { useConfirm } from '../../hooks/useConfirm'
import { usePermissions } from '../../hooks/usePermissions'
import ConfirmDialog from '../../components/ConfirmDialog'
import CopyButton from '../../components/CopyButton'
import { toastFailure } from '../../utils/toastError'
import { outstandingSteps, stepHint } from '../../utils/nicReadiness'

/** Shown above the NIC controls while the cluster is not set up for NIC hotplug. */
export default function NicReadiness() {
  const toast = useToastContext()
  const { canAdmin } = usePermissions()
  const { confirmState, confirm, cancel } = useConfirm()
  const [readiness, setReadiness] = useState<HotplugReadiness | null>(null)
  const [enabling, setEnabling] = useState(false)

  const load = useCallback(async () => {
    try {
      setReadiness(await getHotplugReadiness())
    } catch {
      setReadiness(null) // the attach call reports its own error; the panel is only a hint
    }
  }, [])
  useEffect(() => {
    void load()
  }, [load])

  if (!readiness || readiness.ready) return null

  const enable = async () => {
    const ok = await confirm(
      'Enable NIC hotplug',
      'This turns on the HotplugNICs feature gate in the KubeVirt configuration. It is a cluster-wide setting: it applies to every VM on this cluster, including other projects sharing it. It is recorded in the audit log.',
      { confirmLabel: 'Enable', variant: 'warning' },
    )
    if (!ok) return
    setEnabling(true)
    try {
      const r = await enableHotplugGate()
      toast.success(r.changed ? 'HotplugNICs feature gate enabled' : 'HotplugNICs was already enabled')
      await load()
    } catch (err) {
      toastFailure(toast, 'Could not enable the feature gate', err)
    } finally {
      setEnabling(false)
    }
  }

  return (
    <div className="mb-3 rounded-lg border border-[var(--zf-hairline)] bg-[var(--zf-surface)] p-3 text-xs space-y-2" data-testid="nic-readiness">
      <p className="text-[var(--zf-ink)] font-medium">This cluster needs setting up before NICs can be hotplugged</p>
      <ul className="space-y-2">
        {readiness.steps.map((step) => {
          const hint = stepHint(step, canAdmin)
          const Icon = step.done ? CheckCircle2 : step.unknown ? HelpCircle : Circle
          return (
            <li key={step.id} className="space-y-1">
              <div className="flex items-center gap-2 text-[var(--zf-ink)]">
                <Icon className={`w-3.5 h-3.5 shrink-0 ${step.done ? 'text-[var(--zs-ok)]' : 'text-[var(--zf-muted)]'}`} aria-hidden="true" />
                <span>{step.title}</span>
                {hint === 'enable' && (
                  <button type="button" onClick={enable} disabled={enabling} className="zf-btn zf-btn-primary zf-btn-sm ml-auto">
                    {enabling && <Loader2 className="w-3.5 h-3.5 animate-spin" />}
                    Enable
                  </button>
                )}
              </div>
              {hint === 'unknown' && <p className="pl-5 text-[var(--zf-muted)]">Zorvia is not allowed to check this. Ask a cluster administrator.</p>}
              {hint === 'run-command' && step.command && (
                <div className="pl-5 flex items-start gap-1.5">
                  <code className="font-mono break-all text-[var(--zf-muted)]">{step.command}</code>
                  <CopyButton iconOnly text={step.command} successMessage="Command copied" />
                </div>
              )}
              {hint === 'run-command' && !step.command && !step.done && (
                <p className="pl-5 text-[var(--zf-muted)]">Ask a cluster administrator to enable the HotplugNICs feature gate.</p>
              )}
            </li>
          )
        })}
      </ul>
      {outstandingSteps(readiness).some((s) => s.id === 'multus') && (
        <p className="text-[var(--zf-muted)]">Multus runs on every node with cluster-wide privileges, so an administrator installs it with the command above; Zorvia does not.</p>
      )}
      {confirmState && (
        <ConfirmDialog
          title={confirmState.title}
          message={confirmState.message}
          confirmLabel={confirmState.confirmLabel ?? 'Enable'}
          variant={confirmState.variant ?? 'warning'}
          requireText={confirmState.requireText}
          onConfirm={confirmState.onConfirm}
          onCancel={cancel}
        />
      )}
    </div>
  )
}
