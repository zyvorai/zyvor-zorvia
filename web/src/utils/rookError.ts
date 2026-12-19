// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

export interface RookLoadProblem {
  headline: string
  hints: string[]
  /** The server's own words, for the "technical details" part of the banner. */
  technicalDetail: string
}

/** Turn the API's raw failure into something a person can act on. Without Rook-Ceph (or without
 *  Zorvia's access to it) the Kubernetes API answers Forbidden or NotFound for the CephCluster;
 *  that is a setup state, not a fault, so it must not read like a crash. */
export function describeRookLoadError(message: string, namespace: string): RookLoadProblem {
  const text = message.trim()
  const aboutRook = /ceph\.rook\.io|cephcluster/i.test(text)
  const unavailable = /forbidden|not ?found|could not find the requested resource/i.test(text)
  if (aboutRook && unavailable) {
    return {
      headline: `Rook-Ceph is not available to Zorvia in the "${namespace}" namespace.`,
      hints: [
        'If you do not use Rook-Ceph, you can ignore this page.',
        `Otherwise check that Rook is installed in "${namespace}" and that Zorvia's service account may read cephclusters.ceph.rook.io.`,
      ],
      technicalDetail: text,
    }
  }
  return { headline: text, hints: [], technicalDetail: '' }
}
