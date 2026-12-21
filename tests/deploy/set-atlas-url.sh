#!/usr/bin/env bash
# Copyright 2026 Zyvor AI Labs · https://zyvor.dev
# SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
# Checks deploy/set-atlas-url.sh against a fake kubectl. Run: tests/deploy/set-atlas-url.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
script="$here/../../deploy/set-atlas-url.sh"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
pass=0; fail=0
check() { if [ "$2" = "$3" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: $1: want [$3] got [$2]"; fi; }

mkdir -p "$work/bin"
cat > "$work/bin/kubectl" <<'K'
#!/usr/bin/env bash
# Fake: prints $FAKE_LIVE_URL (or $FAKE_LIVE_TENANT when asked for ATLAS_TENANT_ID); fails when FAKE_NO_DEPLOY is set.
[ -n "${FAKE_NO_DEPLOY:-}" ] && exit 1
case "$*" in *ATLAS_TENANT_ID*) printf '%s' "${FAKE_LIVE_TENANT-}" ;; *) printf '%s' "${FAKE_LIVE_URL-}" ;; esac
K
chmod +x "$work/bin/kubectl"
export PATH="$work/bin:$PATH"

mk() { cat > "$work/m.yaml" <<'Y'
            - name: ATLAS_URL
              value: ""
            - name: ATLAS_TOKEN
Y
}
val() { grep -A1 -- '- name: ATLAS_URL' "$work/m.yaml" | tail -1 | sed 's/^ *value: //'; }
run() { "$script" "$work/m.yaml" 2>&1; }

mk; FAKE_LIVE_URL=http://atlas.a.svc:5110 run >/dev/null
check "keeps the live value" "$(val)" '"http://atlas.a.svc:5110"'

mk; FAKE_LIVE_URL=http://atlas.a.svc:5110 ATLAS_URL=https://other.example:5443 run >/dev/null
check "explicit value wins over the live one" "$(val)" '"https://other.example:5443"'

mk; FAKE_LIVE_URL=http://atlas.a.svc:5110 ATLAS_URL= run >/dev/null
check "explicit empty turns Atlas off" "$(val)" '""'

mk; FAKE_LIVE_URL= run >/dev/null
check "no live value leaves the manifest alone" "$(val)" '""'

mk; FAKE_NO_DEPLOY=1 run >/dev/null
check "first deploy (no Deployment) leaves the manifest alone" "$(val)" '""'

mk; FAKE_LIVE_URL='<no value>' run >/dev/null
check "a valueFrom entry is not taken as a URL" "$(val)" '""'

mk; out="$(ATLAS_URL='http://x"; rm -rf /' run || true)"
check "a hostile value is refused" "$(val)" '""'
case "$out" in *refusing*) pass=$((pass+1)) ;; *) fail=$((fail+1)); echo "FAIL: no refusal message: $out" ;; esac

mk; FAKE_LIVE_URL=http://atlas.a.svc:5110 run >/dev/null; FAKE_LIVE_URL=http://atlas.a.svc:5110 run >/dev/null
check "running twice is the same as once" "$(grep -c 'atlas.a.svc' "$work/m.yaml")" 1

tn() { grep -A1 -- '- name: ATLAS_TENANT_ID' "$work/m.yaml" | tail -1 | sed 's/^ *value: //'; }
U=http://atlas.a.svc:5110

mk; FAKE_LIVE_URL=$U FAKE_LIVE_TENANT=global run >/dev/null
check "keeps the live tenant id" "$(tn)" '"global"'
check "the tenant entry sits right after ATLAS_URL" "$(grep -A3 -- '- name: ATLAS_URL' "$work/m.yaml" | sed -n 3p | sed 's/^ *//')" '- name: ATLAS_TENANT_ID'
check "the token entry is still there" "$(grep -c -- '- name: ATLAS_TOKEN' "$work/m.yaml")" 1

mk; FAKE_LIVE_URL=$U FAKE_LIVE_TENANT=global ATLAS_TENANT_ID=acme run >/dev/null
check "explicit tenant wins over the live one" "$(tn)" '"acme"'

mk; FAKE_LIVE_URL=$U run >/dev/null
check "no tenant anywhere adds no entry" "$(grep -c ATLAS_TENANT_ID "$work/m.yaml")" 0

mk; FAKE_LIVE_URL=$U FAKE_LIVE_TENANT=global ATLAS_TENANT_ID="" run >/dev/null
check "explicit empty tenant removes it" "$(grep -c ATLAS_TENANT_ID "$work/m.yaml")" 0
check "removing it leaves ATLAS_URL intact" "$(val)" '"http://atlas.a.svc:5110"'

mk; FAKE_LIVE_URL=$U FAKE_LIVE_TENANT=global run >/dev/null; FAKE_LIVE_URL=$U FAKE_LIVE_TENANT=global run >/dev/null
check "running twice keeps one tenant entry" "$(grep -c -- '- name: ATLAS_TENANT_ID' "$work/m.yaml")" 1

mk; FAKE_LIVE_URL=$U FAKE_LIVE_TENANT='<no value>' run >/dev/null
check "a valueFrom tenant entry is not copied" "$(grep -c ATLAS_TENANT_ID "$work/m.yaml")" 0

mk; out="$(FAKE_LIVE_URL=$U ATLAS_TENANT_ID='x"; rm -rf /' run || true)"
check "a hostile tenant is refused and nothing is written" "$(grep -c ATLAS_TENANT_ID "$work/m.yaml")" 0
case "$out" in *refusing*) pass=$((pass+1)) ;; *) fail=$((fail+1)); echo "FAIL: no refusal for tenant: $out" ;; esac

echo "$pass passed, $fail failed"
[ "$fail" -eq 0 ]
