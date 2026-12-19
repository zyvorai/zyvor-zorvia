// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

/** A backup of a VM with no PVC/DataVolume-backed disks finishes "completed" but holds only the VM's
 *  configuration. The API flags it with `warning`; the console shows it as empty rather than a good backup. */
export interface BackupLike {
  status: string
  warning?: string | null
}

export function isEmptyBackup(b: BackupLike): boolean {
  return b.status === 'completed' && !!b.warning
}

/** `status` picks the badge colour; `label` is the text shown. */
export function backupBadge(b: BackupLike): { status: string; label?: string } {
  return isEmptyBackup(b) ? { status: 'warning', label: 'No disk data' } : { status: b.status }
}
