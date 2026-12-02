// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

/**
 * "g then key" navigation shortcuts. Single source of truth for both the key handler in
 * ConsoleLayout and the help dialog, so the help can never advertise a shortcut that does nothing.
 */
export const GO_SHORTCUTS: { key: string; path: string; description: string }[] = [
  { key: 'd', path: '/app', description: 'Go to Dashboard' },
  { key: 'v', path: '/app/vms', description: 'Go to Virtual Machines' },
  { key: 'c', path: '/app/create', description: 'Create VM' },
  { key: 'f', path: '/app/favorites', description: 'Go to Favorites' },
  { key: 's', path: '/app/storage', description: 'Go to Storage' },
  { key: 'n', path: '/app/network-policies', description: 'Go to Network Policies' },
  { key: 'b', path: '/app/backups', description: 'Go to Backups' },
  { key: 'i', path: '/app/disk-images', description: 'Go to Disk Images' },
  { key: 'p', path: '/app/pods', description: 'Go to Pods' },
  { key: 'a', path: '/app/alerts', description: 'Go to Alerts' },
  { key: 'l', path: '/app/events', description: 'Go to Event Stream' },
  { key: 'w', path: '/app/windows', description: 'Go to Windows machines' },
]

/** Focus the page's filter/search box; returns whether one was found. */
export function focusPageFilter(root: ParentNode = document): boolean {
  const el = root.querySelector<HTMLInputElement>(
    'main input[type="search"], main input[type="text"][placeholder*="ilter" i], main input[type="text"][placeholder*="earch" i]',
  )
  if (!el) return false
  el.focus()
  el.select()
  return true
}
