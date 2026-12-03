// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { formatUserError } from './apiError'
import { ZORVIA_HELP } from '../config/zyvorHelp'

const PRODUCT = ZORVIA_HELP.name

/** Contextual hints for ErrorBanner based on error text or stable codes. */
export function hintsForError(err: unknown, domain?: 'vm' | 'storage' | 'network' | 'auth'): string[] {
  const msg = formatUserError(err).toLowerCase()
  const hints: string[] = []

  if (domain === 'storage' || msg.includes('storage') || msg.includes('pool') || msg.includes('volume')) {
    hints.push(
      'Check the claims and classes in the cluster: kubectl get pvc,storageclass',
      `Confirm the ${PRODUCT} service account may list them`,
    )
  }

  if (domain === 'network' || msg.includes('network') || msg.includes('bridge')) {
    hints.push(
      'Check the objects in the cluster: kubectl get networkpolicy,service',
      `Confirm the ${PRODUCT} service account may read networking resources`,
    )
  }

  if (
    domain === 'auth' ||
    msg.includes('unauthorized') ||
    msg.includes('authentication') ||
    msg.includes('forbidden') ||
    msg.includes('permission')
  ) {
    hints.push(
      'Sign out and sign in again if your session expired',
      'Confirm your account has the required role for this action',
    )
  }

  if (domain === 'vm' || msg.includes('not found') || msg.includes('vm ')) {
    hints.push(
      `Refresh the VM list — the VM may have been removed outside ${PRODUCT}`,
      `Confirm ${PRODUCT} can reach the Kubernetes API and KubeVirt is installed`,
    )
  }

  if (hints.length === 0) {
    hints.push(
      `Confirm ${PRODUCT} can reach the Kubernetes API (see the server log)`,
      'Check API reachability at /health',
      'Verify your session has not expired',
    )
  }

  return hints
}
