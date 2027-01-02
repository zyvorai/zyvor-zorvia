# Upgrade notes

This page has three parts: [backup before you upgrade](#before-you-upgrade-back-up), [rolling back](#rolling-back), and the
[compatibility and breaking-change policy](#compatibility-and-breaking-change-policy). Release-specific notes follow, newest first.

Each rollback statement below was checked against the source (file names are given) unless it is marked **not verified**. No
rollback has been rehearsed on a live cluster, and no older release binary was run against an upgraded database; see
[SUPPORT_MATRIX.md](SUPPORT_MATRIX.md), which lists upgrades between Zorvia versions as not covered.

## Before you upgrade: back up

Zorvia keeps state in these places. What you back up depends on which you use.

| Store | Where | Back up with |
|-------|-------|--------------|
| Users, API tokens, session revocations, TOTP state | `ZORVIA_AUTH_DB` (SQLite, `/data/auth.db` in the chart), or PostgreSQL when `ZORVIA_DATABASE_URL` is set | copy the SQLite files, or `pg_dump` |
| Operations queue | `ZORVIA_OPS_DB` (`/data/ops.db`), or PostgreSQL | same |
| Audit trail | `ZORVIA_AUDIT_DB` (`/data/audit.db`), or PostgreSQL; optional JSONL sidecar (per replica) | same |
| JSON state (schedules, warm pools, alerts, webhooks, migration history) | files under the data dir (`XDG_DATA_HOME=/data` in the chart), or PostgreSQL `state_docs` | same |
| Commercial-offerings records | `ZORVIA_COMMERCIAL_DB` (default `<data dir>/zorvia/commercial.db`), always local SQLite, never PostgreSQL | copy (see below) |
| Volume-encryption wrapped keys (Experimental) | Kubernetes Secrets `zorvia-dek-<vm>-<volume>` | `kubectl get secret -o yaml` (store the output as a secret) |

PostgreSQL does not hold everything: with `ZORVIA_DATABASE_URL` set, `commercial.db` and the JSONL audit sidecar still live on the
data volume ([POSTGRES.md](POSTGRES.md)). Back up both.

Steps (single replica, SQLite on the chart's PersistentVolumeClaim `<release>-data`; the raw manifests use `zorvia-auth-data`):

1. Record what is running: `helm list -n <ns>` (note the chart revision) and `kubectl -n <ns> get deploy -o wide` (note the image tag).
2. Stop the writer so the files are consistent: `kubectl -n <ns> scale deploy/<release> --replicas=0`. The commercial database runs in
   WAL mode, so copy every `*.db`, `*.db-wal` and `*.db-shm` file together, or take `sqlite3 commercial.db ".backup 'commercial.pre-upgrade.db'"`
   ([COMMERCIAL_OFFERINGS.md](COMMERCIAL_OFFERINGS.md)).
3. Copy the whole data volume off the cluster, for example with a throwaway pod that mounts the claim and streams a tar
   (`kubectl exec ... -- tar -C /data -cf - . > zorvia-data-pre-upgrade.tar`), or with a CSI VolumeSnapshot of the claim.
4. PostgreSQL: `pg_dump --format=custom` the Zorvia database (and keep the Secret holding the URL).
5. Export the Helm values you deployed with: `helm get values <release> -n <ns> -o yaml > values-pre-upgrade.yaml`.
6. Scale back up (`--replicas=1`, or your value) and upgrade.

The commands above are the generic Kubernetes, SQLite and PostgreSQL ones; they were not run against a live Zorvia install for this page.

## Rolling back

### What is reversible

| Item | Reversible by downgrading the binary or chart? |
|------|-----------------------------------------------|
| Container image / binary | Yes: deploy the older tag. |
| Helm chart templates (Deployment, RBAC, Service, ...) | Yes: `helm rollback <release> <revision> -n <ns>`, or `helm upgrade --version <old> -f values-pre-upgrade.yaml`. |
| Kubernetes objects created at runtime (VMs, snapshots, `zorvia-dek-*` Secrets, rescue Jobs) | No. They are not touched by Helm or by the binary version. Keep the Secrets: a downgrade must not delete wrapped keys. |
| Schema of the auth, operations, audit and state stores (SQLite and PostgreSQL) | **No down-migrations exist.** The schema stays as the newer version left it. In the code reviewed, every change to these stores is additive (a new column with a default, or `CREATE TABLE IF NOT EXISTS`), and the older code's statements name their columns, so an older binary can run against the newer schema. See the `must_change_password` case below. |
| Commercial database (`commercial.db`) | **Forward-only.** Migrations are append-only and recorded in `schema_migrations`; an older build that finds a higher version refuses to open the database (`src/commercial/store.rs`). Restore the pre-upgrade copy to roll back. |
| Data written after the upgrade | Restoring a backup discards it. A downgrade without restoring keeps it, subject to the caveats here. |

Check the commercial schema version before deciding: `sqlite3 commercial.db "SELECT MAX(version) FROM schema_migrations"`. If the older
release's `MIGRATIONS` list (in `src/commercial/store.rs` at that tag) ends at a lower number, you must restore the backup.

### Downgrade steps

1. Scale to zero: `kubectl -n <ns> scale deploy/<release> --replicas=0`. With a ReadWriteOnce volume the chart uses the `Recreate`
   strategy, so the old pod releases the claim before another mounts it.
2. If you must restore data (the commercial database changed schema, or you want to discard post-upgrade writes), replace the files on
   the volume from the backup taken above (and `pg_restore` for PostgreSQL). Restore all stores together, not one.
3. Chart install: `helm rollback <release> <previous-revision> -n <ns>`; this reverts the image tag and the RBAC rules the new chart added. Or
   `helm upgrade <release> charts/zorvia --version <old> -f values-pre-upgrade.yaml`. Raw manifests: apply the manifests from the older tag
   (`kubectl apply` does not remove rules or objects the newer manifest added).
4. Scale back up and check `GET /api/v1/health` and `GET /api/v1/features`.

Do not `helm uninstall` as a way to roll back: the chart's PersistentVolumeClaim template (`charts/zorvia/templates/pvc.yaml`) carries no
`helm.sh/resource-policy: keep` annotation, so uninstalling the release removes the claim, and with it every store on the volume, unless the
storage class retains volumes.

### Moving back from PostgreSQL to SQLite

[POSTGRES.md](POSTGRES.md) says rollback is unsetting `ZORVIA_DATABASE_URL`. That returns the server to the old `auth.db`, which holds only what
it held when you migrated. The code has an import from SQLite to PostgreSQL only (`UserDb::import_from_sqlite`) and no export, so users,
tokens, password changes and revocations made while on PostgreSQL are not carried back.

### The `must_change_password` column (users table)

Added in 0.8.1: SQLite gets `ALTER TABLE users ADD COLUMN must_change_password INTEGER NOT NULL DEFAULT 0` (errors are ignored, so it is
idempotent); PostgreSQL gets `ADD COLUMN IF NOT EXISTS ... BIGINT NOT NULL DEFAULT 0` at start under an advisory lock (`src/api/auth/user_db.rs`).
Only a generated bootstrap admin on a fresh database is set to 1.

On downgrade to a build without it (checked against the code just before the change, whose schema code is the same as the 0.8.0 tag):

- **The column stays.** Nothing drops it, and the older code never mentions it: its `SELECT` lists name their columns, its `INSERT INTO users` names
  columns and so takes the default 0, and no statement uses `SELECT *` on `users`. I ran those statement shapes in `sqlite3` against a table with the column
  and they succeed. PostgreSQL follows from the same column lists and `DEFAULT 0` but was not run.
- **The older build does not enforce the flag.** An admin still flagged would reach every endpoint without the forced change, and the login response no
  longer carries the field.
- **The older build does not clear it.** Its password-change statement does not set the column, so an admin who changes password on the older build
  stays at 1 and, after you upgrade again, is asked to change the password once more. To clear it by hand after a deliberate change:
  `UPDATE users SET must_change_password = 0 WHERE username = '<name>'`.
- **Treat a generated bootstrap password as unchanged.** If you downgrade before the admin has changed it, change it yourself first.
- Not verified: any release older than 0.8.0 (no 0.7.x schema comparison was made).

Other schema additions already in the code are of the same kind (`users.enabled`, `token_version`, `namespaces`, `totp_*`, `api_tokens.namespaces`,
`operations.interruptions`).

## Compatibility and breaking-change policy

Only what the repository already commits to is stated here. Anything beyond that is undecided and is not policy.

- **Versioning.** [CHANGELOG.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/CHANGELOG.md) states that the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html) and
  follows Keep a Changelog. Releases are 0.x, and under SemVer 0.y.z anything may change at any time and the public API is not considered stable.
  Practice so far: required operational changes in a minor release (for example the Kubernetes 1.33 minimum in 0.8.0) are listed in that release's section on this page.
- **Feature maturity.** Each feature carries a level in [FEATURE_MATURITY.md](FEATURE_MATURITY.md) (also `GET /api/v1/features`): GA has an upgrade path;
  Beta is operational with documented limits; Experimental has no production promise and sits behind `ZORVIA_EXPERIMENTAL=1`; Model only is not marketed as working.
- **Security fixes** go to the releases listed in [SECURITY.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/SECURITY.md); the 0.7.x window there is labelled proposed.
- **Where changes are announced.** User-visible changes go in [CHANGELOG.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/CHANGELOG.md) under `[Unreleased]` (Added, Changed, Fixed, Security, Dependencies, Documentation),
  and operator action goes on this page.
- **Database changes** have been additive, and there are no down-migrations (see above). The commercial database refuses a schema newer than the build.
- **Not committed to anywhere in the repository**, so not promised here: API deprecation periods, a stability guarantee for `/api/v1` routes, notice before
  removing a config or environment variable, CLI flag stability, chart `values.yaml` compatibility, or a supported downgrade path between releases.

## v0.9.0 -> v0.10.0

### Behaviour changes
- The VM list shows virtual machines from every namespace: `GET /api/vms` and `GET /api/v1/vms` return all namespaces, not only the server's own.
- VM actions use the requested namespace. Routes that work only in the server's namespace answer 400 for another one.
- `cpu_usage`, `memory_usage` and `disk_usage` are `null` when unmeasured, and sizing advice needs `ZORVIA_ADVICE_MIN_HOURS` (default 24) of samples.

See the [changelog](https://github.com/zyvorai/zyvor-zorvia/blob/main/CHANGELOG.md) for everything else.

## v0.8.1 -> v0.9.0

### Required ops
- **New RBAC: `virtualmachines/addvolume` and `virtualmachines/removevolume`** (`subresources.kubevirt.io`), used by disk hotplug. `helm upgrade`, or re-apply `deploy/k8s.yaml`.
- Port forwards (SSH/VNC/RDP) created by an earlier version have no endpoints: remove and add them again.
- VMs created earlier have no stored MAC address, so a guest on a persistent disk can still lose its network when it restarts. Set `spec.template.spec.domain.devices.interfaces[].macAddress` to the address the guest was installed with.

## v0.7.4 -> v0.8.0

Everything new in 0.8.0 is opt-in and Experimental except scheduled snapshots. Nothing changes for an install that sets neither
`ZORVIA_EXPERIMENTAL=1` nor a feature switch. The Experimental features were tested with unit tests, mock servers and fake
stores only; none has been run against a live cluster, a real IdP or a real cloud KMS (see [FEATURE_MATURITY.md](FEATURE_MATURITY.md)).

### Required ops
1. **Minimum Kubernetes API server is now 1.33** (was 1.32). `k8s-openapi` moved from 0.28 to 0.29, which has no `v1_32` feature; `kube` 5.0 already required 0.29. The lab runs v1.36.
2. **Helm chart version 0.8.0** (`appVersion` 0.8.0; `values-production.yaml` pins image tag `0.8.0`). Run `helm upgrade` so the ServiceAccount picks up the new RBAC below. For `deploy/k8s.yaml` and `deploy/k3s-zorvia-web.yaml`, re-apply the manifests.
3. **New RBAC: `secrets` `create`, `delete`, `patch`** in the Zorvia namespace (Helm: `charts/zorvia/templates/rbac.yaml`; manifests as above). Used only by the Experimental rescue `reset-password` (a per-Job Secret) and by volume encryption, which stores wrapped data keys in Secrets (`zorvia-dek-<vm>-<volume>`). See [VOLUME_ENCRYPTION.md](VOLUME_ENCRYPTION.md).
4. **Certificate lifecycle** (optional) needs `get`/`list` on `secrets` (cluster-wide or per namespace), `list` on `namespaces`, and for cert-manager `get`/`list` on `certificates` plus `update` on `certificates/status`. The chart does not grant these; see [CERTIFICATE_LIFECYCLE.md](CERTIFICATE_LIFECYCLE.md).
5. **Autoscaler metrics** (optional): to read load from the Kubernetes metrics API the ServiceAccount needs `list` on `pods.metrics.k8s.io` and a metrics-server; the chart does not grant this. See [AUTOSCALER_LOOP.md](AUTOSCALER_LOOP.md).
6. **Resource pools** need `list` and `patch` on `virtualmachines` in all namespaces (the same as `zorvia inventory show -A` and the tag/folder commands); see [RESOURCE_POOLS.md](RESOURCE_POOLS.md).

### New opt-in features and switches
All need `ZORVIA_EXPERIMENTAL=1` on the API server, plus:

| Feature | Extra switch / config | Docs |
|---------|-----------------------|------|
| Disk image upload | `ZORVIA_CDI_UPLOAD_PROXY_URL` (optional `_CA_FILE`, `ZORVIA_IMAGE_UPLOAD_MAX_BYTES`) | [IMAGE_UPLOAD.md](IMAGE_UPLOAD.md) |
| Autoscaler loop and decisions | `ZORVIA_AUTOSCALER_LOOP=1`; `ZORVIA_AUTOSCALER_APPLY=1` to act (default recommends only); optional `ZORVIA_AUTOSCALER_PROMETHEUS_URL`, `_PROMETHEUS_TOKEN_FILE` | [AUTOSCALER_LOOP.md](AUTOSCALER_LOOP.md) |
| SAML SSO | `ZORVIA_SAML_ENABLED=1` plus SP/IdP settings; login only in a build with the `saml` cargo feature | [SAML.md](SAML.md) |
| Rescue reset-password / install-packages / inspect | none beyond the gate; `cluster.admin` | [RESCUE.md](RESCUE.md) |
| Golden-image scan/sign gates and gates v2 | `ZORVIA_FEATURE_GOLDEN_PIPELINE=1` and the `ZORVIA_GOLDEN_*` settings; unconfigured steps stay deferred | [GOLDEN_IMAGES.md](GOLDEN_IMAGES.md) |
| Volume encryption (local, Vault, AWS KMS, GCP KMS, guest LUKS) | `ZORVIA_AWS_KMS_KEY_ID` or `ZORVIA_GCP_KMS_KEY` to pick a cloud KMS; `ZORVIA_GUEST_LUKS_URL` for guest LUKS | [VOLUME_ENCRYPTION.md](VOLUME_ENCRYPTION.md) |
| DR replication pairs (failover, failback) | `ZORVIA_FEATURE_DR_REPLICATION=1` and an off-cluster backup target | [DR_REPLICATION.md](DR_REPLICATION.md) |
| Resource pools | none beyond the gate; `cluster.admin` | [RESOURCE_POOLS.md](RESOURCE_POOLS.md) |
| Certificate lifecycle | optional `ZORVIA_CERT_ALERT_DAYS`, `ZORVIA_CERT_CHECK_INTERVAL_SECS` | [CERTIFICATE_LIFECYCLE.md](CERTIFICATE_LIFECYCLE.md) |

Scheduled per-VM snapshots (`/snapshot-schedules`, see [SNAPSHOTS.md](SNAPSHOTS.md)) are not behind the experimental gate.

### New CLI commands
`zorvia dr pair list|create|status|failover|failback-plan|resume|delete`, `zorvia volume encryption status|plan|apply|guest-token|rotate`,
`zorvia rescue reset-password|install-packages|inspect|status` (with `--wait`/`--timeout`), `zorvia certs list|status|alerts|cert-manager list|renew`,
`zorvia autoscaler status|decisions`, `zorvia inventory pool list|create|show|report|hierarchy|assign|unassign|delete`, and `zorvia guest image-upload`.
All but `image-upload` take `--url`/`--token` (`ZORVIA_URL`/`ZORVIA_TOKEN`). See [CLI_REMOTE.md](CLI_REMOTE.md). Shell completions pick them up automatically.

### New routes
All under `/api`; each answers 403 `EXPERIMENTAL_DISABLED` when the gate is off (the redeem route and guest-LUKS token are documented in [VOLUME_ENCRYPTION.md](VOLUME_ENCRYPTION.md)).

- `/certificates/status|inventory|alerts|cert-manager` and `POST /certificates/cert-manager/renew` (`cluster.admin`).
- `/volume-encryption/status|plan|apply|rotate`, `POST /volume-encryption/guest-luks/token`, and `POST /volume-encryption/guest-luks/redeem/{namespace}/{vm}/{volume}` (unauthenticated, bearer one-time token; needs a security review before it can leave Experimental).
- `/v1/autoscaler/status` and `/v1/autoscaler/decisions` (`cluster.admin`).
- `/v1/enterprise/dr/pairs[/{name}[/status|failover|failover/plan|failback|failback/plan|failback/cancel|resume]]` and `/v1/enterprise/dr/alerts`.
- `/v1/inventory/pools[/{name}[/report|assign]]` and `/v1/inventory/pools/hierarchy` (`cluster.admin`).
- `POST /images/uploads/{name}`, `GET /images/uploads/{name}`, `GET /images/upload-config`, `POST /images/validate`.
- `/snapshot-schedules[/{name}[/enable|disable]]`.
- `GET /v1/auth/saml/metadata`, `/v1/auth/saml/login`, `POST /v1/auth/saml/acs` (404 unless `ZORVIA_SAML_ENABLED=1`).

New console pages: `/app/dr-pairs`, `/app/volume-encryption`, `/app/certificates`, `/app/autoscaler` (all admin-only), and an upload panel on `/app/disk-images`. Resource pools have no web page.

### Behaviour to know
- **SAML:** the published image is built without the `saml` feature, so the ACS endpoint answers 501 and creates no session. Keep using OIDC unless you build with `--features saml` and accept that no real IdP has been tested.
- **Autoscaler loop:** it only recommends unless `ZORVIA_AUTOSCALER_APPLY=1`. Load now comes from the Kubernetes metrics API (optionally Prometheus); missing or stale data produces no decision. The executor has not been verified on a live cluster. Decisions are kept in memory only (100 per target), per process, and lost on restart.
- **Volume encryption:** the CSI driver does not consume the Zorvia key. The cloud KMS wrappers (AWS, GCP) replace the old stub and were tested against mock servers only; there is no Azure Key Vault. Guest LUKS tokens are in memory, single replica, and are not delivered automatically at each VM start.
- **Resource pool limits are advisory.** VM create returns `pool_warnings` and never blocks.
- **Cert alerts** go to the notification list and the log only; there is no email or webhook delivery.
- **Failback** never overwrites: a stopped original VM must be removed by the operator before it restores.
- `deploy/rescue-agent.Dockerfile` builds with `--no-default-features --features rescue-agent`, which now builds; the Dockerfile itself has not been built (no Docker on the dev host).

## v0.3.2 → v0.3.3+ (Production Foundation)

### Breaking / required ops

1. **Auth Secret is no longer in manifests.** Create it before upgrade:
   ```bash
   ./scripts/create-auth-secret.sh
   ```
2. **Lab defaults refused outside lab mode.** Production must omit `ZORVIA_LAB_MODE` and use unique JWT/admin passwords. The shipped `deploy/k8s.yaml` and `deploy/k3s-zorvia-web.yaml` no longer set it; if you relied on it (shared `ZORVIA_API_KEY`, known default password), add it back yourself on a throwaway lab only.
3. **OIDC is opt-in.** Set `ZORVIA_OIDC_ENABLED=1` plus issuer/client/secret/redirect to enable
   PKCE + token exchange + JWKS. Without the enable flag, `ZORVIA_OIDC_*` is ignored.
4. **Shared `ZORVIA_API_KEY` ignored** unless `ZORVIA_LAB_MODE=1`. Prefer `POST /api/v1/api-tokens`.
5. **Viewer role** can no longer call mutating APIs (server-side RBAC).
6. **Rook bootstrap** privileges removed from the core ServiceAccount. Apply `deploy/rook-bootstrap-rbac.yaml` or Helm `rbac.rookBootstrap=true` only if needed.
7. **TOTP disable** now requires password + TOTP code; sessions are revoked via `token_version`.
8. **Console, VNC and SSH sockets are permissioned.** `/ws/console` and `/ws/vnc` need `vm.power`, `/ws/ssh` needs `cluster.admin`. Viewers lose access.
9. **Audit logs, webhooks, VM logs are no longer readable by Viewers** (`cluster.admin`; VM logs `vm.power`). Deleting backups and snapshots needs `vm.delete`.
10. **`ZORVIA_JWT_SECRET` must be 32+ bytes.** A shorter secret is ignored (ephemeral secret, sessions reset on restart).
11. **Failed-login lockout** (8 attempts / 15 min per username) and TOTP re-enrolment now requires password + current code.
12. **OIDC** sign-in needs cookies enabled on the console origin, and the token now arrives as `/sign-in#oidc_token=…`.
13. **Helm: `replicaCount > 1` requires a ReadWriteMany volume**, and `values-production.yaml` now sets one replica with `strategy: Recreate` and no PodDisruptionBudget. See [HA.md](HA.md).

### Compatible

- Existing SQLite `auth.db` migrates in place (`token_version`, `api_tokens` tables).
- KubeVirt VM CRs unchanged.
- Helm chart (`charts/zorvia`) is preferred for new installs; `deploy/k8s.yaml` remains for lab remote-deploy.

### Recommended verification

```bash
curl -sk https://<host>:30152/api/v1/health
curl -sk https://<host>:30152/api/v1/features | jq .
curl -sk https://<host>:30152/api/v1/auth/providers   # [] unless OIDC enabled
# Viewer must get 403 on POST /api/vms
# Enterprise plans return 403 without ZORVIA_EXPERIMENTAL + ZORVIA_FEATURE_*
```

### New optional surfaces (0.3.3+)

| Surface | How to enable | Docs |
|---------|---------------|------|
| OIDC SSO | `ZORVIA_OIDC_ENABLED=1` + issuer/client/secret/redirect | [OIDC.md](OIDC.md) |
| Enterprise plan APIs | `ZORVIA_EXPERIMENTAL=1` + `ZORVIA_FEATURE_*` | [PHASE5_ENTERPRISE.md](https://github.com/zyvorai/zyvor-zorvia/blob/main/docs/PHASE5_ENTERPRISE.md) |
| Feature registry | always on | [FEATURE_MATURITY.md](FEATURE_MATURITY.md) |
| Pods page (logs, exec, events, YAML, restart/delete) | admin role + `pods` delete / `pods/log` / `pods/exec` RBAC | [PODS.md](PODS.md) |
| Rescue mode (hostname/SSH-key/enable-SSH) | admin role + `batch/jobs` RBAC | [RESCUE.md](RESCUE.md) |

### Rescue mode

The admin-only **Rescue** tab (on a VM's detail page) needs one new rule on
the `zorvia` role — `batch` `jobs` (get, list, watch, create, delete), used
to run a short-lived privileged Job per rescue request. It ships in
`deploy/k8s.yaml`, `deploy/k3s-zorvia-web.yaml` and the Helm chart; `helm
upgrade` / `kubectl apply` picks it up. For an in-place patch of a live
cluster see [RESCUE.md → Kubernetes RBAC](RESCUE.md#kubernetes-rbac).
Without it, `POST /vms/:name/rescue` returns `403 FORBIDDEN`; everything
else keeps working. This also needs the `rescue-agent` container image
(`ghcr.io/zyvorai/zorvia-rescue-agent`) to be reachable from your cluster —
see [RESCUE.md → The guestkit dependency](RESCUE.md#the-guestkit-dependency)
for how it's built.

### Pods page (logs & exec)

The admin-only **Pods** page needs three new rules on the `zorvia` role —
`pods` (delete, for Restart/Delete), `pods/log` (get) and `pods/exec` (create, get). They ship in `deploy/k8s.yaml`,
`deploy/k3s-zorvia-web.yaml` and the Helm chart; `helm upgrade` / `kubectl apply`
picks them up. For an in-place patch of a live cluster see
[PODS.md → Kubernetes RBAC](PODS.md#kubernetes-rbac). Without them the page still
lists pods, shows events and YAML, but log streams, shells and restart/delete fail
with `forbidden`.

`pods/exec` and `pods` delete are powerful grants (shell into / remove any pod the role
can see). Zorvia gates them behind `cluster.admin` and audits every session and deletion;
omit either rule to switch that capability off — the rest of the page keeps working.

You don't have to guess whether a cluster is patched: the Pods page checks the
ServiceAccount's rights (`GET /api/v1/pods/capabilities`) and, when a rule is missing,
greys out the affected buttons and shows a yellow notice naming the exact rule.

### Matrix

| Component | From | To |
|-----------|------|-----|
| zorvia | 0.3.2 | 0.3.3+ |
| Kubernetes | 1.28+ | 1.28+ |
| KubeVirt | 1.2+ | 1.2+ |

### Dependency bumps (0.3.3+)

Mid-risk crates refreshed earlier (dialoguer 0.12, indicatif 0.18, ratatui 0.30, rustyline 18, dirs 6, bcrypt 0.17, rusqlite 0.37). **Follow-up:** kube **4.2** / k8s-openapi **0.28** (API feature `v1_32`) / schemars **1** / toml **1** / secrecy **0.10** / thiserror **2** / tokio-tungstenite **0.30** / axum **0.8** / axum-server **0.8**; website TypeScript **7**; deploy images `ubuntu:26.04` and `alpine/openssl:3.5.8`. MSRV is now **Rust 1.89+**.
