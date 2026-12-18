#!/usr/bin/env bash
# Runs the gen-cert init-container script from the plain manifests against temp directories and
# checks that the HTTPS certificate is stable across "pod restarts". Needs bash, python3 (PyYAML), openssl.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
FAIL=0
ok()  { echo "  ok   $*"; }
bad() { echo "  FAIL $*"; FAIL=1; }

extract() { # manifest -> script on stdout
  python3 - "$1" <<'PY'
import sys, yaml
for d in yaml.safe_load_all(open(sys.argv[1])):
    if d and d.get("kind") == "Deployment":
        ic = d["spec"]["template"]["spec"]["initContainers"][0]
        assert ic["name"] == "gen-cert"
        print(ic["args"][0])
PY
}

fp() { openssl x509 -in "$1" -noout -fingerprint -sha256; }

for manifest in deploy/k3s-zorvia-web.yaml deploy/k8s.yaml; do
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

  before="$(fp "$T/data/tls/tls.crt")"
  openssl req -x509 -nodes -days 30 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 \
    -keyout "$T/in/tls.key" -out "$T/in/tls.crt" -subj "/CN=bring-your-own" 2>/dev/null
  out="$(run "")"
  [ "$(fp "$T/in/tls.crt")" = "$(fp "$T/out/tls.crt")" ] && [ "$before" = "$(fp "$T/data/tls/tls.crt")" ] \
    && ok "zorvia-tls Secret wins and the persisted certificate is left alone" || bad "Secret not used"
  rm -rf "$T"; trap - EXIT
done

[ "$FAIL" = 0 ] && echo "all TLS init checks passed" || { echo "TLS init checks FAILED"; exit 1; }
