# Zorvia Helm chart

Production-oriented packaging for the Zorvia API/console.

## Lab install

```bash
./scripts/create-auth-secret.sh
helm upgrade --install zorvia ./charts/zorvia \
  -n zorvia-system --create-namespace \
  -f charts/zorvia/values-lab.yaml \
  --set auth.existingSecret=zorvia-auth \
  --set api.exposeHost=<node-ip>
```

## Production install

```bash
./scripts/create-auth-secret.sh   # unique credentials; do NOT set ZORVIA_LAB_MODE
helm upgrade --install zorvia ./charts/zorvia \
  -n zorvia-system --create-namespace \
  -f charts/zorvia/values-production.yaml \
  --set auth.existingSecret=zorvia-auth \
  --set image.repository=ghcr.io/zyvorai/zorvia \
  --set image.tag=0.10.0 \
  --set 'httpRoute.hostnames[0]=zorvia.example.com'
```

### Setura prerequisite

Production values expose Zorvia through [Setura](https://github.com/zyvorai/zyvor-setura-gateway) (a Gateway API
controller with a built-in proxy) using the Gateway API (`HTTPRoute` + `Gateway`):

```bash
# Gateway API CRDs (Setura does not ship them; skip if the cluster already has them)
kubectl apply -f https://github.com/kubernetes-sigs/gateway-api/releases/download/v1.7.0/standard-install.yaml

# Controller, ServiceAccount/RBAC and the `setura` GatewayClass (controller zyvor.dev/setura-gateway)
setura gateway install --image ghcr.io/zyvorai/zyvor-setura-gateway:0.10.0 \
  --namespace setura-system | kubectl apply -f -
```

Without the `setura` GatewayClass the Gateway never becomes Accepted. For lab hosts,
`deploy/remote-deploy.sh <host> <user> --bootstrap` installs k3s (no flannel), Cilium, KubeVirt, CDI,
Setura and this GatewayClass before deploying. The Gateway listens on 80 and 443, which is what the
`setura gateway install` Service exposes.

The chart creates a `Gateway` (class `setura`) with an HTTP listener that redirects to HTTPS and an
HTTPS listener using the `zorvia-tls` Secret (cert-manager `gateway-shim` via the
`cert-manager.io/cluster-issuer` annotation). To attach to an existing Gateway instead, set
`httpRoute.gateway.create=false` and `httpRoute.parentRefs`. When `networkPolicy.enabled=true`, set
`networkPolicy.ingressFrom` to allow the `setura-system` namespace.

## Zyvor add-ons

`--set addons.enabled=true` lets admins install other Zyvor products from the Apps page, one click each.
It is off by default.

| Add-on | Version | Namespace | Needs |
|--------|---------|-----------|-------|
| [Netra](https://github.com/zyvorai/zyvor-netra) | 0.35.0 | `netra-system` | a default StorageClass (1 GiB claim), Linux nodes for the eBPF agent |
| [Setura Gateway](https://github.com/zyvorai/zyvor-setura-gateway) | 0.10.0 | `setura-system` | the Gateway API CRDs (see above; the add-on does not install them) |

Images come from `ghcr.io/zyvorai` (Netra also uses `alpine/openssl` from Docker Hub). The manifests are
embedded in Zorvia (`scripts/render-addons.sh` regenerates them); nothing is downloaded at install time.

Install refuses, without changing anything, if an object it would create exists and was not created by it
(for example Netra or Setura already installed by Helm or `setura gateway install`). Uninstall removes only
the objects Zorvia labelled, including Netra's state volume, and keeps CRDs and the two namespaces.

### What this grants

**Turning this on makes Zorvia's service account effectively a cluster administrator.** It can:

- create, change and delete Deployments and DaemonSets in `netra-system` and `setura-system`, so it can run
  privileged pods with host access on every node;
- create, change and delete Secrets and ServiceAccounts (and Netra's claim and Services) in those namespaces;
- read every Secret and ConfigMap in the cluster (Setura needs it, and Zorvia must hold what it hands on);
- patch the status of Gateway API objects, and list DaemonSets cluster-wide;
- create, change and delete the ClusterRoles and ClusterRoleBindings `netra-netra-workload-metadata` and
  `setura-gateway`, and the GatewayClass `setura`, by name. It has no `escalate` or `bind`, so it cannot put
  rules it does not already hold into them.

Anyone who can sign in to Zorvia as admin, or take over its pod, has that reach. Turning the value off again
removes the permissions; installed add-ons keep running.

## Features

| Value | Lab | Production |
|-------|-----|------------|
| replicas | 1 | 2 |
| TLS | in-pod self-signed | Setura + cert-manager |
| Service | NodePort 30152 | ClusterIP |
| PDB / NetworkPolicy / anti-affinity | off | on |
| Leader election (Lease) | on | on |
| Persistent audit DB | `/data/audit.db` | same |
| Rook bootstrap SA | opt-in (`rbac.rookBootstrap`) | opt-in |

### Optional env (set via `extraEnv` / values)

| Variable | Purpose | Docs |
|----------|---------|------|
| `ZORVIA_OIDC_ENABLED=1` + issuer/client/secret/redirect | Opt-in OIDC SSO | [docs/OIDC.md](../../docs/OIDC.md) |
| `ZORVIA_EXPERIMENTAL` + `ZORVIA_FEATURE_*` | Phase 5 plan APIs (non-prod) | [docs/PHASE5_ENTERPRISE.md](../../docs/PHASE5_ENTERPRISE.md) |

Raw manifests in `deploy/k8s.yaml` remain for the existing remote-deploy path.
