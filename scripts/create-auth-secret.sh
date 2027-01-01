#!/usr/bin/env bash
# Copyright 2027 Zyvor AI Labs · https://zyvor.dev
# SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

# Create the zorvia-auth Secret with random credentials (never commit these).
# An existing Secret is left alone. ZORVIA_ROTATE_JWT=1 replaces only the JWT secret
# and restarts the API, which signs everyone out.
set -euo pipefail

NS="${ZORVIA_NAMESPACE:-zorvia-system}"
SECRET_NAME="${ZORVIA_AUTH_SECRET:-zorvia-auth}"
ADMIN_USER="${ZORVIA_ADMIN_USER:-admin}"

if ! command -v kubectl >/dev/null 2>&1; then
  echo "kubectl is required" >&2
  exit 1
fi

kubectl get ns "$NS" >/dev/null 2>&1 || kubectl create namespace "$NS"

DEPLOY="${ZORVIA_DEPLOYMENT:-zorvia-api}"

existing="$(kubectl -n "$NS" get secret "$SECRET_NAME" --ignore-not-found -o name)"
if [ -n "$existing" ]; then
  if [ "${ZORVIA_ROTATE_JWT:-}" = "1" ]; then
    jwt="$(openssl rand -hex 32)"
    kubectl -n "$NS" patch secret "$SECRET_NAME" --type merge \
      -p "{\"data\":{\"jwt-secret\":\"$(printf '%s' "$jwt" | base64 | tr -d '\n')\"}}" >/dev/null
    # The API reads the secret at start, so the old one stays valid until it restarts.
    target="$(kubectl -n "$NS" get deploy "$DEPLOY" --ignore-not-found -o name)"
    # A Helm release names the deployment after itself, so also look by the chart's labels.
    if [ -z "$target" ] && [ -z "${ZORVIA_DEPLOYMENT:-}" ]; then
      target="$(kubectl -n "$NS" get deploy -l app.kubernetes.io/name=zorvia,app.kubernetes.io/component=api -o name)"
    fi
    if [ -n "$target" ]; then
      for deploy in $target; do
        kubectl -n "$NS" rollout restart "$deploy"
      done
      echo "Rotated the JWT secret in ${NS}/${SECRET_NAME} and restarted: ${target//$'\n'/ }"
    else
      echo "Rotated the JWT secret in ${NS}/${SECRET_NAME}. Restart the Zorvia API for it to take effect."
    fi
    exit 0
  fi
  cat <<EOF
Secret ${NS}/${SECRET_NAME} already exists; nothing was changed.

Read the password it was created with:
  kubectl -n ${NS} get secret ${SECRET_NAME} -o jsonpath='{.data.admin-password}' | base64 -d; echo
The admin password only seeds an empty user database, so change it in Zorvia, not here.
To rotate the JWT secret: ZORVIA_ROTATE_JWT=1 $0
EOF
  exit 0
fi

if [ -n "$(kubectl -n "$NS" get pvc zorvia-auth-data --ignore-not-found -o name)" ]; then
  echo "WARNING: ${NS} already has a user database (PVC zorvia-auth-data). If it has users, the password" >&2
  echo "         printed below will not work: existing accounts keep their passwords." >&2
fi

ADMIN_PASSWORD="$(openssl rand -base64 24 | tr -d '/+=' | head -c 24)"
JWT_SECRET="$(openssl rand -hex 32)"

kubectl -n "$NS" create secret generic "$SECRET_NAME" \
  --from-literal=admin-user="$ADMIN_USER" \
  --from-literal=admin-password="$ADMIN_PASSWORD" \
  --from-literal=jwt-secret="$JWT_SECRET" \
  --dry-run=client -o yaml | kubectl create -f -

cat <<EOF

Created Secret ${NS}/${SECRET_NAME}

  admin user:     ${ADMIN_USER}
  admin password: ${ADMIN_PASSWORD}
  jwt secret:     (stored in Secret; not printed)

Store the password securely and rotate after first login. It applies only to a new
user database: changing this Secret later does not change an existing password.
For lab-only shared API keys, add --from-literal=api-key=... and set ZORVIA_LAB_MODE=1.

EOF
