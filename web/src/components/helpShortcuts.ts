// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPod|iPad/i.test(navigator.platform)
const modKey = isMac ? '⌘' : 'Ctrl'

import { GO_SHORTCUTS } from './navShortcuts'

export const helpShortcuts: { keys: string[]; description: string }[] = [
  { keys: [modKey, 'K'], description: 'Command palette' },
  ...GO_SHORTCUTS.map((g) => ({ keys: ['g', g.key], description: g.description })),
  { keys: ['/'], description: 'Focus the page filter' },
  { keys: ['?'], description: 'Help (shortcuts & about)' },
]
