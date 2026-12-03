// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { CreateVMDisk } from '../api/vm'

/** A containerdisk reference: neither a blank disk nor an existing volume. */
export function isContainerDiskImage(image: string): boolean {
  const ref = image.trim()
  if (/^(blank|pvc|datavolume):/.test(ref)) return false
  return ref.includes('/') || ref.includes(':')
}

/**
 * The root disk for a create request that lists its disks. The list replaces the
 * `image` shorthand on the server, so the chosen image has to be repeated here;
 * the rules are the same as the server's.
 */
export function rootDisk(image: string, sizeGb: number): CreateVMDisk {
  const ref = image.trim()
  const disk = { name: 'rootdisk', size: `${sizeGb}Gi`, boot_order: 1 }
  if (ref.startsWith('blank:')) return { ...disk, size: ref.slice(6), source: { type: 'blank' } }
  if (ref.startsWith('pvc:')) return { ...disk, source: { type: 'pvc', name: ref.slice(4) } }
  if (ref.startsWith('datavolume:')) {
    return { ...disk, source: { type: 'dataVolume', name: ref.slice(11) } }
  }
  if (isContainerDiskImage(ref)) return { ...disk, source: { type: 'containerDisk', image: ref } }
  return { ...disk, source: { type: 'blank' } }
}
