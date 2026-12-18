#!/usr/bin/env bash
# Runs the gen-cert init-container script from every install path against temp directories and
# checks that the HTTPS certificate is stable across "pod restarts". Needs bash, python3 and openssl
# (no PyYAML: the script is cut out of the files as text, which also works for the Helm template).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
MANIFESTS="deploy/k3s-zorvia-web.yaml deploy/k8s.yaml charts/zorvia/templates/deployment.yaml"
FAIL=0
ok()  { echo "  ok   $*"; }
bad() { echo "  FAIL $*"; FAIL=1; }

extract() { # file -> the gen-cert init script on stdout (the literal block under its "args: - |")
  python3 - "$1" <<'PY'
import sys
lines = open(sys.argv[1]).read().split("\n")
i = next(n for n, l in enumerate(lines) if l.strip() == "- name: gen-cert")
i = next(n for n in range(i, len(lines)) if lines[n].strip() == "args:")
assert lines[i + 1].strip() == "- |", "gen-cert args is not a literal block"
indent = len(lines[i + 2]) - len(lines[i + 2].lstrip())
out = []
for l in lines[i + 2:]:
    if l.strip() and len(l) - len(l.lstrip()) < indent:
        break
    out.append(l[indent:] if l.strip() else "")
print("\n".join(out).rstrip("\n"))
PY
}

fp() { openssl x509 -in "$1" -noout -fingerprint -sha256; }

echo "== the script is identical in every install path"
first=""
for m in $MANIFESTS; do
  s="$(extract "$ROOT/$m")"
  if [ -z "$first" ]; then first="$s"; ref="$m"
  elif [ "$s" = "$first" ]; then ok "$m matches $ref"
  else bad "$m differs from $ref"; fi
done

for manifest in $MANIFESTS; do
  echo "== $manifest"
  T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
  extract "$ROOT/$manifest" > "$T/init.sh"
  run() { TLS_DATA_DIR="$T/data" TLS_OUT_DIR="$T/out" TLS_IN_DIR="$T/in" EXPOSE_HOST="${1-}" sh "$T/init.sh" 2>&1; }
  mkdir -p "$T/data" "$T/in"

  out="$(run "")"; f1="$(fp "$T/out/tls.crt")"
  echo "$out" | grep -q "generated a new certificate" && ok "first start generates" || bad "first start did not generate: $out"
  [ "$(stat -c %a "$T/out/tls.key" 2>/dev/null || stat -f %Lp "$T/out/tls.key")" = 600 ] && ok "key is 0600" || bad "key mode"

  out="$(run "")"; f2="$(fp "$T/out/tls.crt")"
  echo "$out" | grep -q "reusing the persisted certificate" && [ "$f1" = "$f2" ] && ok "restart reuses the same certificate" || bad "restart changed the certificate"

  out="$(run "203.0.113.7")"; f3="$(fp "$T/out/tls.crt")"
  [ "$f2" != "$f3" ] && openssl x509 -in "$T/out/tls.crt" -noout -ext subjectAltName | grep -q "203.0.113.7" \
    && ok "new host regenerates with the host in the SAN" || bad "host change not applied"
  run "203.0.113.7" >/dev/null; f4="$(fp "$T/out/tls.crt")"
  [ "$f3" = "$f4" ] && ok "same host keeps the certificate" || bad "same host regenerated"

  run "__ZORVIA_EXPOSE_HOST__" >/dev/null; f5="$(fp "$T/out/tls.crt")"
  [ "$f4" = "$f5" ] && ok "unfilled placeholder is ignored" || bad "placeholder treated as a host"

  rm -f "$T/data/tls/"*
  openssl req -x509 -nodes -days 10 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 \
    -keyout "$T/data/tls/tls.key" -out "$T/data/tls/tls.crt" -subj "/CN=old" 2>/dev/null
  fold="$(fp "$T/data/tls/tls.crt")"
  out="$(run "")"; fnew="$(fp "$T/out/tls.crt")"
  [ "$fold" != "$fnew" ] && ok "certificate expiring within 30 days is replaced" || bad "near-expiry certificate was reused"

  rm -f "$T/data/tls/"*
  out="$(SAN_BASE="DNS:my-release,DNS:localhost" TLS_DATA_DIR="$T/data" TLS_OUT_DIR="$T/out" TLS_IN_DIR="$T/in" EXPOSE_HOST="" sh "$T/init.sh" 2>&1)"
  openssl x509 -in "$T/out/tls.crt" -noout -ext subjectAltName | grep -q "my-release" \
    && ok "SAN_BASE from the environment sets the names (how the chart passes its service name)" || bad "SAN_BASE ignored"

  before="$(fp "$T/data/tls/tls.crt")"
  openssl req -x509 -nodes -days 30 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 \
    -keyout "$T/in/tls.key" -out "$T/in/tls.crt" -subj "/CN=bring-your-own" 2>/dev/null
  out="$(run "")"
  [ "$(fp "$T/in/tls.crt")" = "$(fp "$T/out/tls.crt")" ] && [ "$before" = "$(fp "$T/data/tls/tls.crt")" ] \
    && ok "zorvia-tls Secret wins and the persisted certificate is left alone" || bad "Secret not used"
  rm -rf "$T"; trap - EXIT
done

[ "$FAIL" = 0 ] && echo "all TLS init checks passed" || { echo "TLS init checks FAILED"; exit 1; }
