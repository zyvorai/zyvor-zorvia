# Install and quick start

Build Zorvia, deploy it with Helm, create a first VM and reach the web console.

[Back to the README](https://github.com/zyvorai/zyvor-zorvia/blob/main/README.md) · [Docs index](README.md)

## Install

One binary, one Helm chart — bring your own KubeVirt cluster.

```bash
git clone https://github.com/zyvorai/zyvor-zorvia.git
cd zyvor-zorvia
cargo install --path . --features web   # `web` is the default feature
# or: cargo build --release --features web → target/release/zorvia
```

Requires Rust **1.89+**, a kubeconfig, and a cluster with **KubeVirt** (CDI optional for golden images / CDI clone).

**Helm (cluster install):**

```bash
./scripts/create-auth-secret.sh                       # needs openssl and kubectl; prints the admin password
helm upgrade --install zorvia charts/zorvia -n zorvia-system --create-namespace \
  -f charts/zorvia/values-lab.yaml --set auth.existingSecret=zorvia-auth \
  --set image.repository=ghcr.io/zyvorai/zorvia --set image.tag=latest --set image.pullPolicy=IfNotPresent
```

Production values: `charts/zorvia/values-production.yaml`. Lab remote deploy: [docs/LAB.md](LAB.md).

---

## Quick start

Profile → create → start → reach the guest. Five commands, one real VM.

```bash
# Size from a profile, then create
zorvia profile show database
zorvia vm create prod-db \
  --template ubuntu-22.04 \
  --cpus 6 --memory 16Gi --disk-size 200Gi
zorvia vm start prod-db
zorvia guest wait-ready prod-db --timeout 120
zorvia guest guest-insight prod-db
zorvia vm status                 # platform components + features
zorvia vm status prod-db --watch
```

With a container-disk template like this one, the root disk is the image's own size and `--disk-size` sizes the blank data disk; neither survives a stop or restart. For data that must persist, boot from an existing PVC or DataVolume.

Multi-VM stack:

```bash
zorvia blueprint blueprints
zorvia blueprint deploy lamp --prefix myapp --start
zorvia vm list
```

Web console (HTTPS NodePort **30152**, self-signed — use `curl -sk`):

```bash
./scripts/deploy-remote.sh <host> sus --quick
# or: make deploy-remote H=<host> U=sus ARGS=--quick
open https://<HOST>:30152/app
```

| Port | Role |
|------|------|
| **30152** | Cluster front door (UI + API) |
| **5151** | In-pod listen / `zorvia api api-serve --tls --port 5151` |
| **8080** | Config-file default when `--port` is omitted |

```bash
# Health + login + list VMs
curl -sk https://HOST:30152/api/v1/health | jq .
TOKEN=$(curl -sk -X POST https://HOST:30152/api/v1/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"admin","password":"…"}' | jq -r .token)
curl -sk -H "Authorization: Bearer $TOKEN" https://HOST:30152/api/vms | jq .
curl -sk -H "Authorization: Bearer $TOKEN" \
  'https://HOST:30152/api/audit/export?format=jsonl' | head
```

Lab admin password comes from the `zorvia-auth` Secret (printed once on first deploy) — see [docs/LAB.md](LAB.md). Change credentials before anything shared.

That password reaches the server as `ZORVIA_ADMIN_PASSWORD`, so the console does not force a change. Only a password the server generated itself (`ZORVIA_ADMIN_PASSWORD` unset on a fresh database; it is written to `bootstrap-admin-password` next to the auth database) must be changed at first sign-in: every API call except `POST /v1/auth/password`, `POST /v1/auth/logout` and `GET /v1/auth/me` answers `403 PASSWORD_CHANGE_REQUIRED` until then, and the web console shows a change-password page. See [SECURITY.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/SECURITY.md).
