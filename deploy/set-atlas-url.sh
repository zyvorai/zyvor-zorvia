#!/usr/bin/env bash
# Copyright 2026 Zyvor AI Labs · https://zyvor.dev
# SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
#
# Carry ATLAS_URL into the manifests a deploy is about to apply.
#
# The manifests ship with `ATLAS_URL: ""` (Atlas off). Applying them as they are would switch Atlas
# off again on every redeploy, and on k3s the auto-deploy file reverts any `kubectl set env` too.
# This fills the value in first:
#
#   ATLAS_URL=<url> set by the caller  -> use it (set it empty to turn Atlas off)
#   ATLAS_URL not set                  -> keep what the running zorvia-api Deployment has
#   no Deployment yet, or no value     -> leave the manifests alone
#
# Usage: deploy/set-atlas-url.sh FILE...
# Reads: ATLAS_URL, SUDO (prefix for kubectl, default none), KUBECONFIG, ZORVIA_NAMESPACE.

set -euo pipefail

[ "$#" -gt 0 ] || { echo "usage: $0 FILE..." >&2; exit 2; }

NS="${ZORVIA_NAMESPACE:-zorvia-system}"
KCFG="${KUBECONFIG:-/etc/rancher/k3s/k3s.yaml}"

live_value() {
    # shellcheck disable=SC2086  # SUDO is intentionally a word list (e.g. "sudo -n")
    ${SUDO:-} env "KUBECONFIG=$KCFG" kubectl -n "$NS" get deployment zorvia-api \
        -o go-template='{{range .spec.template.spec.containers}}{{range .env}}{{if eq .name "ATLAS_URL"}}{{.value}}{{end}}{{end}}{{end}}' \
        2>/dev/null || true
}

if [ "${ATLAS_URL+set}" = set ]; then
    url="$ATLAS_URL"
    source="ATLAS_URL given"
else
    url="$(live_value)"
    source="kept from the running Deployment"
    # `<no value>` is what the template prints for an entry that has no literal value.
    case "$url" in http://* | https://*) ;; *) url="" ;; esac
    if [ -z "$url" ]; then
        echo "atlas: no ATLAS_URL to keep; manifests left as they are"
        exit 0
    fi
fi

# The value goes into YAML and a sed replacement: allow only what a URL needs.
if [ -n "$url" ] && ! printf '%s' "$url" | grep -Eq '^https?://[A-Za-z0-9._:/-]+$'; then
    echo "atlas: refusing ATLAS_URL '$url' (expected http(s)://host[:port][/path])" >&2
    exit 1
fi

for f in "$@"; do
    [ -f "$f" ] || { echo "atlas: $f not found" >&2; exit 1; }
    # The value is on the line after `- name: ATLAS_URL`.
    sed -i.atlasbak "/- name: ATLAS_URL/{n;s|value: \".*\"|value: \"$url\"|;}" "$f"
    rm -f "$f.atlasbak"
    grep -A1 -- '- name: ATLAS_URL' "$f" | grep -qF "value: \"$url\"" \
        || { echo "atlas: could not set ATLAS_URL in $f" >&2; exit 1; }
done

if [ -n "$url" ]; then
    echo "atlas: ATLAS_URL=$url ($source)"
else
    echo "atlas: ATLAS_URL cleared ($source): Atlas off"
fi
