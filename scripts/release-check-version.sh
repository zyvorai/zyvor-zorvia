#!/usr/bin/env bash
# Fails unless Cargo.toml, the Helm chart and the web console all carry one version.
# Usage: scripts/release-check-version.sh [version]   (default: the version in Cargo.toml)
# The release passes the tag without its "v"; the dry run passes nothing.
set -euo pipefail
cd "$(dirname "$0")/.."

v="${1-$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)}"
[ -n "$v" ] || { echo "no version given and none found in Cargo.toml" >&2; exit 1; }
grep -qxF "version = \"${v}\"" Cargo.toml || { echo "Cargo.toml version is not ${v}" >&2; exit 1; }
grep -qxF "version: ${v}" charts/zorvia/Chart.yaml || { echo "chart version is not ${v}" >&2; exit 1; }
grep -qxF "appVersion: \"${v}\"" charts/zorvia/Chart.yaml || { echo "chart appVersion is not ${v}" >&2; exit 1; }
grep -qxF "  \"version\": \"${v}\"," web/package.json || { echo "web/package.json version is not ${v}" >&2; exit 1; }
echo "$v"
