#!/usr/bin/env bash
# Copyright 2027 Zyvor AI Labs · https://zyvor.dev
# SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
# Checks that the k3s step of deploy/remote-deploy.sh --bootstrap never installs over an
# existing cluster. The step is cut out of the script and run against fake tools.
# Run: tests/deploy/bootstrap-k3s.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
script="$here/../../deploy/remote-deploy.sh"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
pass=0; fail=0
check() { if [ "$2" = "$3" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: $1: want [$3] got [$2]"; fi; }

mkdir -p "$work/bin"
fake() { printf '#!/usr/bin/env bash\n%s\n' "$2" > "$work/bin/$1"; chmod +x "$work/bin/$1"; }
fake curl 'echo "echo installed >> \"$FAKE_DIR/installed\""'
fake kubectl '[ -n "${FAKE_READY:-}" ]'
fake pgrep 'exit 1'
fake sleep 'exit 0'
fake ip 'exit 0'
fake systemctl 'case "$*" in list-unit-files*) [ -z "${FAKE_AGENT:-}" ] || echo "k3s-agent.service enabled" ;; *) exit 1 ;; esac'

# Everything from the top of the remote script up to the Cilium step, with the host paths moved under $work.
awk '/<<.REMOTE./ && !seen {on=1; seen=1; next} /^# 2\. Cilium/ {on=0} on' "$script" \
  | sed -E "s#([ =\"'])(/etc/kubernetes|/etc/rancher|/etc/systemd|/usr/lib/systemd|/lib/systemd)#\1$work/root\2#g" > "$work/step.sh"
grep -q 'get.k3s.io' "$work/step.sh" || { echo "FAIL: could not extract the k3s step"; exit 1; }

# run_case NAME WANT_STATUS WANT_INSTALLED [path to create under the fake root ...]
run_case() {
  local name="$1" want_rc="$2" want_installed="$3" rc=0 p; shift 3
  rm -rf "$work/root" "$work/installed"; mkdir -p "$work/root/etc/systemd/system"
  for p in "$@"; do mkdir -p "$(dirname "$work/root$p")"; : > "$work/root$p"; done
  FAKE_DIR="$work" PATH="$work/bin:$PATH" SUDO="" bash "$work/step.sh" >"$work/out" 2>&1 || rc=$?
  check "$name: status" "$rc" "$want_rc"
  check "$name: installer run" "$([ -e "$work/installed" ] && echo yes || echo no)" "$want_installed"
}

run_case "empty host" 0 yes
run_case "k3s server not ready" 1 no /etc/systemd/system/k3s.service
run_case "packaged k3s unit" 1 no /usr/lib/systemd/system/k3s-server.service
run_case "kubeadm" 1 no /etc/kubernetes/admin.conf
FAKE_AGENT=1 run_case "agent without force" 1 no /etc/systemd/system/k3s-agent.service
FAKE_AGENT=1 BOOTSTRAP_FORCE=1 run_case "forced agent on a kubeadm host" 1 no /etc/kubernetes/admin.conf
FAKE_READY=1 run_case "ready cluster is kept" 0 no /etc/rancher/k3s/k3s.yaml /etc/systemd/system/k3s.service

echo "bootstrap-k3s: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
