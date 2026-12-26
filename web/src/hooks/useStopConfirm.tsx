// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useCallback } from 'react'
import { createPortal } from 'react-dom'
import ConfirmDialog from '../components/ConfirmDialog'
import { useConfirm } from './useConfirm'

/** Asks before shutting machines down. Render `stopDialog` wherever the hook is used. */
export function useStopConfirm() {
  const { confirmState, confirm, cancel } = useConfirm()

  const confirmStop = useCallback(
    (names: string[]) => {
      const one = names.length === 1
      const what = one ? `VM '${names[0]}'` : `${names.length} VMs (${names.join(', ')})`
      return confirm(
        one ? 'Stop Virtual Machine' : `Stop ${names.length} Virtual Machines`,
        `Stop ${what}? Anything running inside ${one ? 'it' : 'them'} is shut down until you start ${one ? 'it' : 'them'} again.`,
        { confirmLabel: 'Stop', variant: 'warning' },
      )
    },
    [confirm],
  )

  // In a portal, and keeping clicks to itself, so a table row or card around the button does not react.
  const stopDialog = confirmState
    ? createPortal(
        <div onClick={(e) => e.stopPropagation()} onDoubleClick={(e) => e.stopPropagation()}>
          <ConfirmDialog {...confirmState} onCancel={cancel} />
        </div>,
        document.body,
      )
    : null

  return { confirmStop, stopDialog }
}
