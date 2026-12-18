// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { PortForwardError } from '../api/vm'

const WELL_KNOWN: Record<number, string> = { 22: 'SSH', 5900: 'VNC', 3389: 'RDP' }

function label(e: PortForwardError): string {
  const name = WELL_KNOWN[e.guest_port]
  return name ? `${name} (${e.guest_port})` : `port ${e.guest_port}/${e.protocol}`
}

/**
 * The server creates the VM first and exposes ports afterwards, so a failed expose still answers
 * "created". Turn the failures it reports into one message for the user, or null when there are none.
 */
export function portForwardWarning(vmName: string, errors: PortForwardError[] | undefined): string | null {
  if (!errors || errors.length === 0) return null
  const what = errors.map((e) => `${label(e)}: ${e.message}`).join(' ')
  const noun = errors.length === 1 ? 'a port' : `${errors.length} ports`
  return `VM '${vmName}' was created, but ${noun} could not be exposed. ${what}`
}
