#!/usr/bin/env bash
# Writes SHA256SUMS for the release assets and checks them the way a downloader would:
# every asset in one flat directory, then `sha256sum -c SHA256SUMS`.
# Run from the repository root after downloading the build artifacts into dist/
# (dist/<artifact>/<file>) and image-digest.txt into the root.
set -euo pipefail

bin=dist/zorvia-linux-amd64/zorvia-linux-amd64
[ -s "$bin" ] || { echo "missing release asset: $bin" >&2; exit 1; }
grep -qE '@sha256:[0-9a-f]{64}$' image-digest.txt || { echo "image-digest.txt is missing or holds no digest" >&2; exit 1; }

# Names without directories: release assets are downloaded side by side.
(cd "$(dirname "$bin")" && sha256sum "$(basename "$bin")") > SHA256SUMS
cat SHA256SUMS

check="$(mktemp -d)"
trap 'rm -rf "$check"' EXIT
cp "$bin" SHA256SUMS "$check"/
(cd "$check" && sha256sum -c SHA256SUMS)
