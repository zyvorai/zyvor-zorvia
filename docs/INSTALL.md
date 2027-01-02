# Install Zorvia

Cluster install, the one-command deploy, signing in and a first VM.

[Back to the README](https://github.com/zyvorai/zyvor-zorvia/blob/main/README.md)


One binary, one Helm chart — bring your own KubeVirt cluster. Requires Rust **1.89+**, a kubeconfig, and a cluster with **KubeVirt** (CDI optional for golden images / CDI clone).

```bash
git clone https://github.com/zyvorai/zyvor-zorvia.git && cd zyvor-zorvia
cargo install --path . --features web   # `web` is the default feature

# cluster install (needs openssl and kubectl): create the credentials, then install the published image
./scripts/create-auth-secret.sh                       # prints the admin password
helm upgrade --install zorvia charts/zorvia -n zorvia-system --create-namespace \
  -f charts/zorvia/values-lab.yaml --set auth.existingSecret=zorvia-auth \
  --set image.repository=ghcr.io/zyvorai/zorvia --set image.tag=0.10.0 --set image.pullPolicy=IfNotPresent
```

Production values: `charts/zorvia/values-production.yaml`. Lab remote deploy: [docs/LAB.md](LAB.md). The in-pod certificate is self-signed and new at every pod start; for one that survives restarts use `tls.existingSecret` (same page).

### One command to a running console

From a checkout, with SSH access (and passwordless `sudo`) to a fresh Linux host:

```bash
# brand-new host: installs k3s + Cilium + KubeVirt + CDI + Setura, then runs Zorvia
./deploy/remote-deploy.sh <host> <user> --bootstrap --image

# host that already has a KubeVirt cluster: just (re)deploy the published image, ~1 minute
./deploy/remote-deploy.sh <host> <user> --image          # ghcr.io/zyvorai/zorvia:latest
./deploy/remote-deploy.sh <host> <user> --image=ghcr.io/zyvorai/zorvia:0.10.0   # pin a version (0.10.0 is the first image since 0.7.4)
```

Without `--image`, the machine running the script needs Node.js 24 (it builds the web console), and the host needs `apt-get` or `dnf` so the script can install the compiler and podman. With `--image`, nothing is compiled on the host and no `zorvia` CLI is installed there (use the `cargo install` above, or run the script without `--image`, which builds on the host and installs `/usr/local/bin/zorvia`). The script prints the console URL (`https://<host>:30152`) and the generated
admin password once, and exits non-zero unless `/api/v1/health` returns 200. Images are public on GHCR
(`ghcr.io/zyvorai/zorvia`), so no registry login is needed.

The password the script prints is stored in the `zorvia-auth` Secret and handed to the server as `ZORVIA_ADMIN_PASSWORD`, so it is a password you
provide and the console does not force a change; rotate it after first sign-in. Only when `ZORVIA_ADMIN_PASSWORD` is unset on a fresh database does the
server generate one (written to `bootstrap-admin-password` next to the auth database); that account must change its password at first sign-in, and
the console shows a change-password page until it does. Details: [SECURITY.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/SECURITY.md).

**Signing in later.** The password is not shown again after the first deploy, but it is always in the Secret. Copy it straight to the clipboard, so it never
lands in your terminal scrollback or shell history, then paste it into the sign-in page (user `admin`):

```bash
# macOS
kubectl -n zorvia-system get secret zorvia-auth -o jsonpath='{.data.admin-password}' | base64 -d | pbcopy
# Linux (X11: xclip; Wayland: wl-copy)
kubectl -n zorvia-system get secret zorvia-auth -o jsonpath='{.data.admin-password}' | base64 -d | xclip -selection clipboard
# the cluster is on another machine: run the same command there over ssh, and copy locally
ssh <user>@<host> "sudo k3s kubectl -n zorvia-system get secret zorvia-auth -o jsonpath='{.data.admin-password}' | base64 -d" | pbcopy
```

If you installed with a Secret of your own, use its name and keys (`auth.existingSecret`). Do not paste the password into chat tools, tickets or scripts you share;
for automation create a scoped API token instead (see [docs/MCP.md](MCP.md)).

## Quickstart

Install as above, including the CLI (`cargo install`) and a kubeconfig, then profile → create → start → reach the guest. One real VM.

```bash
zorvia profile show database
zorvia vm create prod-db --template ubuntu-22.04 --cpus 6 --memory 16Gi --disk-size 200Gi
zorvia vm start prod-db
zorvia guest wait-ready prod-db --timeout 120
zorvia vm status prod-db --watch
zorvia blueprint deploy lamp --prefix myapp --start     # or a whole multi-VM stack
```

With a container-disk template like this one, the root disk is the image's own size and `--disk-size` sizes the blank data disk; neither survives a stop or restart. For data that must persist, boot from an existing PVC or DataVolume.

The web console is served on HTTPS NodePort **30152** (self-signed): `open https://<HOST>:30152/app`. Ports, the health/login/audit `curl` examples and the lab password Secret are in [Install and quick start](getting-started.md#quick-start).
