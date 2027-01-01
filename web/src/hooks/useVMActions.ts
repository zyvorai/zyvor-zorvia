// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { useCallback } from 'react'
import { startVM, stopVM, restartVM, pauseVM, resumeVM, deleteVM, disksLeftNote } from '../api/vm'
import { useToastContext } from '../contexts/ToastContext'
import { toastFailure } from '../utils/toastError'
import { usePermissions } from './usePermissions'
import { useStopConfirm } from './useStopConfirm'
import { type VMKey } from '../utils/vmRef'

export function useVMActions(vmName: VMKey, onSuccess?: () => void) {
  const toast = useToastContext()
  const { canWrite } = usePermissions()
  const { confirmStop, confirmRestart, stopDialog } = useStopConfirm()

  const performAction = useCallback(async (
    action: (name: VMKey) => Promise<unknown>,
    actionName: string,
  ) => {
    if (!canWrite) {
      toast.error('You do not have permission to perform this action')
      return
    }
    try {
      await action(vmName)
      toast.success(`VM '${vmName}' ${actionName} successfully`)
      onSuccess?.()
    } catch (error) {
      toastFailure(toast, `Failed to ${actionName} VM '${vmName}'`, error)
    }
  }, [vmName, onSuccess, toast, canWrite])

  return {
    handleStart: useCallback(() => performAction(startVM, 'started'), [performAction]),
    handleStop: useCallback(async () => {
      if (canWrite && !(await confirmStop([vmName]))) return
      await performAction(stopVM, 'stopped')
    }, [canWrite, confirmStop, vmName, performAction]),
    stopDialog,
    handleRestart: useCallback(async () => {
      if (canWrite && !(await confirmRestart(vmName))) return
      await performAction(restartVM, 'restarted')
    }, [canWrite, confirmRestart, vmName, performAction]),
    handlePause: useCallback(() => performAction(pauseVM, 'paused'), [performAction]),
    handleResume: useCallback(() => performAction(resumeVM, 'resumed'), [performAction]),
    handleDelete: useCallback(
      (deleteDisks = false) =>
        performAction(async (n) => {
          const note = disksLeftNote([await deleteVM(n, deleteDisks)])
          if (note) toast.info(note.trim())
        }, 'deleted'),
      [performAction, toast],
    ),
  }
}
