// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import type { AtlasDiscovered } from '../../api/atlas'

/** Shown on the Storage page when Atlas runs in this cluster but Zorvia is not connected to it. */
export default function AtlasDetected({ found }: { found: AtlasDiscovered }) {
  return (
    <div
      role="status"
      className="text-sm text-[var(--zf-ink)] bg-[var(--zf-surface)] border border-[var(--zf-hairline)] rounded px-3 py-2 space-y-1"
    >
      <p>
        <strong>Atlas found in this cluster</strong>
        {found.version ? ` (v${found.version})` : ''} at <code>{found.url}</code>. Zorvia is not
        connected to it yet.
        {!found.verified && ' It did not answer as Atlas just now, so check that it is running.'}
      </p>
      <p className="text-[var(--zf-muted)]">
        To connect: mint a service token in Atlas, store it as the <code>zorvia-atlas</code> Secret
        in <code>zorvia-system</code>, and set <code>ATLAS_URL={found.url}</code> (Helm:{' '}
        <code>atlas.url</code> and <code>atlas.tokenSecret</code>).
      </p>
    </div>
  )
}
