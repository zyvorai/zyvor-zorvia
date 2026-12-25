// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { AppTemplate, EnvEntry } from '../api/apps'
import type { PodSummary } from '../api/pods'

/** Defaults shown in the create form (the server applies the same ones). */
export const TEMPLATES: Record<
  AppTemplate,
  { label: string; image: string; port: number | ''; volumeGb: number; maxReplicas: number; note: string }
> = {
  nginx: {
    label: 'nginx',
    image: 'nginx:1.27-alpine',
    port: 80,
    volumeGb: 0,
    maxReplicas: 20,
    note: 'A volume replaces the web root, which starts empty.',
  },
  redis: {
    label: 'Redis',
    image: 'redis:7.4-alpine',
    port: 6379,
    volumeGb: 1,
    maxReplicas: 1,
    note: 'Password protected. Single instance; without a volume the data is lost on restart.',
  },
  postgres: {
    label: 'PostgreSQL',
    image: 'postgres:17-alpine',
    port: 5432,
    volumeGb: 5,
    maxReplicas: 1,
    note: 'Single instance, volume required. Changing the major version does not migrate the data.',
  },
  custom: {
    label: 'Custom image',
    image: '',
    port: '',
    volumeGb: 0,
    maxReplicas: 20,
    note: 'With a volume, every replica gets its own separate copy.',
  },
}

/** Lifetimes the server accepts, in hours. */
export const KEEP_HOURS = [1, 2, 24] as const

export const hoursLabel = (h: number) => (h === 1 ? '1 hour' : `${h} hours`)

/** `1d 2h`, `1h 05m`, `12m`; under a minute (or past) is `under 1m`. */
export function timeLeft(expiresAt: string, now: number = Date.now()): string {
  const minutes = Math.floor((Date.parse(expiresAt) - now) / 60_000)
  if (!(minutes >= 1)) return 'under 1m'
  const d = Math.floor(minutes / 1440)
  const h = Math.floor((minutes % 1440) / 60)
  const m = minutes % 60
  if (d) return `${d}d ${h}h`
  return h ? `${h}h ${String(m).padStart(2, '0')}m` : `${m}m`
}

/** `KEY=value` per line; blank lines and `#` comments are ignored. */
export function parseEnv(text: string): { env: EnvEntry[]; error: string | null } {
  const env: EnvEntry[] = []
  for (const [i, raw] of text.split('\n').entries()) {
    const line = raw.replace(/\r$/, '')
    if (!line.trim() || line.trim().startsWith('#')) continue
    const eq = line.indexOf('=')
    const name = line.slice(0, eq).trim()
    if (eq < 0 || !/^[A-Za-z_.-][A-Za-z0-9_.-]*$/.test(name)) {
      return { env: [], error: `Line ${i + 1}: expected KEY=value` }
    }
    if (env.some((e) => e.name === name)) return { env: [], error: `${name} is set twice` }
    env.push({ name, value: line.slice(eq + 1) })
  }
  return { env, error: null }
}

export const formatEnv = (env: EnvEntry[]) => env.map((e) => `${e.name}=${e.value}`).join('\n')

/** Multi-line values cannot round-trip through the text editor. */
export const hasMultilineEnv = (env: EnvEntry[]) => env.some((e) => e.value.includes('\n'))

/** Deleting a KubeVirt launcher pod powers off the VM inside it. */
export function isVmLauncherPod(pod: Pick<PodSummary, 'name' | 'owner_kind'>): boolean {
  return pod.owner_kind === 'VirtualMachineInstance' || pod.name.startsWith('virt-launcher-')
}
