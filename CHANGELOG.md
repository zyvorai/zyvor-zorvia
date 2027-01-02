# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.10.0] - 2027-01-02

### Added
- AI explanations for alerts, background tasks and sizing advice (off until a model provider is configured; Helm `ai.*`). See docs/AI.md.
- The assistant works with any OpenAI-compatible endpoint as well as Anthropic, and gains host, sizing-advice and task lookups and a confirmed `resize_vm` action (`POST /api/vms/{name}/resize`).
- Console: **Two-factor sign-in** page to turn TOTP on and off, and an admin **API Tokens** page to create, revoke and delete tokens.
- Webhooks receive `alert.triggered` and `alert.resolved`.
- VM CPU and memory usage falls back to the Kubernetes metrics API, then Prometheus (`ZORVIA_AUTOSCALER_PROMETHEUS_URL`), when the guest agent reports none. Needs `get`/`list` on `metrics.k8s.io` pods, added to the manifests and chart: **apply the updated ClusterRole when upgrading**.

### Changed
- Sizing and idle advice now needs at least `ZORVIA_ADVICE_MIN_HOURS` (default 24) of sampled usage instead of one reading, and no longer reports a VM's age as the time it has been idle.
- `cpu_usage`, `memory_usage` and `disk_usage` are `null` when unmeasured. Unmeasured VMs are left out of the usage ranking and the optimizer, and do not fire or resolve usage alerts.

### Fixed
- Assistant chat text and tool results are redacted before they reach the model, and model provider error text is no longer passed to logs.
- CPU usage is no longer estimated from memory usage.
- `vm.deleted`, `vm.started`, `vm.stopped`, `vm.restarted`, `snapshot.created` and `snapshot.restored` webhooks are now sent. Delivery runs in the background, so a dead receiver no longer delays the request.
- The webhook form no longer offers `backup.completed`, `backup.failed` or `migration.completed`, which were never sent.
- The VM page no longer shows CPU pinning and NUMA controls that the server cannot serve.

### Changed
- The VM list shows virtual machines from every namespace, not only the server's own: `GET /api/vms` and `GET /api/v1/vms` return all namespaces the caller may access (`?namespace=` limits them to one). Each entry carries `namespace`, and on `/api` also `local`. Act on a listed VM with its namespace (`?namespace=` on `/api/vms/{name}...`, or `/api/v1/vms/{namespace}/{name}`); without it, the server's own namespace is meant, as before. The console shows and filters by namespace. Backups, schedules, alerts and other pages that work in the server's namespace offer only its VMs. A service account limited to one namespace still lists that one.
- VM actions now use the requested namespace; routes that work only in the server's namespace answer 400 for another one.

### Added
- Apps: **Zyvor add-ons**. Admins can install Netra 0.35.0 and Setura Gateway 0.9.1 in one click, from manifests embedded in Zorvia (`scripts/render-addons.sh`). Off by default (`addons.enabled=true`; without Helm, `deploy/addons-rbac.yaml`), and turning it on gives Zorvia what amounts to cluster administrator (see the chart README). Objects that exist and were not created by Zorvia are never touched; uninstall keeps CRDs and namespaces. New routes (`cluster.admin`): `GET /api/v1/addons`, `POST /api/v1/addons/{id}/install`, `DELETE /api/v1/addons/{id}`.
- Apps: **Undo** for the last scale, stop, start or edit of an app. The previous values are kept in an annotation on the workload, the dialog lists what will be restored, and undo is refused if the replicas or pod template changed since. Values that look like secrets are never saved, so those are not restored. Delete and restart cannot be undone.
- Apps: **Keep for** 1, 2 or 24 hours when deploying (the default is forever). The server removes an expired app and its Service, and its generated password Secret when there is no volume; volumes, and the Secret needed to reuse them, are kept. The page shows the time left with **Keep** and **Extend**. New routes (`cluster.admin`): `POST /api/v1/apps/{ns}/{name}/undo` and `/expiry`. No new Kubernetes permissions.

- macOS app: a View menu (Reload, Back, Forward, zoom, Open in Browser, Show Server Log), a server log kept in the app's data folder, and **Save & Restart** in Settings.

### Fixed
- Node usage now includes virtual machines from every namespace, matching the VM list: the Dashboard's memory and vCPU tiles, Capacity, Zones and the Placement Advisor. A service account limited to one namespace still counts that one. Memory counts `domain.memory.guest` where set. Rebalance suggestions show each VM's namespace.
-- macOS app: downloads (RDP files, logs, YAML, keys) and links that open a new window now work; the window has a normal title bar, so it can be moved and no longer covers the console's navigation; sign-in, theme and favorites survive a restart.
- macOS app: quitting during startup no longer leaves the server running; a keychain read that fails no longer replaces the stored password; secrets are no longer passed to `security` as arguments; a copied password is cleared after 60 seconds; a release build never runs a server binary from outside the app; a damaged settings file no longer falls back to the local cluster; `~` in the kubeconfig path works.
 Web console: page text no longer shows sharply through the top bar while you scroll. The bar now blurs what is behind it in Chrome and is a little more solid.
- Web console: buttons share one blue style (filled for the main action, outlined pills for secondary ones such as Refresh); destructive actions stay red.
- Web console: page header actions sit in one row, the top navigation no longer runs into the logo and search button on laptop widths, and error banners follow the dark theme.
- Web console: error messages appear below the top bar instead of covering it, and the bar is slightly more solid so its links stay readable over bright content.
- Web console: the selected option in choice chips and toggles is shown the same way everywhere, list pages share one empty-state design, and long names, the log toolbar and narrow screens no longer cut controls off. Text contrast is improved in both themes.
- Web console: the empty VM list now says that only the namespace Zorvia manages is listed.
- The search box icon on Favorites no longer sits on top of the text. The table search box gets the same room for its icon and clear button.
- Deleting a VM no longer leaves its disks behind without saying so. The console offers "Also delete its disks" (off by default), and `DELETE .../vms/{name}?delete_disks=true` does the same. A disk is still kept if it is a golden image, another VM uses it, or a clone is still copying from it. The reply names the disks kept (`x-zorvia-disks-kept`, or `disks` in the `/api/v1` body).
- A VM name in the URL that Kubernetes cannot hold returns 400 instead of "Internal server error".
- The `saml` feature builds again after the move to `samael` 0.1.0. Signature verification is now samael's pure-Rust XML-DSig instead of libxmlsec1, so no system XML libraries are needed. SHA-2 only, as before; RSA keys under 2048 bits and inclusive canonicalization are now rejected.
- Guest agent status and inventory for a VM that does not exist return 404, not 409 "guest agent is not connected".
- Cloning a VM keeps each source disk's StorageClass and volume mode. The copy used the cluster's default class, so a disk on replicated storage could be cloned onto node-local storage.
- Snapshot lists return the description given when the snapshot was taken, instead of always `null`.
- Taking a snapshot under a name that already exists says so (409 `SNAPSHOT_EXISTS`) instead of "Internal server error".
- Web console: with image upload switched off, Disk Images no longer sends the upload requests that the server refuses with 403; it reads `GET /api/v1/features` instead.
- `remote-deploy.sh` no longer needs `sudo -E`, which some hosts refuse, so `--image` and `--bootstrap` keep their `KUBECONFIG` there.
- Web console: the header **Search** button did nothing when clicked (⌘K worked). It now opens the command palette.
- Web console: experimental pages that are switched off (Fleet, Disaster Recovery, Certificates, Volume Encryption, Autoscaler) are left out of the menus and command palette; their URLs still explain how to enable them. `GET /api/v1/features` reports this as `console_pages`.
- Web console: Snapshots lists every VM's snapshots on open and offers a VM picker instead of asking for a typed VM name.
- Guest agent: `guest_agent: zyvor` downloaded a GuestKit release that no longer exists. It now installs the pinned v1.4.1 tarball (checksum verified), works on any x86-64 systemd guest, and falls back to `qemu-guest-agent` if the install fails. The Cloud-init tab's template uses the same commands.

### Added
- Atlas: a volume Atlas still lists as pending now shows a "PVC bound" badge when the cluster reports its PVC as Bound (new read-only route `GET /api/v1/atlas/volumes/pvc-status`). Atlas does not re-check the claim after creating the volume.
- Atlas: failed backend actions read "Failed to cordon" / "delete backend" / "create backend" / "start discovery" instead of "Failed to cordoned" and similar.
- CI: the macOS build is its own job that runs on pushes to main only, not on pull requests, and does not fail the workflow. GitHub's macOS runners were often unavailable (cancelled after 15 minutes without a runner), which put a red mark on unrelated PRs.
- Atlas: a failed job in Recent jobs shows a one-line summary of its error with a **Show details** toggle, instead of the whole raw Kubernetes diff.
- Atlas: a **Repair** button on volumes that are not available recreates the volume's PVC when it has gone missing (`POST /api/v1/atlas/volumes/{id}/repair-pvc`). It rebuilds the claim from the Atlas record (name, namespace, size, storage class), changes nothing when the PVC exists, and is audited.
- `deploy/set-atlas-url.sh` and `remote-deploy.sh` now keep `ATLAS_TENANT_ID` across redeploys the way they keep `ATLAS_URL` (set it, clear it, or leave it unset and the running value is kept), so a redeploy no longer brings back "Atlas tenant is required".
- Atlas: "Create volume" on the Storage page works without a tenant id again. The API required `tenant_id` in the body, but the console (correctly) leaves it out so the server can fill it from `ATLAS_TENANT_ID`; the request was rejected with 422 before that happened. Without `ATLAS_TENANT_ID` the error now says so.
- Disk Images: the empty "not selected" marker is brighter (6:1 instead of 2.4:1 on the black panel).
- Disk Images: the table header in the black terminal panel is readable in light mode (9.5:1 instead of 3.5:1).
- Simpler app icon and favicon: one **z** (three strokes, the diagonal in orange) on the dark tile instead of "zo". Regenerated the brand SVGs, the desktop and apple-touch PNGs, the `.icns`, the website favicon and the hero social card.
- Cleaner, simpler wordmark: even letter spacing, a lighter stroke, and orange on the v only (the dot of the i is now ink). Updated in the console, the website, the brand SVGs (`brand/generate.py`) and the social cards.
- Colour palettes no longer recolour buttons: primary buttons are Apple blue in every palette; a palette changes accents, links and focus rings only.
- Console colour cleanup: the Create VM step pill, empty-state illustrations and secondary row buttons (Pods Logs/Terminal and similar) are neutral now, and Pause and Restart on a VM are secondary buttons. Every button and fill is Apple blue now (sign-in, active wizard step, the account avatar); orange stays in the logo only. Red stays on Stop and delete.
- Every console page now follows the dashboard's look: one large centred headline, neutral 28px tiles on the grey page (no hairline borders in light mode), pill buttons, no coloured glow behind page titles in dark mode, and a centred content column up to 1280px wide. One shared skin at the end of `main.css`, so list, settings and detail pages that use the shared page header and card styles change together.
- Console colour themes: a palette picker in the top bar (Zorvia, Ocean, Aurora, Nebula, Ember, Rose, Graphite) recolours the accent, links and primary buttons, on top of light or dark. The choice is remembered per browser. Every primary-button colour keeps white text at 4.5:1 or better (tested).
- Dashboard redesign, Apple-style: the headline is the status ("Four running. One needs you."), then a bento grid with a dark tile of every VM and its state, memory, vCPU, nodes and needs-attention tiles, per-node capacity with a Memory/CPU switch, and a "What changed" feed from the audit log. Tiles without data (no node capacity, no audit access) are left out, and an empty fleet gets its own headline. Colour is limited to VM state, a full node and the attention tile.
- Atlas detection: while `ATLAS_URL` is unset, Zorvia looks for an `atlas-gateway` Service in the cluster, confirms it through `/version`, and the Storage page says "Atlas found in this cluster" with the URL to set. `GET /api/v1/atlas/status` adds a `discovered` field. Nothing connects by itself; the token and `ATLAS_URL` are still yours to set.
- `zorvia cloud create|delete|status|kubeconfig|list`: build a Kubernetes cluster on AWS (EKS, bare-metal nodes), Azure (AKS) or Google Cloud (GKE, nested virtualization), install KubeVirt v1.10.0, CDI v1.67.0 and Zorvia, and print the console address; `delete` removes VMs, volumes, the load balancer and the cluster. Terraform for each cloud is embedded in the binary (`terraform/cloud/`), cloud credentials are never read or stored by Zorvia, and `--dry-run` prints every step. Helm chart: `service.loadBalancerSourceRanges`. Checked with unit tests, `tofu validate` of the three modules and a full create/delete run against stand-in tools; **not run against a real cloud account**.
- Docs: the architecture diagram is now in the README and the installation guide, with links to How Zorvia works and the Dashboard guide.
- Off-cluster backups to Azure Blob Storage, natively: `ZORVIA_BACKUP_S3_PROVIDER=azure` with `ZORVIA_BACKUP_AZURE_ACCOUNT`, the container as `ZORVIA_BACKUP_S3_BUCKET`, and the storage account key in the Secret (`account-key`). Disks are uploaded as block blobs and signed with Shared Key; the backup Job, restore and key check use the same path as S3. No per-object lock on Azure (use a container immutability policy); SAS and Entra ID are not supported. Tested against the Azurite emulator only, not a real storage account; the S3 gateway route in the docs still works.
- Docs: three diagrams (architecture, what a click does, VM states) on a new How Zorvia works page, and a Dashboard guide with screenshots of the fleet donut and the VM list CPU trend. Both are in the Get started sidebar.
- Dashboard: the Fleet health card shows a donut of VMs by state above the bar. VM list: running VMs get a small CPU trend line next to the vCPU count, drawn from each VM's metrics history (up to 24 running VMs are fetched).
- Dashboard: a Node capacity card charts CPU and memory in use against what each node can allocate, with the busiest node called out in text. It uses the existing /api/capacity/overview data and is hidden when the cluster does not return it.
- Off-cluster backups: `ZORVIA_BACKUP_S3_PROVIDER=aws|gcs` derives the endpoint (AWS regional endpoint from `ZORVIA_BACKUP_S3_REGION`; GCS interoperability endpoint with region `auto`), refuses S3 Object Lock on GCS. Setup guides for Amazon S3, Google Cloud Storage and Azure are in docs/OFFCLUSTER_BACKUP.md. Not yet run against the real clouds; only the provider rules are tested.
- NIC hotplug setup. `GET /api/v1/network/hotplug-readiness` reports whether the KubeVirt `HotplugNICs` feature gate is on and whether Multus is installed, and `POST /api/v1/network/hotplug-readiness/enable-gate` (cluster.admin, audited) turns the gate on, only where KubeVirt still needs it: the gate went GA in v1.4 and is not needed after that. The VM Hotplug tab shows a checklist while something is missing: an Enable button (after a confirmation that it is cluster-wide) for the gate, and the exact `kubectl apply` for Multus, which an administrator runs because it is a cluster-wide privileged daemonset. Enabling the gate needs Helm `devices.managePermitted` (patch on kubevirts); without it the console says so.
- Sliding sessions: `POST /api/v1/auth/refresh` swaps a still-valid session token for a fresh one, and the console calls it while you are active (once half of the token's lifetime is used). A session can be kept alive this way for at most `ZORVIA_JWT_MAX_SESSION_MINUTES` (default 1440) after sign-in; logout or a password change still revokes it. `ZORVIA_JWT_TTL_MINUTES` (default 60) stays the lifetime of a single token.

### Changed
- VM `cpus` and `memory` in `/api/vms` (list and get) are now what the running guest has, read from the VMI. While a CPU or memory hotplug has not reached the guest (it needs a live migration), the response also carries `cpus_target` / `memory_target`, and the console shows "1 vCPU (2 pending)" instead of presenting the requested number as live. Stopped VMs report their configured size, as before.
- Brand: new identity. A hand-drawn monoline wordmark with an orange v and i-dot, a "zo" app icon, a "z" for in-app chrome, and one orange accent on neutral ink replacing the indigo-to-cyan gradient. Console, sign-in, website, README, favicon, apple-touch and desktop icons are updated. See brand/README.md.
- Design tokens: one source, brand/tokens.css (colour, type, radius, spacing, motion), copied into the console and the website by brand/generate.py. See docs/DESIGN_SYSTEM.md. The websites primary colour now matches the consoles action blue.

### Fixed
- Sign-in: the password hint now says to use `sudo k3s kubectl` on a k3s host, where plain `kubectl` fails with a localhost:8080 error.
- Dashboard: the heading on the dark virtual machines tile was invisible in light mode (dark text on the dark tile).
- **Storage page health message**: a Ceph check that is muted (Ceph reports HEALTH_OK) is no longer shown as a warning on the Rook-Ceph card, and when the cluster is not OK the most severe check is shown instead of whichever Kubernetes listed first.

- **Storage page without Rook-Ceph**: instead of a red "not available / forbidden" banner above empty pool, filesystem and object-store forms, the page now says "Rook-Ceph is not set up here" once, keeps the raw error under collapsed Technical details, and hides the forms that cannot work. It still re-checks every 10 seconds.

- The k3s auto-deploy manifest (`deploy/k3s-zorvia-web.yaml`) now grants the same RBAC as `deploy/k8s.yaml`. It was missing the Rook-Ceph rules, so on k3s hosts the Storage page showed a "forbidden" error for CephClusters; it also lacked priority classes, volume snapshot classes and StorageClass writes. `scripts/check-deploy-rbac.py` (run in CI) fails if the two roles drift apart again.

- `deploy/remote-deploy.sh` no longer switches Atlas off on every redeploy: it keeps the `ATLAS_URL` the host's Deployment already has (or takes `ATLAS_URL=<url>` from the environment) and writes it into both the applied manifest and the k3s auto-deploy copy.
- Every command that talks to the cluster now says what to do when no kubeconfig is found (set `KUBECONFIG`, or copy the k3s config), not only `vm list` and `adopt`. They share one helper, `kube::default_client`.
- `GET /api/openapi.json` serves the OpenAPI document (needs a login). It covers VMs, templates, profiles, blueprints, snapshots, events, health and RDP, not every route.
- Docs site: `css-what` is pinned to 8.1.0 (GHSA-4x64-245j-54h4); the install guide mentions the first-visit certificate warning.
- `zorvia cloud`: apply the KubeVirt and CDI manifests server-side. A plain `kubectl apply` of the KubeVirt operator fails with "metadata.annotations: Too long" (its CRD is over the 256 KiB annotation limit), which would have stopped every create after the cloud cluster already existed. Found by installing on a real Kubeza cluster.
- `zorvia info` now reads the kubeconfig for the real context, cluster and server, and asks the API server whether it answers; it used to print "Connected: No" and the placeholder context `current-context` every time. A missing kubeconfig now fails with what to do (set `KUBECONFIG`, or copy the k3s config) instead of "failed to determine current context".

## [0.9.0] - 2026-12-12

### Added
- Helm: `tls.existingSecret` serves a kubernetes.io/tls Secret instead of a certificate generated at every pod start, so the certificate (and the browser's trust exception) survives restarts. See docs/LAB.md.
- Audit: adding or removing a VM port forward is recorded (`ConfigChange`), with the guest or host port in the note.
- Console: the Create VM review step says that creating waits up to 25 seconds for the guest; VM list row buttons are labelled with the VM name.
- Console assistant (off by default, `ZORVIA_ASSISTANT_ENABLED=1` plus `ZORVIA_ASSISTANT_API_KEY`): a slide-over chat that answers questions about your VMs with a server-side tool loop on the MCP tools, using the signed-in user's own permissions. Read-only tools run automatically; anything that changes state shows a plan and runs only after you click Confirm (`/api/v1/assistant/{status,chat,approve}`). See `docs/ASSISTANT.md`.
- MCP: `tools/list` and `resources/list` are filtered by the caller's role; new read-only tools (`list_events`, `get_vm_metrics`, `list_disks`, `list_vm_interfaces`, `list_templates`, `query_audit`) and a `plan_change` preview tool.
- MCP: single-use, five-minute, signed approval tokens for destructive tools (`plan_change` issues them). `confirm: true` keeps working unless `ZORVIA_MCP_REQUIRE_APPROVAL=1`.
- MCP: resources (`zorvia://vms`, `zorvia://cluster/health`, `zorvia://audit/recent`) and prompts (`provision-vm`, `diagnose-vm`, `right-size`).
- MCP calls carry an `x-zorvia-via` header and an audit note.
- Console: new Zorvia mark, redesigned sign-in, dashboard, top bar and VM list, a command palette with a theme action, and a phone layout pass.

### Fixed
- A backup of a VM with no PVC/DataVolume-backed disks no longer shows a green "Completed" and an easy-to-miss hover icon. The Backups page marks it "No disk data" (amber), shows "Config only" for the size and prints the explanation under the backup ID.
- The Quotas page listed nothing unless the quota was in the server's own namespace, even though quotas in other namespaces could be created and existed in the cluster. `GET /api/v1/quotas` without a `namespace` now lists every namespace; `?namespace=` still narrows it.
- Web console: the VM Logs tab crashed with "Section error" for KubeVirt VMs (the API returns `{pod, line}` entries and the tab read `message`); both shapes are now accepted and JSON log lines are unwrapped.
- Web console: the top bar overlapped at laptop widths (the wordmark ran into the first link at 1280px). The desktop navigation now starts at 1180px; narrower windows use the menu button.
- Disk hotplug and unplug always failed: they called the instance subresource, which KubeVirt refuses for an instance owned by a VM. They now go through the `VirtualMachine`, which needs the new `virtualmachines/addvolume` and `removevolume` RBAC rules (`helm upgrade`, or re-apply the manifest).
- A webhook's shared secret was lost as soon as the webhook was saved, so deliveries never carried `X-Zorvia-Webhook-Secret`. Webhooks created with a secret before this fix must be created again.
- **Expose SSH/VNC/RDP did not work**: the NodePort Service for a port forward had no endpoints. Remove and re-add a port forward created earlier to repair it.
- New VMs keep their MAC address. Before, a guest on a persistent disk came back without a network after a restart, because cloud-init had pinned its network configuration to the first address. VMs created earlier have no stored address and are not changed.
- Web console: adding a disk in the create wizard replaced the chosen OS image with an empty root disk. The wizard also says that a containerdisk root ignores the root disk size and is not persistent.
- Cloning a VM from the web console or API keeps its cloud-init data (users, SSH keys), and sizes DataVolume clones from the source claim instead of a fixed 20Gi. Cloning a VM with persistent disks no longer fails with 408 when the copy takes longer than the request: the clone starts when CDI finishes. `zorvia vm clone` refuses VMs with persistent disks instead of dropping a DataVolume disk or sharing a PVC.
- `zorvia vm create --disk-size` no longer "resizes" a container disk with no effect; it sizes the first disk that can be sized and says so.
- Web console: restoring or deleting a snapshot from the VM page now asks for confirmation.
- Web console: a confirmed VM delete is no longer dropped when you leave the page during the undo countdown. The SSH tab opens a session on Enter, not on every keystroke in the user field.
- The Windows templates pointed their virtio driver CD at an image that does not exist; they now use `quay.io/kubevirt/virtio-container-disk`, and it is no longer offered as an OS image to download.
- `deploy/remote-deploy.sh` without `--image` works on a fresh host: it refreshes the package lists, installs podman when there is no container builder, requires npm for the web console, and fails when the build or the rollout fails instead of reporting success with the old version still serving.
- `SHA256SUMS` in a GitHub release now names the assets without directories, so `sha256sum -c SHA256SUMS` works on downloaded files.

### Added
- A release dry run (`release-dryrun.yml`) builds the binary and both images and assembles the release assets without publishing, on pull requests that touch release inputs, weekly and on demand. The CI image build now fails when the image does not build.

### Changed
- Zorvia has its own app icon (three stacked layers) in place of the shared orange "Z": console favicon, apple-touch-icon, header and sign-in mark, docs site and the macOS desktop app.

## [0.8.1] - 2026-12-03

The first published container image of the 0.8 line: the 0.8.0 release run failed while building the image, so there is no
`ghcr.io/zyvorai/zorvia:0.8.0` and `latest` stayed on 0.7.4. Upgrading from 0.7.4 therefore also brings in everything under
[0.8.0](#080---2026-11-22). Behaviour change: a generated bootstrap admin password must now be changed at first sign-in;
read [docs/UPGRADE.md](docs/UPGRADE.md) before upgrading.

### Fixed (testing pass)
- `zorvia api webhook-create`/`delete` and `zorvia observability alerts-create` no longer wipe the API server's webhooks and alert rules on the same host: the CLI wrote a different file format to the same store. Both now use the server's store.
- Looking up a VM, migration, disk, DataVolume and similar no longer answers 404 when the cluster is unreachable or refuses the request; only a missing object is a 404. Resolving, silencing or deleting an unknown alert is now a 404 instead of a silent 204.
- Webhooks created in the same second no longer overwrite each other, and names with a `/` give addressable ids. Empty webhook names, invalid or oversized (over 50) warm pools and out-of-range schedule times are rejected instead of being accepted or silently changed. `POST /api/v1/vm-lint` rejects bodies without a `spec` instead of reporting them clean.
- `zorvia change lint`/`drift`/`plan` read the VMConfig YAML Zorvia generates for Windows templates (`bootloader: !efi`).
- CLI commands that only exercise internal models (cost reports and budgets, security scan and hardening, tenancy, automation and others) now say so on stderr.
- CLI hints and docs use the nested command names; `info` reports the real minimum Rust version; the `api-serve` banner no longer says `Auth: none`.
- `GET /api/instance` no longer claims every deployment is Kubernetes on NodePort 30152; device inventory no longer reports Multus installed when the lookup fails.
- Web console: removed the VM Dataplane tab (every call answered 501), replaced error hints that pointed at another product, and the About dialog shows the real version.
- `deploy/remote-deploy.sh --uninstall` also removes the k3s auto-deploy manifest, which re-created the deployment.

### Fixed (install)
- `deploy/remote-deploy.sh --uninstall` removes the Kubernetes deployment, service and RBAC too (it said "removed" while the console kept running), and the documented `helm` install now creates the credentials and uses the published image.

### Added
- Six cargo-fuzz targets in `fuzz/` for parsers that read untrusted data (guest agent replies, Job pod logs, metrics, `/etc/shadow` and guest output redaction, PEM certificates, VM manifests), with a short smoke run in CI.
- VM manifest lint (Beta): `zorvia change lint FILE...`, `POST /api/v1/vm-lint` and `GET /api/v1/vm-lint/rules`. An offline rule engine (13 rules, stable IDs ZL001-ZL013) flags live-migration blockers (bridge binding on the pod network, explicit ports 49152/49153, host devices, host-passthrough, dedicated CPUs), ephemeral disks, missing memory/evictionStrategy, dangling disk/volume/network references, deprecated `spec.running` and credentials in inline cloud-init (located, never echoed), and reports why a node drain would stop the VM. `--fail-on` gates CI. Unit-tested incl. hostile input; no cluster access. See docs/VM_LINT.md and docs/RESEARCH-VM-PLATFORM-2026.md.

### Changed (web console UX)
- When a session expires or a signed-out visitor opens a console link, sign-in remembers the page (`/sign-in?next=...`) and returns to it afterwards, with a "Session expired" notice. Only same-origin `/app` paths are honoured.
- Irreversible deletes (backups, volumes, buckets, RBD images, Rook pools/filesystems/object stores, Kryton machines, users, VM cards, bulk VM delete) require typing the resource name in the confirmation dialog. All confirmation dialogs trap focus, restore it on close, and disable the buttons while the action runs.
- Bulk VM delete reports partial failures and keeps the failed VMs selected instead of announcing success.
- Tables that can grow (backups, snapshots, users, webhooks, migrations, Kryton machines) get a filter box, sortable headers (`aria-sort`) and paging at 25 rows. Backup IDs have a copy button and dates show relative time with the exact timestamp on hover. Empty backup and snapshot lists offer a create action.
- Alert rule conditions read as sentences ("cpu > 80") instead of raw JSON.
- Keyboard: the `g` shortcuts the help dialog listed (`g n`, `g b`, `g i`, `g l`, ...) now exist and `g s` goes to Storage as advertised; `/` focuses the page filter; `?` and `/` no longer block typing in text fields.
- Mobile: the top bar no longer overflows at 390 px (sign-out was off-screen), the menu button is hidden on desktop, and Search is an icon button.

### Fixed (web console accessibility)
- Labels for the cost-estimator sliders, cloud-init fields and health-check VM picker; a name for the breadcrumb home link on narrow screens; contrast of the page eyebrow and the search shortcut hint; underlined in-text links.

### Security
- `websocket-driver` in the docs site is overridden to 0.8.3 (six advisories, one critical; reached through `sockjs` in the Docusaurus dev server).
- Unmaintained dependencies replaced: `serde_yaml` by `serde_norway`, `chrono-tz` by `jiff` (contract timezones now follow tz data 2026f instead of 2025b), and in the desktop app `tauri-plugin-notification` by `notify-rust`. `guestkit` moved to `098d605`, which drops five GPL-3.0/BSL-1.0 crates. The advisories that remain (`chrono`, and `bincode` and `unsafe-libyaml` through `guestkit`) are unmaintained notices, listed with reasons in `deny.toml`, `.cargo/audit.toml` and `osv-scanner.toml`; the stale `rsa` ignore is gone.
- A compiled Python bytecode file is no longer tracked.
- The generated bootstrap admin password must be changed at first sign-in. When `ZORVIA_ADMIN_PASSWORD` is unset on a fresh database, the generated admin is flagged `must_change_password` (new `users` column, added to SQLite with `ALTER TABLE` and to PostgreSQL with `ADD COLUMN IF NOT EXISTS`; existing accounts are not flagged). The flag is returned by `POST /v1/auth/login` and `GET /v1/auth/me`; while it is set, `auth_middleware` (and the `/ws/*` authorisation) answers every request except `POST /v1/auth/password`, `POST /v1/auth/logout` and `GET /v1/auth/me` with `403 PASSWORD_CHANGE_REQUIRED`, and a successful password change clears it. A password from `ZORVIA_ADMIN_PASSWORD` (or the lab default) is never flagged. The web console shows a change-password page while the flag is set.

### Changed
- The Gateway API front door is now Setura instead of Envoy Gateway: chart `httpRoute.gateway.className` defaults to `setura`, `remote-deploy.sh --bootstrap` installs Setura (`setura gateway install`) and the `setura` GatewayClass, and the chart README documents it. Envoy used as a workload inside example VMs and blueprints is unchanged.

### Fixed
- Sign-in is rate limited per source IP and globally, before any password hashing or PAM work: 20 failed attempts (401/403) and 120 attempts per minute per IP (IPv6 per /64) and 300 failures per minute overall, then 429 with `Retry-After` (`ZORVIA_LOGIN_IP_FAILS_PER_MIN`, `ZORVIA_LOGIN_IP_ATTEMPTS_PER_MIN`, `ZORVIA_LOGIN_GLOBAL_FAILS_PER_MIN`; 0 disables). The client is the TCP peer (`X-Forwarded-For` is not trusted), so behind a reverse proxy raise the per-IP limits. Spraying one password over many usernames was previously unthrottled. The per-username lockout tracker is now sharded and size-bounded, so a flood of unique names no longer makes every failure scan the whole map under the shared lock; its 429 now carries `Retry-After`. Login audit entries record the client address.
- `remote-deploy.sh --bootstrap` installs KubeVirt and CDI with server-side apply (the KubeVirt v1.10 CRD exceeds the client-side annotation limit), retries downloads, and treats a component as installed only when its custom resource exists, so an interrupted run can be repeated.
- `remote-deploy.sh --bootstrap` installs Setura again (the binary sits in a subdirectory of the release tarball), and no longer installs a second k3s or Cilium over a working cluster that runs k3s under another unit name or uses another CNI.
- Snapshotting a VM that does not exist returns 404 and creates nothing, instead of 201 and a `VirtualMachineSnapshot` stuck `InProgress`.
- Start, stop, restart and delete of a missing VM return 404 instead of 500 (both `/api/vms` and `/api/v1/vms`).
- The audit trail records pause and resume (new `Pause` / `Resume` actions), CPU, memory, disk and NIC hotplug, the `/api/v1/vms` lifecycle routes, user administration, API tokens, password changes and logout.
- Guest insight no longer reports the guest agent as connected for KubeVirt's empty `guestOSInfo: {}`.
- `deny.toml` uses the current cargo-deny schema.
- The serial console and VNC proxy work with client-certificate kubeconfigs (including EC keys): the websocket connection to the API server now uses the kube client's rustls configuration instead of failing with 401.
- Signed-out visitors can open the public pages: the web app asks for `/api/capabilities` only after sign-in, so its 401 no longer redirects them to `/sign-in`.
- Tables embedded without a border keep their cell spacing and scroll horizontally instead of rendering cramped.
- Docs site accessibility: readable contrast on the active product-tour tab, underlined links in running text, and no duplicate alt text on the navbar logo.

### Dependencies
- 2026-12: `cargo update` (clears RUSTSEC-2026-0600 in kube-client and RUSTSEC-2026-0620 in curve25519-dalek), `guestkit` rev moved to current HEAD, unused `rustyline` removed; web, website and desktop npm updates (website advisory overrides raised); Setura 0.7.0 to 0.9.1 and Gateway API 1.4.0 to 1.7.0 in `remote-deploy.sh`; GitHub Action pins refreshed.
- Rust: `cargo update` (all semver-compatible updates incl. kube 5.1) and compatible requirement bumps (clap 4.6, clap_complete 4.6, tokio 1.54, once_cell 1.21, regex 1.13, miette 7.6, pty-process 5.4).
- Major bumps (Rust): `jsonwebtoken` 11 to 12 (HMAC key constructors are now fallible, so an empty JWT secret is rejected), `rusqlite` 0.41 to 0.43, `reqwest` 0.12 to 0.13 (built with `rustls-no-provider` plus the `query` and `form` features, so aws-lc-rs stays out of the tree; the ring crypto provider is installed at startup by `zorvia::tls_provider`; TLS roots now come from the platform verifier, i.e. the system CA store, which the container image already ships), desktop `rand` 0.9 to 0.10. The `guestkit` git rev was moved to the current HEAD of zyvorai/guestkit.
- Major bumps (npm): `typescript` 5.9 to 6.0 in `web/`; in-range updates for eslint, vitest, @vitest/coverage-v8, @playwright/test, typescript-eslint, lucide-react, react-router, recharts, `@tauri-apps/cli` and the website tree.
- Container images: Rust builder 1.99 to 1.100 (all three Dockerfiles), refreshed node 26 and debian bookworm-slim digests, `alpine/openssl` 3.5.8 to 3.5.9.
- CI: Node 22 to 24, Python 3.12 to 3.14, `upload-sarif` pins aligned to codeql-action v4.39.3. All other action pins were already at the current majors.
- Held back: `typescript` 7 (typescript-eslint 8.73 declares a `typescript <6.1` peer range); `rust-version`/MSRV stays 1.89 (ci-msrv); base images stay on Debian bookworm (trixie is a distro-level change, not an in-place bump); the desktop (Tauri) crate was not compiled on the Linux build host (no GTK/WebKit), the rand 0.10 call site was verified in a scratch crate only; transitive crates pinned behind their parents semver ranges were left to `Cargo.lock`.

### Documentation
- Docs refresh: README, getting-started, LAB.md and the Helm NOTES state which admin passwords are forced to change at first sign-in (generated: yes; from `ZORVIA_ADMIN_PASSWORD` or the `zorvia-auth` Secret: no); the chart README example pins `image.tag=0.8.0`; `docs/FEATURE_MATURITY.md` notes unreleased changes; broken `examples/` links in `docs/DISK_MANAGEMENT.md` and `docs/NETWORK_MANAGEMENT.md` removed; the docs index describes `docs/UPGRADE.md` fully.
- `docs/UPGRADE.md`: a backup-before-upgrade procedure, a rollback section (what is reversible, which stores are forward-only, downgrading the binary or chart, and what happens to `users.must_change_password` on downgrade, checked against the code and not rehearsed on a cluster) and a compatibility and breaking-change section that restates only what the CHANGELOG and docs already commit to.
- SECURITY.md: the supported-versions table now lists 0.8.x (supported) and 0.7.x (security fixes only; proposed window, to be confirmed by the maintainers) instead of 0.3.x and the stale 0.3.3 upgrade note is dropped.
- SECURITY.md: the bootstrap admin password behaviour (forced change for a generated password, none for a provided one) and the recommended post-install step are documented.
- Docs aligned with the 0.8.0 source: `docs/FEATURE_MATURITY.md` (duplicate and stale rows removed, `saml` and `volume-encryption` rows corrected, a note on which rows are not in the `/api/v1/features` registry), `docs/SAML.md` (verification behind the `saml` cargo feature), `docs/UPGRADE.md` (0.7.4 to 0.8.0 notes), `docs/CLI_REMOTE.md` (pool, guest-token and image-upload commands), `docs/roadmap.md`, the docs index and the README. Version strings in `charts/zorvia/values-production.yaml`, `values-openshift.yaml` comment and `docs/social/README.md` now say 0.8.0.

## [0.8.0] - 2026-11-22

### Changed
- Licence: Zyvor Production Licence v2.0 replaces v1.0 (SPDX identifier `LicenseRef-Zyvor-Production-2.0`); the free-use wording is now a 30-day trial on request.

### Added
- Resource pools (Experimental, `ZORVIA_EXPERIMENTAL=1`): named VM sets via `pool.zorvia.io/<name>` labels with optional max VMs / vCPUs / memory limits stored in the state store, a read-only usage report, a datacenter > cluster > folder > pool view, `/v1/inventory/pools` API (cluster.admin, audited) and `zorvia inventory pool ...`. Limits are advisory: VM create returns `pool_warnings` and never blocks. Fake-data unit tests only, no web page. See docs/RESOURCE_POOLS.md.

- Volume encryption: real AWS KMS and Google Cloud KMS key wrappers replace `CloudKmsStub` (Experimental). REST over `reqwest`, no SDK and no new crate; AWS SigV4 implemented in-tree and checked against the published AWS test vectors; wrap bound to the namespace/vm/volume context (AWS EncryptionContext, GCP AAD); credentials from env, a mounted file or GCP workload identity only; https only, timeouts, 64 KiB response cap, throttling retries with backoff; error text never carries response bodies. Selected by `ZORVIA_AWS_KMS_KEY_ID` / `ZORVIA_GCP_KMS_KEY`. Tested against mock servers only, never a real cloud KMS; no Azure Key Vault. See docs/VOLUME_ENCRYPTION.md.

- Small polish: `zorvia dr pair delete NAME --yes` (server refuses with 409 while a failover or failback is active); `--wait`/`--timeout` for `zorvia rescue reset-password|install-packages|inspect`; `ZORVIA_AUTOSCALER_PROMETHEUS_TOKEN_FILE` (bearer token for the Prometheus source, file only, https only, re-read per request); `GET /api/images/upload-config` and the web upload panel shows the real size cap; a test that bash/zsh/fish completions include `dr pair`, `volume encryption` and `rescue`. Mock-server tested only.

- Autoscaler decisions view (Experimental, read-only): the loop keeps a bounded in-memory ring of recent decisions per target (timestamp, metric, load, source, decision, applied/recommended/held/skipped, reason; 100 per target, identical holds folded, memory only). New `GET /api/v1/autoscaler/status` and `/decisions?limit=&target=` (cluster.admin, `EXPERIMENTAL_DISABLED` when off), `zorvia autoscaler status|decisions`, and an `/app/autoscaler` console page with the experimental, disabled state. Unit, mock-server and component tested; not exercised on a live cluster. See docs/AUTOSCALER_LOOP.md.

- Certificate lifecycle (Experimental, `ZORVIA_EXPERIMENTAL=1`): inventory of `kubernetes.io/tls` Secrets, the serving certificate and configured CA files (subject, issuer, SANs, validity, key type/size, self-signed, weak-algorithm flags; metadata only, `tls.key` never read), leader-gated expiry alerts once per threshold (`ZORVIA_CERT_ALERT_DAYS`, default 30/14/7/1), cert-manager Ready state and an admin-only, audited, confirmed renew (Issuing condition, like `cmctl renew`). `/api/certificates/*`, `zorvia certs ...`, `/app/certificates`. Parsing uses the existing OpenSSL dependency (no new crate). Unit-tested with generated certificates and a fake store; not run against a live cluster or cert-manager. See docs/CERTIFICATE_LIFECYCLE.md.

- Guest LUKS mode for volume encryption (Experimental, partial): `mode: guest_luks` plan/apply (blank DataVolume plus wrapped-key Secret), one-time unlock tokens (`POST /volume-encryption/guest-luks/token`, single use, 30-900 s TTL, bound to namespace/VM/volume, constant-time compare, rate limited, audited), an unauthenticated redeem route the guest calls with the token, and a generated cloud-init (script, unit, `crypttab`/`fstab`) that never embeds key material. CLI: `--guest-luks`, `zorvia volume encryption guest-token`. Missing: automatic token delivery at every VM start; never run in a real guest. See docs/VOLUME_ENCRYPTION.md.
- Rescue agent: `install-packages` now bind-mounts `/proc`, `/dev` and `/sys` into the guest chroot and always unmounts them (reverse order, even on error); the outbound-network requirement is documented. The `rescue-agent` binary now builds with `--no-default-features --features rescue-agent` (the Dockerfile's flags). A test keeps the `secrets` RBAC rule identical across the Helm chart, `deploy/k8s.yaml` and `deploy/k3s-zorvia-web.yaml`. See docs/RESCUE.md.
- CLI for the API-backed experimental features: `zorvia dr pair list|create|status|failover|failback-plan|resume` (dry-run default, exact confirmation phrase), `zorvia volume encryption status|plan|apply|rotate`, `zorvia rescue reset-password|install-packages|inspect|status` (password from a no-echo prompt or stdin only). Clear refusal on 403 `EXPERIMENTAL_DISABLED`. Mock-server tested only. `zorvia autoscaler status|decisions` was added later in this release (see the decisions view below); there is still no golden-gates status command (no server API). See docs/CLI_REMOTE.md.
- Disk image upload through the CDI upload proxy (Experimental, `ZORVIA_EXPERIMENTAL=1`): `zorvia guest image-upload`, `POST /api/images/uploads/{name}`, `POST /api/images/validate`; magic-byte format detection (qcow2/raw/vmdk/vhdx/vhd/vdi/iso), streamed with a size cap and SHA-256 check, upload token never exposed. Tested against a local mock proxy only. See docs/IMAGE_UPLOAD.md.
- Opt-in autoscaler reconcile loop (Experimental, `ZORVIA_AUTOSCALER_LOOP=1`): hysteresis, cooldown, min/max bounds, recommendation-only default, leader-gated, audited. Not live-verified; the old monitoring load source is simulated so nothing was applied from it (replaced by a real load source in the next entry). See docs/AUTOSCALER_LOOP.md.
- Autoscaler real load source (Experimental): the loop now reads VM CPU/memory from the Kubernetes metrics API (`PodMetrics` for virt-launcher pods, mapped to VM size), with an optional Prometheus fallback (`ZORVIA_AUTOSCALER_PROMETHEUS_URL`, https required except loopback, 1 MiB cap, timeouts, no redirects). Missing, stale or malformed data yields no decision. New target field `load_metric` (`cpu`/`memory`). Mock-server tested only. See docs/AUTOSCALER_LOOP.md.
- SAML 2.0 SSO groundwork (Experimental, partial, opt-in `ZORVIA_SAML_ENABLED=1`): SP metadata, SP-initiated AuthnRequest (HTTP-Redirect), strict assertion validation with replay cache and group-to-role mapping. This first entry shipped without signature verification; see the next entry for what the final 0.8.0 build does. See docs/SAML.md.

- SAML 2.0 response verification (Experimental): XML signature verification through samael/libxmlsec1 (RSA/ECDSA with SHA-256/384/512 only; SHA-1 and MD5 rejected; DTDs, encrypted assertions and oversized responses refused; only xmlsec-verified content is read, which defeats signature wrapping), IdP certificate from `ZORVIA_SAML_IDP_CERT_PEM` or `_FILE`, and session creation through the shared federated-login path. It exists only with the new optional `saml` cargo feature, which needs system libxmlsec1 and is off by default and not in the published image; without it the ACS endpoint still answers 501. Unit-tested with locally generated signed fixtures; never tested against a real IdP. See docs/SAML.md.
- Rescue mode: Experimental `reset-password`, `install-packages` and `inspect` operations (`ZORVIA_EXPERIMENTAL=1`, `cluster.admin`, audited). Passwords travel in a per-Job Secret, never the Job spec; package names are strictly validated; inspect returns a bounded, redacted summary. Needs `secrets` create/delete/patch RBAC. Unit-tested only, not run against a live cluster. See docs/RESCUE.md.
- Golden-image pipeline scan and sign gates: operator-configured scanner (trivy-style JSON, severity threshold) and cosign verify/sign Jobs that block promotion on failure; plan stages are no longer deferred when configured. Experimental. See docs/GOLDEN_IMAGES.md.
- Golden-image gates v2 (Experimental): private-registry credentials by Secret reference (`ZORVIA_GOLDEN_PULL_SECRET`, `ZORVIA_GOLDEN_CDI_SECRET`), HTTP(S) sources get a SHA-256 check and `cosign verify-blob` with a detached signature URL (`checksum_sha256`, `signature_url` on `/run`), and a blocked run removes only its own run-labelled DataVolume unless `ZORVIA_GOLDEN_KEEP_ON_BLOCK=1`. Unit-tested with mocked Jobs only. See docs/GOLDEN_IMAGES.md.
- Experimental volume envelope encryption: per-VM data keys wrapped by the local key or Vault Transit, stored only wrapped in a Secret, re-wrap rotation, and an audited plan/apply flow for an encrypted DataVolume (`/volume-encryption/*`, `ZORVIA_EXPERIMENTAL=1`). Cloud KMS was a stub here; AWS and GCP KMS wrappers replace it (see above). See docs/VOLUME_ENCRYPTION.md.
- Experimental DR replication pairs (`ZORVIA_FEATURE_DR_REPLICATION=1`): persisted pairs, a leader-gated loop taking verified off-cluster backups at the RPO interval, RPO/RTO status and alerts, dry-run-first failover as `{vm}-dr` that refuses a running source or missing confirmation, failback plan. API under `/v1/enterprise/dr/`. See docs/DR_REPLICATION.md.
- Web console pages for the experimental features (no new server API): disk image upload with progress, validate-only and size-cap messages on `/app/disk-images`; `/app/dr-pairs` (pairs, RPO/RTO status, failover dry run and typed-confirmation failover) and `/app/volume-encryption` (status, plan, apply, rotate), both admin-only. Each shows an explicit experimental, disabled state when the API answers 403 `EXPERIMENTAL_DISABLED`/`feature_disabled`. Component and unit tested; not exercised against a live server. The autoscaler page was added later in this release (decisions view, below).
- DR failback (Experimental): confirmed, dry-run-first failback takes a verified off-cluster backup of the DR VM and restores it to the original name only when that VM is stopped or absent (never over a running or unreadable one), with cancel, crash-resumable progress in the pair state, alerts and audit; optional DR VM cleanup. DR alerts are now durable (state_docs) instead of per-replica memory. See docs/DR_REPLICATION.md.
- Scheduled per-VM snapshots with per-schedule retention: `/snapshot-schedules` API, a leader-gated runner, and idempotent per-slot snapshot names. See docs/SNAPSHOTS.md.

## [0.7.4] - 2026-10-17

Docs and CI housekeeping; no functional changes.

### Documentation

- Leaving Nutanix (Transiva export, h2kvm convert, land) documented with an honest status, using the Ubuntu 24.04 run (7 of 7, 747 s).

### Security

- Documented ignore for RUSTSEC-2023-0071 (`rsa`, no upstream fix; only reachable through jsonwebtoken, no RSA private-key operations).

## [0.7.3] - 2026-10-17

Fixed: the container image shipped a no-op stub binary (the Dockerfile dependency-cache step was never rebuilt with the real sources), so it exited immediately. Release builds no longer produce linux-arm64 binaries (the self-hosted runners have no arm64 cross toolchain). The 0.7.1 and 0.7.2 images are unusable; use 0.7.3.

## [0.7.2] - 2026-10-17

Two snapshot-retention tests now skip when the cluster has no snapshot API (they failed on self-hosted runners that have a plain k3s). v0.7.1 was tagged but never published.

## [0.7.1] - 2026-10-16

Release workflow now runs on self-hosted runners (macOS release binaries are no longer built); includes the security fixes below.

### Security

- `rustls` 0.23.45 -> 0.23.46: fixes RUSTSEC-2026-0346/0347/0348/0349 (TLS secrets in `Debug` output, data sent to the
  outer server after ECH rejection, pre-auth Brotli allocation, downgrade to classical key exchange).
- `guestkit` pinned to the revision with `ratatui` 0.30: drops `lru` 0.12 (IterMut soundness advisory; Dependabot #9)
  from the `rescue-agent` build.
- Docs site (`website/`): `tinypool` 2.1.2 (prototype pollution to RCE, critical) and `postcss-selector-parser` 7.1.6
  (selector DoS) via npm overrides; the site still builds cleanly.
- CI: `yamllint` is installed from a hash-pinned requirements file (`--require-hashes`).

## [0.7.0] - 2026-10-16

### Added

- **MCP (Model Context Protocol) server.** AI assistants can list, create, power-cycle and snapshot VMs through
  `POST /api/mcp` or the `zorvia mcp` stdio bridge. Every tool call is replayed through the REST API with the
  caller's own token, so RBAC, namespace limits, audit and webhooks apply unchanged. Off by default
  (`ZORVIA_MCP_ENABLED=1` / `mcp.enabled`); destructive tools require `confirm: true`; tools can be withheld with
  `ZORVIA_MCP_DISABLE_TOOLS`. See [docs/MCP.md](docs/MCP.md).

## [0.6.0] - 2026-10-16

### Added

- **Envoy Gateway replaces nginx.** The chart ships `HTTPRoute` and `Gateway` templates (`httpRoute.*` values); production
  values use Envoy Gateway with an HTTP-to-HTTPS redirect. Examples, blueprints, profiles and docs no longer use nginx.
- `deploy/remote-deploy.sh --image[=REF]`: deploy the prebuilt GHCR image without compiling on the host.
- `deploy/remote-deploy.sh --bootstrap`: install k3s (no flannel), Cilium, KubeVirt, CDI, Envoy Gateway and the `eg`
  GatewayClass on a fresh host. Refuses to replace a host that is a k3s agent unless `BOOTSTRAP_FORCE=1`.

### Fixed

- **Released image had no web console.** The release `Dockerfile` built only the Rust binary; it now builds `web/` and sets
  `ZORVIA_WEB_DIR`, and includes `openssh-client` like the lab image.
- **Image name mismatch.** Releases were pushed as `ghcr.io/zyvorai/zyvor-zorvia` while the chart, docs and scripts use
  `ghcr.io/zyvorai/zorvia`; the release workflow now publishes the latter.
- `remote-deploy.sh` reported "Deployment complete" when the cluster was unreachable or unhealthy; it now fails with a
  clear error, waits for KubeVirt, and keeps SSH alive during long builds.

## [0.5.0] - 2026-10-11

Found by deploying a clean host, then driving every console page and the VM, snapshot, backup and revert flows end to end. Most of
this release is fixes to paths that returned an opaque 500 or silently did the wrong thing.

### Added

- **Golden Images page** (`/app/golden-images`): build Windows golden images through Kryton (dockur install, Sysprep,
  qcow2 capture, CDI bootstrap, guestkit passport) next to Zorvia's own Linux imports and VM captures.
- Kryton golden-build proxy: `GET|POST /api/v1/kryton/golden`, `GET /api/v1/kryton/golden/{id}`,
  `GET /api/v1/kryton/golden/{id}/passport`, `POST /api/v1/kryton/golden/{id}/bootstrap`. Writes need `vm.create`,
  like `POST /api/images/from-vm`.
- Create VM wizard regression test (`web/e2e/create-vm-wizard.spec.ts`) and more crawl routes in the live e2e suite
  (Fleet, VMware imports, DataBridge, Devices, legacy redirects, 404 page).

### Fixed

- **Create VM wizard created the VM on "Next".** Clicking Next from Resources submitted the form before the Review step was
  shown; a later click on Create then sent a duplicate request (409). The Next and Create buttons now have distinct keys.
- **VMs under 1 GiB could not be created** (the form's 512 MB preset returned HTTP 500): KubeVirt rejects memory hotplug
  headroom (`maxGuest`) on guests below 1 GiB, so it is now only requested from 1 GiB up.
- **A VM could be reverted to a snapshot only once.** The `VirtualMachineRestore` name was fixed (`<vm>-restore`), so every
  later revert failed with "already exists". Names are now unique per attempt.
- **Reverting a running VM returned a generic 500.** It is now `409 VM_RUNNING` ("stop it first and retry").
- **Snapshot rejected by the cluster** (for example the KubeVirt `Snapshot` feature gate being off) returned a bare 500 and logged
  nothing. It is now `422 SNAPSHOT_REJECTED` with the webhook's reason, and the cause is logged.
- Revert, snapshot delete and backup restore classified only the outer error context, so real causes (not found, conflict) were
  reported as 500s. They now classify and log the full cause chain.
- `GET /api/backups/jobs/{id}` for an unknown id returned 500; it is now 404.
- **Password checks no longer run on the async workers.** bcrypt (cost 12) ran inline in the login handler, so a burst of logins
  stalled every other request. Login, re-auth and change-password now verify on the blocking pool.
- **Sign-in:** the "where do I find the password?" help moved into the card and shows on both steps (it vanished once a username
  was remembered), with a Copy button for the `zorvia-auth` command.
- VM Advanced tab says so when host CPU/NUMA topology is unavailable instead of hiding the section.

### Changed

- TypeScript is pinned to 5.9 (`~5.9.3`) and Dependabot skips major TypeScript bumps: 7.0 broke `npm ci` against
  `typescript-eslint` (peer range `<6.1.0`), which had kept the web CI jobs red.

### Known limitations

- Login still costs about 1.3 s on the default 500m CPU limit (bcrypt cost 12), and a burst of logins is slow because the
  pod's CPU quota is shared. Raise the CPU limit for login-heavy installs.
- `/api/system/cpu/topology` and `/api/system/numa/topology` are not implemented (501); the Advanced tab hides CPU pinning
  and NUMA controls.
- Off-cluster backup, restore and recovery drills were not re-validated in this pass (no S3 target on the test host), and
  live migration needs a second schedulable node.

## [0.4.0] - 2026-10-03

The production-platform release: what ships here is the work behind [docs/SUPPORT_MATRIX.md](docs/SUPPORT_MATRIX.md) (measured
results on one reference stack, and what is not yet validated) and [docs/FEATURE_MATURITY.md](docs/FEATURE_MATURITY.md).

**Highlights**

- **Data protection you can prove:** encrypted off-cluster S3 backups with read-back verification, restore (including Block volumes),
  recovery drills, durable operations that survive restarts.
- **Identity and tenancy:** namespace allow-lists for users and API tokens, TOTP secrets sealed at rest (local key or Vault Transit),
  OIDC group-to-role mapping, certificate hot reload, a security audit's fixes.
- **High availability (Beta):** PostgreSQL store (users, operations, audit, schedules, shared lockout) and a two-replica Helm profile
  (`values-ha.yaml`).
- **Guests:** Zyvor guest agent (GuestKit v1.2.5) with application-consistent snapshots, read-only guest views, a Guest agent tab.
- **Hardware (Experimental):** GPU/vGPU/SR-IOV passthrough, NUMA/hugepages/dedicated CPUs, permit/remove devices from the console.
- **Console:** passthrough devices page, guest agent tab, sign-in page explains how to get the admin password.

**Upgrade notes**

- **CLI is restructured into nested subcommands** (breaking): `zorvia create` is now `zorvia vm create`, and so on. `zorvia --help` and
  `zorvia commands` show the current syntax.
- **Lab mode is no longer set by the shipped manifests.** A lab deployment that relied on the default admin password or shared API
  key must set `ZORVIA_LAB_MODE=1` explicitly (or create real credentials with `scripts/create-auth-secret.sh`). `ZORVIA_JWT_SECRET`
  must be at least 32 bytes outside lab mode.
- **Read access is tighter:** Viewers can no longer read audit logs, webhooks or VM logs; deleting backups and snapshots needs `vm.delete`.
- **Pods and sockets:** `/ws/console` and `/ws/vnc` need `vm.power`, `/ws/ssh` and pod sockets need `cluster.admin`.
- **SQLite remains the default store.** PostgreSQL is opt-in (`ZORVIA_DATABASE_URL`, optional one-time `ZORVIA_DATABASE_IMPORT=1`); the
  chart refuses `replicaCount > 1` without it. Existing Zyvor-agent VMs created before this release keep their old agent
  (see docs/GUEST_AGENT.md).
- The Helm chart gains `devices.managePermitted`, `ha.acceptLocalState` and `database.*` values; the service account may now `list`
  network-attachment-definitions.

### Added (passthrough devices, complete)

- Permit/remove passthrough devices in the KubeVirt CR from Zorvia (`POST`/`DELETE /api/v1/devices/permitted`, cluster.admin, audited;
  Helm `devices.managePermitted` adds the `patch` right on `kubevirts`; optimistic-concurrency merge patch). NUMA passthrough
  (`cpu_numa_passthrough`), hugepages and dedicated-CPU placement rules and node checks (static CPU manager label, free hugepages),
  SR-IOV pool inventory with free VFs, device-kind hints, a **Passthrough devices** console page and NUMA/hugepage options on
  Create VM. Checked against a real KubeVirt API (server-side dry runs and live permit/remove); still not run on a GPU or SR-IOV NIC.
  See docs/DEVICES.md.

### Changed

- The pinned Zyvor guest agent is GuestKit **v1.2.5**, which freezes filesystems through its privileged helper; the `CAP_SYS_ADMIN` drop-in is now only written for a mirrored or older package (`ZORVIA_GUEST_AGENT_URL`).

### Fixed

- With PostgreSQL the failed-login lockout is shared by all replicas (`login_failures`); before, each replica counted separately, so N replicas allowed N times the attempts.

- While PostgreSQL is unreachable the API answered 401 (clients sign the user out) and requests could hang for minutes. It now answers
  503 `AUTH_STORE_UNAVAILABLE` with `Retry-After`, bounds every database request (`ZORVIA_DATABASE_TIMEOUT_SECS`, default 8 s), and
  connects with a 5 s timeout and keepalives.

- `guest_agent: zyvor` guests could not be snapshotted online when they had PVC-backed disks: the packaged agent unit has no
  capabilities, so its `fsfreeze` failed and KubeVirt failed the snapshot. Cloud-init now adds a systemd drop-in granting
  `CAP_SYS_ADMIN` (ambient) to the agent. Existing Zyvor-agent VMs need the drop-in (docs/GUEST_AGENT.md).

### Added (GuestKit integration)

- `GET /api/vms/{name}/guest/agent` and `/guest/inventory/{packages|users|certificates|containers|security}`: read-only
  views from inside the guest through the Zyvor agent (JSON-RPC over the QGA channel via `virsh` in the launcher pod; fixed
  read-only method set). Snapshots and off-cluster backups run the guest's pre-snapshot hooks and record `guest_quiesce`
  (application / filesystem / crash); recovery drills add `guest_probe`. See docs/GUEST_AGENT.md.

### Added (PostgreSQL backend, phase 4: shared documents and two-replica chart)

- Schedules, warm pools, alerts, webhooks and migration history are stored in PostgreSQL when configured (files remain the fallback
  and the default). The chart accepts `replicaCount > 1` with a database, leader election and `ha.acceptLocalState: true`
  (`values-ha.yaml`: emptyDir `/data`, rolling updates, PodDisruptionBudget, anti-affinity); without them it refuses.
  Commercial-offerings records and the JSONL audit sidecar stay per replica.

### Added (PostgreSQL backend, phase 3: audit trail)

- The audit trail is written to and read from PostgreSQL (`ZORVIA_DATABASE_URL`), so every replica shows one trail; one-time import of an
  existing `audit.db` with `ZORVIA_DATABASE_IMPORT=1`. Failed audit writes are now logged instead of silently dropped.

### Added (PostgreSQL backend, phase 2: operations)

- The durable operations queue also runs on PostgreSQL (`ZORVIA_DATABASE_URL`). Idempotency keys are claimed by the insert itself, so
  racing replicas create one operation; start-up recovery on a shared store skips operations with a live heartbeat.

### Added (PostgreSQL backend, phase 1)

- Users, tokens and session revocations can live in PostgreSQL (`ZORVIA_DATABASE_URL`, Helm `database.*`) instead of SQLite, through
  a small SQL layer that runs the same queries on both. One-time import of an existing `auth.db` (`ZORVIA_DATABASE_IMPORT=1`).
  Cross-replica race tests (token revocation, TOTP replay) run against a real Postgres. Audit and JSON
  state are still per replica, so active/active is not complete yet. See docs/POSTGRES.md.

### Added (GPU / SR-IOV passthrough)

- `devices` on `POST /api/vms` (GPUs and host devices emitted as KubeVirt `gpus`/`hostDevices`), a preflight that refuses
  VMs the cluster cannot schedule (422 with reasons), `GET /api/v1/devices` inventory and `POST /api/v1/devices/preflight`,
  an SR-IOV network check, a Create VM section, and read access to the KubeVirt CR in the RBAC. Experimental: not run on
  real GPU/SR-IOV hardware. See docs/DEVICES.md.

### Added (key provider)

- Optional encryption of TOTP secrets at rest: local AES-256-GCM key (`ZORVIA_KEY_FILE`/`ZORVIA_KEY_HEX`, with rotation) or HashiCorp
  Vault Transit (`ZORVIA_VAULT_*`); existing secrets are sealed at startup; values are bound to their user. New
  `DELETE /api/v1/users/{id}/totp` (users.admin) resets a user's 2FA (lost authenticator or lost key). See
  docs/KEY_PROVIDER.md.

### Added (enterprise identity)

- OIDC group-to-role (and namespace) mapping: `ZORVIA_OIDC_GROUP_ROLES`, `ZORVIA_OIDC_GROUPS_CLAIM`,
  `ZORVIA_OIDC_DEFAULT_ROLE`; applied at every sign-in, revokes sessions on change, denies unmatched users by
  default. See docs/OIDC.md.

### Added (TLS rotation)

- The API server hot-reloads its TLS certificate and key when the files change (`ZORVIA_TLS_RELOAD_SECS`, default
  60; a failed reload keeps the previous certificate). See docs/TLS_ROTATION.md.

### Changed

- `s3-immutable-backup` (off-cluster backup, restore, drills, key check) is now **Beta**: verified end to end on two CSI
  drivers (Rook-Ceph RBD incl. Block volumes, and the hostpath driver). Limits are listed in
  docs/FEATURE_MATURITY.md and docs/SUPPORT_MATRIX.md.

### Added (Block restore)

- Off-cluster restore into Block volumes: the manifest records `source_block`, restores default to the source's
  volume mode, and `volume_mode` (`Block`/`Filesystem`) on the restore request overrides it. See
  docs/OFFCLUSTER_BACKUP.md.

### Added (guest agent)

- `guest_agent` on `POST /api/vms` (`zyvor` | `qemu` | `none`, default `ZORVIA_GUEST_AGENT`) installs
  GuestKit's Zyvor guest agent (checksum-verified, pinned release, mirrorable) or qemu-guest-agent through
  cloud-init; Create VM page selector. See [docs/GUEST_AGENT.md](docs/GUEST_AGENT.md).

### Added (backup key check)

- `POST /api/backups/offcluster/{id}/verify-key`: proves the configured encryption key still
  decrypts a stored backup (first part of each disk) without a restore. See
  [docs/OFFCLUSTER_BACKUP.md](docs/OFFCLUSTER_BACKUP.md).

### Added (maintenance)

- `GET /api/v1/maintenance/plan?node=` (cluster.admin): read-only pre-drain plan per VM (live-migrate
  destination, downtime, no destination), from KubeVirt's migratability, RWO volumes, pinned
  devices and destination capacity. See [docs/MAINTENANCE.md](docs/MAINTENANCE.md).

### Added (validation)

- `tests/e2e/guest.sh`: real-guest E2E (boot, snapshot, data snapshot on CSI storage,
  off-cluster backup/restore/recovery drill, live migration when two nodes exist, API
  restart) and [docs/SUPPORT_MATRIX.md](docs/SUPPORT_MATRIX.md) with the first measured
  results and an explicit list of what is not validated.
- Chart refuses `replicaCount > 1` on a ReadWriteOnce volume; [docs/HA.md](docs/HA.md).

### Added (Block-mode backup)

- Off-cluster backup accepts `volumeMode: Block` source volumes (raw-device read; restore
  writes a `disk.img` file). Verified on Ceph RBD with matching SHA-256.

### Added (migration cutover guards)

- Admin VMware Imports console: readiness checks, explicit target networking,
  wave progress, boot policy and cancellation.
- Same-namespace Multus/pod NIC mappings with validation and optimistic
  resourceVersion checks before cutover; optional guest-agent readiness.
- Import preflight blocks on unreadable resources and existing root
  PVCs/DataVolumes, and rechecks names at execution time.
- Import Jobs always deploy stopped guests. Cancellation and failure delete
  only the exact Job UID, preserving VM disks for operator inspection. This
  replaces automatic name-based VM/PVC cleanup; see `docs/VM_IMPORT.md`.
- Scheduler election fails closed, retries initialization, honors foreign lease
  duration, bounds API waits and expires local authority with a monotonic
  deadline; see `docs/SCHEDULER_LEADERSHIP.md`.
- Small Clippy cleanups for the current stable toolchain, without changing
  tenancy, WebSocket permissions or backup HTTP response behavior.

### Added (live fleet inventory)

- Experimental live fleet inventory and administrator console at `/app/fleet`:
  explicit remote kubeconfig/context/namespace enrollment, paginated read-only
  nodes/VM collection, bounded probes, shared refresh cache, partial totals,
  unknown counts, stale-response warnings, and inventory search. Fleet reads
  require `cluster.admin`; credentials and remote errors are never exposed.
  See `docs/FLEET.md` for enrollment, minimal RBAC, and live-validation limits.

### Security

- API tokens can be restricted to a namespace allow-list at creation (`namespaces`), enforced like
  user restrictions; see docs/TENANCY.md.

- Bootstrap admin password goes to a 0600 file instead of the log; OIDC JWKS cache with
  refresh on unknown `kid`, `azp`/`nbf`/`iat` checks.

- TOTP replay protection, no disabled-account/username enumeration by response or timing, and
  fail-closed API-token expiry (PR `fix/audit-low`).

Findings from an identity and tenancy audit (all server-side; PRs #138-#141):

- **VM sockets are permissioned.** `/ws/console` and `/ws/vnc` require `vm.power`,
  `/ws/ssh` requires `cluster.admin` (a Viewer could previously open all three).
  VM names are validated, cross-origin WebSocket handshakes are refused, and
  sessions are audited.
- **MFA.** Re-enrolling TOTP while 2FA is on needs the password and a current code and
  revokes sessions. New `POST /api/v1/auth/password` and `POST /api/v1/auth/logout`.
- **Hardening.** Failed-login lockout (8 / 15 min per username); `ZORVIA_JWT_SECRET`
  must be 32+ bytes; lab mode removed from the shipped manifests.
- **Least privilege reads.** Audit logs/stats, webhooks, the Atlas audit export and VM
  logs are no longer readable by Viewers; deleting backups/snapshots needs `vm.delete`.
- **Tenancy.** Per-user namespace allow-lists (`PUT /api/v1/users/{id}/namespaces`),
  enforced on every request, failing closed — see [docs/TENANCY.md](docs/TENANCY.md).
- **OIDC.** State bound to the browser by cookie (login CSRF), session token returned
  in the URL fragment, and strict `kid` handling.
- **PAM sessions** can be revoked via logout.

### Added (durable operations, backup, import)

- **Durable operations** (SQLite, leader-elected reconciler, retries that survive
  restarts) with admin `GET /api/operations` and cancel.
- **Verified off-cluster backup** to S3 (including an Atlas-provisioned bucket):
  per-part AES-256-GCM, read-back verification, Object Lock, restore, recovery drills,
  retention — [docs/OFFCLUSTER_BACKUP.md](docs/OFFCLUSTER_BACKUP.md).
- **VMware import** through h2kvm Jobs with waves, preflight and rollback —
  [docs/VM_IMPORT.md](docs/VM_IMPORT.md).
- Refreshed image catalog (only images that exist on `quay.io/containerdisks`).

### Added

- **`zorvia adopt`** — read-only report on the VMs Zorvia can see and which
  GA/Beta capabilities apply, with `-A` and `-o table|json|yaml`; also
  `GET /api/v1/adopt/report`. Shared logic in `src/adopt`.
- **Rescue mode** — the Rescue tab's frontend (built but never wired) now
  has a real backend: `POST /api/vms/:name/rescue` (set-hostname,
  inject-ssh-key, enable-ssh) creates a privileged Kubernetes Job that
  mounts the VM's own PVC and runs a new `rescue-agent` binary against it
  via [GuestKit](https://github.com/zyvorai/guestkit) (`Guestfs::set_hostname`/
  `set_ssh_authorized_keys`, and the same systemd-enable symlink trick
  GuestKit's own CLI uses). `GET`/`DELETE /api/vms/:name/rescue/:job_name`
  poll/clean up the job. `cluster.admin`-gated end to end, same as the Pods
  page — see [docs/RESCUE.md](docs/RESCUE.md). Reset-password,
  install-packages, and disk-inspect stay on the tab marked "Not yet
  available" rather than calling a route that doesn't exist — each needs
  its own follow-up (Linux has no direct password mutator in GuestKit;
  package install needs guest network egress from inside a privileged Job;
  inspect needs its own API research).
  `guestkit` is pinned to a `git` revision of `zyvorai/guestkit`, not a
  crates.io version — the published `guestkit` crate is stale, from a
  different repo, and LGPL-3.0-or-later, not the Apache-2.0 source this is
  pinned to — and is only pulled in by the new opt-in `rescue-agent` Cargo
  feature/binary, never the main server's dependency graph. New
  `deploy/rescue-agent.Dockerfile` + a best-effort CI job build and push
  its container image independently of the main release.

- **Atlas DataBridge (cloud-to-edge DB migration)** — the final piece of the
  Atlas storage integration plan. `GET|POST /api/v1/atlas/databridge/
  sources`, `GET|DELETE .../sources/:id`, `POST .../sources/:id/discover`,
  `GET|POST .../plans`, `GET|DELETE .../plans/:id`, `POST .../plans/:id/
  {assess,provision,full-load,validate,cutover,rollback}`, `POST .../
  plans/:id/cdc/{start,stop,restart}`, `GET .../edge-clusters[/:id]`,
  `DELETE .../edge-clusters/:id`, `GET .../cdc-streams[/:id]`, `GET|POST
  .../object`, `GET|DELETE .../object/:id` (delete returns `204`), `POST
  .../object/:id/start`, `GET .../validations[?plan_id=]`, `GET .../
  cutovers`. New top-level page (`/app/databridge`,
  `web/src/pages/DataBridge.tsx`) rather than a Storage-page section — a
  genuinely different product domain from VM/storage provisioning, per the
  plan. Covers the full staged pipeline (source → discover → plan →
  assess → provision → full-load → cdc → validate → cutover → rollback)
  plus the independent object-store (S3→RGW) migration leg.
  `cutover`/`rollback` are guarded on Atlas's own side (validated + passed
  validation + CDC lag under 10s; existing cutover + open rollback
  window) — Zorvia relays Atlas's specific errors rather than duplicating
  the checks, and the UI's confirm dialogs describe the preconditions up
  front. Verified live end-to-end against a real `atlas-gateway`: a full
  plan pipeline through a real rejected-cutover-before-validation `409`,
  a real rejected-cutover-while-CDC-lag-too-high `409` (confirming the
  fake driver's lag decays via its reconciler over real wall-clock time,
  not instantly), successful cutover once lag drained, and rollback. Also
  found and documented: source delete is refused (`409`, naming the
  referencing plan) while a plan still exists, but plan/edge-cluster/
  object-migration delete is unconditional — a repeat delete of an
  already-deleted id still returns success, same quirk as `DELETE
  /dr/peers/:id`.

- **Atlas governance** — `GET /api/v1/atlas/tenants`, `GET /api/v1/atlas/policies`,
  `GET .../tenants/:id/policies`, `PUT|DELETE .../tenants/:id/policies/:intent`,
  `GET|PUT .../tenants/:id/quota`, `POST .../volumes/:id/schedule`,
  `GET .../schedules`, `DELETE .../schedules/:id`,
  `GET|PUT .../volumes/:id/labels`, `GET .../volumes/:id/bindings`.
  New `web/src/pages/storage/AtlasGovernanceSection.tsx` covers tenant
  quota editing and schedule create/list/delete — the day-2 operations an
  operator actually reaches for; tenant policy overrides and volume
  labels/bindings are proxied but deliberately have no UI yet.
  **Deliberately excludes Atlas's own console authentication** (`/auth/
  login`, `/auth/users*`, `/auth/tokens*`) from proxying entirely — those
  manage Atlas's own accounts, not Zorvia's, and this is a permanent
  security-boundary exclusion, not a "not yet". Verified live against a
  real `atlas-gateway`: tenant quota get/put, policy override put/list/
  delete (with a real 404 on deleting an already-removed override),
  schedule create/list/delete (with a real 404 on double-delete), and
  volume labels get/put all round-trip correctly.

- **Atlas observability** — `GET /api/v1/atlas/metrics/{summary,ceph,history,forecast}`,
  `GET .../alerts[?state=]`, `POST .../alerts/evaluate`,
  `POST .../alerts/:id/{ack,silence,resolve}`, `GET .../audit`,
  `GET .../audit.csv` (raw CSV passthrough), `GET .../chargeback`,
  `GET .../policy-drift`, `GET .../events`. Atlas alerts now surface on
  Zorvia's existing `/app/alerts` page as an additional source (tagged
  "Atlas", with ack/silence/resolve actions) instead of a second
  disconnected alerts UI — Zorvia already has a real alerts feature.
  Audit/chargeback/policy-drift/metrics get simple read-only views scoped
  to the Atlas area of the Storage page (new
  `web/src/pages/storage/AtlasObservabilitySection.tsx`) rather than being
  merged into Zorvia's own audit-trail or cost/FinOps surfaces. Verified
  live against a real `atlas-gateway`: the full alert lifecycle
  (evaluate → ack → silence → resolve, with a real audit trail entry per
  action and a real 404 on re-resolving an already-resolved alert), all
  four metrics endpoints, and audit-CSV/chargeback/policy-drift/events
  round-trip correctly.

- **Atlas AI-assisted insights** — `POST /api/v1/atlas/ai/advisor`,
  `GET .../ai/anomalies`, `GET .../ai/incidents`, `POST .../ai/what-if`.
  Compute-only despite the `POST` verbs on advisor/what-if — every response
  carries `can_execute: false`; the local deterministic advisor is always
  available, an optional external provider (configured on Atlas's side)
  can only rewrite the executive-summary text, never the risk score or
  evidence. New `web/src/pages/storage/AtlasAiSection.tsx` card: ask-the-
  advisor with a free-text question, an anomalies/correlated-incidents
  read view, and a what-if capacity projector — always passes `mode:
  "local"` so loading the Storage page never triggers a real external-
  network call on Atlas's behalf. Verified live against a real
  `atlas-gateway`: advisor returns real evidence (capacity/alerts/failed-
  jobs), anomalies/incidents return the documented shape, and what-if
  projects a capacity/risk delta without mutating anything.

- **Atlas disaster recovery (RBD mirroring)** — `GET|POST /api/v1/atlas/dr/peers`,
  `DELETE .../dr/peers/:id`, `GET .../dr/mirrors`, `GET .../dr/status`,
  `GET .../dr/preflight`, `POST .../dr/mirrors/:id/{promote,demote}`,
  `POST .../dr/mirrors/:id/rpo`, `POST .../dr/failover`, and
  `POST|DELETE .../volumes/:id/mirror`. Atlas's own source labels this
  "scaffolding — real ops UNVERIFIED without a 2nd cluster"; `promote`/
  `demote`/`failover` require Zorvia's strictest `cluster.admin` permission
  (checked before the general `storage.admin` rule covering the rest of
  Atlas), stricter defense-in-depth beyond Atlas's own token-role check
  since these routes can flip which cluster is primary. New
  `web/src/pages/storage/AtlasDrSection.tsx` shows a persistent (non-
  dismissable) warning quoting that caveat plus this deployment's real
  `dataplane_verified` state, and gates promote/demote/failover behind the
  same confirm-dialog pattern used elsewhere, naming preflight blockers in
  the confirmation text when preflight isn't `ready`. Verified live against
  a real `atlas-gateway`: peer register/delete, mirror enable/disable, the
  promote/demote role-transition guards (409 on an invalid transition),
  `rpo` recording, and `failover`'s `confirm=true` requirement (400
  without it) all round-trip correctly — this exercises the control-plane
  catalog and RBAC, not a live two-site `rbd mirror` data-plane drill,
  which needs a second real Ceph cluster neither this repo nor Atlas's own
  dev instance has. Also found and documented: `DELETE /dr/peers/:id` is
  unconditional on Atlas's side (no rows-affected check) and always
  returns `{"deleted":true}`, even for a nonexistent id, unlike backend/
  bucket/backup delete which 404.

- **Atlas backend/RBD/bucket UI** — the Storage page's Atlas section now
  exposes the backend, RBD, and object-store bucket lifecycle proxied in
  the three prior entries below: backend create/discover/cordon/uncordon/
  delete inline in the main Atlas card, plus two new sibling cards
  (`web/src/pages/storage/AtlasRbdSection.tsx`,
  `AtlasBucketsSection.tsx`) for RBD image create/resize/delete (grouped
  by pool) and bucket create/delete. Split the growing inline Atlas block
  out of `RookStorage.tsx` into `web/src/pages/storage/AtlasSection.tsx`
  as part of this change rather than letting one file keep growing.
  Deliberately out of scope for the UI: RBD clone/migrate/flatten/QoS/
  snapshots, bucket object-level operations, and backup/restore creation
  — the backend routes exist and are proxied, just not this pass's UI.

- **Atlas object-store buckets + backups/restores** — bucket CRUD, object
  list/delete/upload-url/download-url/prune (presigned S3 URLs — bytes
  never transit through Zorvia or Atlas), `POST /api/v1/atlas/backup-jobs`,
  `POST /api/v1/atlas/restore-jobs`, `GET|DELETE /api/v1/atlas/backups[/:id]`.
  This completes Phase 2 of the Atlas storage integration (backend
  lifecycle, RBD images, object-store — everything except frontend UI for
  the newer pieces). Verified live: create returns Atlas's real job
  envelope, reads work, and 404s on a nonexistent bucket/volume/backup are
  real Atlas errors, not client-side guesses. Bucket/backup *creation*
  itself needs a real Kubernetes cluster attached to Atlas to fully
  succeed (same constraint already documented for volume creation) — not
  exercisable end-to-end against the no-kubeconfig local dev instance used
  for these tests, so the happy path is verified by contract (request/
  response shapes, job envelope, auth) rather than a completed job.

- **Atlas RBD image ops** — `GET|POST /api/v1/atlas/rbd-images[?pool=]`,
  `DELETE .../{pool}/{image}`, `clone`/`resize`/`migrate`/`flatten`/`qos`,
  snapshot create/list/rollback/delete, and `POST
  /api/v1/atlas/rbd-usage/refresh`. RBD images are a separate identity space
  (`rbd:<pool>/<image>`) from the `StorageVolume` abstraction the volume
  routes use. Verified live against a real `atlas-gateway`: full lifecycle
  (create → resize → qos → snapshot → rollback → delete) and clone+flatten
  both round-trip correctly.

- **Atlas backend lifecycle + OSD ops** — `POST/DELETE /api/v1/atlas/backends`,
  discover/cordon/uncordon, `GET|POST /api/v1/atlas/maintenance` (pause/resume
  Atlas's job engine), `GET /api/v1/atlas/maintenance/orphans`,
  `GET /api/v1/atlas/upgrade/preflight`, `GET /api/v1/atlas/osds` +
  `out`/`in`/`reweight`. Unlike the volume writes, backend lifecycle is
  synchronous on Atlas's side (no job envelope); OSD ops are async jobs, same
  shape as volumes. Verified live against a real `atlas-gateway`: backend
  create → cordon → uncordon → delete, maintenance pause/resume, and OSD
  out/in all round-trip correctly.

- **Atlas job status polling** — `GET /api/v1/atlas/jobs[/:id]`,
  `POST /api/v1/atlas/jobs/:id/cancel`. Every Atlas write (volume
  create/expand/delete) returns a `202` + job id that Zorvia previously
  never checked again; this closes that gap end to end. Verified live:
  cancelling an already-terminal job correctly returns Atlas's real `409`.
  The Storage page's Atlas section now polls the returned job to a
  terminal state after every create/expand/delete and toasts the real
  outcome (not just "requested"), and shows a "Recent jobs" list with a
  Cancel action on non-terminal jobs.

- **Atlas storage integration (optional)** — `ATLAS_URL`/`ATLAS_TOKEN` wires
  Zorvia to Atlas, the Zyvor-suite storage control plane, mirroring the
  existing Kryton integration pattern. Read-only inventory (backends,
  clusters, pools, Ceph status/capacity, storage classes, volumes) plus
  volume create/expand/delete (`owner: {product: "zorvia", ...}` tags a
  created volume so it's traceable back to a Zorvia VM in Atlas's own
  inventory; delete always passes `confirm=true` and lets Atlas decide
  whether that was actually required). New `src/atlas/` client module,
  `/api/v1/atlas/*` routes (always registered, `503 ATLAS_DISABLED` when
  unconfigured), an Atlas section with inline create/expand/delete controls
  on the existing Storage page (`/app/storage`) alongside Rook-Ceph, an
  `Atlas` platform-status line, and
  [docs/ATLAS_INTEGRATION.md](docs/ATLAS_INTEGRATION.md). Absent by default —
  nothing changes unless `ATLAS_URL` is set. Verified live against a real
  running `atlas-gateway` (dev config, fake Ceph driver), not just code
  review — all volume-mutating routes are genuinely async (`202` + a job
  envelope, not a finished result).

### Changed

- **Docs: README is a landing page.** The detail moved into `docs/` (getting-started, whats-inside, console-and-api, profiles-blueprints-templates, day-2-ops, operator-toolkit, platform-surface, config-and-library, develop, roadmap); hero and badges restyled with a light/dark share card.
- **CLI restructured into Cilium/kubectl-style nested subcommands, with colored `--help`** —
  **breaking**: the ~180 previously-flat top-level commands (`zorvia create`,
  `zorvia migrate`, `zorvia ha-config`, ...) now live under 25 category
  groups (`zorvia vm create`, `zorvia migration migrate`,
  `zorvia ha ha-config`, ...): `vm`, `template`, `profile`, `blueprint`,
  `advisor`, `snapshot`, `monitor`, `disk`, `network`, `migration`, `ha`,
  `backup`, `security`, `cost`, `automation`, `observability`, `tenancy`,
  `inventory`, `maintenance`, `placement`, `dev`, `change`, `guest`, `api`,
  `config` — plus `init`, `info`, and `commands` staying top-level, same as
  `git init`/`git --version`. `zorvia --help` now shows every group with a
  one-line description instead of one undifferentiated ~180-entry list, via
  a real `clap::builder::Styles` (colored headers/usage/literals/
  placeholders, matching the palette `tui::colors::cli` already uses
  elsewhere) rather than a hand-styled wrapper. `zorvia commands` is
  regenerated to show the same grouping with the new two-word invocations.
  Every flag, positional argument, and handler behavior is unchanged —
  only the subcommand path changed. Shell completions (`zorvia completions`)
  pick up the new structure automatically since they're generated from
  `Cli::command()`, not hand-maintained. Builds on the color-crate
  consolidation (`colored` as the one CLI/TUI color crate, `miette` for
  top-level error rendering) shipped just before this.
  **Docs and example scripts referencing the old flat commands are being
  updated in a follow-up pass** — `--help`/`zorvia commands` are the
  authoritative source of the current syntax in the meantime.

## [0.3.4] - 2026-09-27

### Added

- **Golden image capture from a running VM** — `POST /api/images/from-vm/:vm_name` clones a VM's PVC/DataVolume-backed disk into a standalone CDI DataVolume (`GET /api/images/convert/:id` polls the job). The Create VM "save as golden image" flow previously called routes that were never implemented server-side and silently 404'd. VMs with only an ephemeral (blank/containerdisk) disk now get a clear `400 NO_PERSISTENT_DISK` instead.

### Fixed

- **CDI PVC-clone missing `accessModes`** — `data_volume_clone_manifest()` (shared by the new golden-image route and the existing Clone VM feature) didn't set an explicit `accessModes` on the clone DataVolume's storage spec, so cloning a PVC-backed VM's disk failed with `ErrClaimNotValid` on any StorageClass without a StorageProfile default (e.g. k3s's built-in `local-path`) — the same fix already applied to the cloud-image-download path.

### Changed

- **README rewrite** — tighter marketing pitch (five-verb hook: create/operate/reach/govern/prove), the 24-row "Why Zorvia" table regrouped into six scannable highlight clusters under a new "What's inside" heading, a live demo GIF added to the Console gallery, and regenerated social preview cards.

### Removed

- **Dead frontend API functions** — `getSnapshotTree`, `getAuditLog`, `getBackup`, `getBackupStats` called backend routes that never existed and were unused by any page.

### Changed

- **README + docs polish** — Netra-style hero (docs CTA, five-step “What you get”, live console gallery), Helm install + Fabric API quick table, new [docs/LAB.md](docs/LAB.md) (deploy, auth Secret, `lab-smoke.sh`), docs index refresh, audit export section in [docs/WEB_CONSOLE.md](docs/WEB_CONSOLE.md).

### Fixed

- **VM serial console input** — keystrokes never reached the guest: xterm.js sends text WebSocket frames and KubeVirt's console only reads binary ones. The proxy now forwards text as binary, so Enter brings up the `login:` prompt.
- **Disk Images prompt** — shows the real `zorvia images` command instead of a non-existent `zorvia images ls -l`.
- **Repo hygiene** — `.gitignore` covers `web/test-results/`, `web/playwright-report/` and `.cursor/*.log`.
- **Top-nav admin gating** — direct top-nav links now honor `adminOnly` (previously only mega-menu items were filtered).
- **JWT / Lease lab auth** — `jsonwebtoken` rust_crypto feature; Kubernetes Lease `MicroTime` formatted with exactly six fractional digits so leader election renew succeeds.

### Added

- **Pods RBAC self-check** — `GET /api/v1/pods/capabilities` (SelfSubjectAccessReview for `pods/log`, `pods/exec`, `pods` delete); the Pods page greys out actions whose ClusterRole rule is missing and shows a notice naming it, instead of failing on click after an upgrade.
- **Pods page extras** — **Events** and **YAML** panels (Terminal.app black; events colored by type with `×N` repeats, YAML syntax-colored with line numbers, copy/download), **Restart** (controller-owned pods only — `virt-launcher`/Job pods refused with 409) and **Delete** with confirmation, and **logs in a new tab** at `/app/pods/:ns/:name/logs`. New `DELETE /api/v1/pods/{ns}/{pod}`, `POST …/restart`, `GET …/events`, `GET …/yaml` (all `cluster.admin`, audited). RBAC adds `pods` delete.
- **`zorvia images` CLI** — lists the same disk image catalog as `GET /api/images` / `/app/disk-images` (`-o table|json|yaml`); catalog now shared via `kube::catalog::disk_image_catalog()`.
- **Terminal.app look everywhere** — VM serial console and in-browser SSH use the black Terminal.app profile (fit-to-window, copy-on-select, title-bar reconnect); Event Stream renders in a black terminal with filter/pause/clear in the title bar.
- **Colorizer unit tests** — Vitest coverage for the log colorizer and YAML tokenizer; quoted access-log request lines (`"GET /x HTTP/1.1"`) now highlight the method.
- **Pods page — Terminal.app logs & exec** — admin-only `/app/pods` (top-nav link) lists every pod across all namespaces with a namespace filter, search, status chips and 10 s refresh. Bottom panel (resizable, maximizable) opens a black macOS Terminal.app-style xterm for **live logs** (colorized levels / klog / JSON / logfmt / HTTP, container select, tail, timestamps, previous, find, pause, download) or an **interactive shell** (`auto`/`bash`/`sh`, resize, exit code, copy-on-select). New `GET /api/v1/pods`, `GET /api/v1/namespaces`, `/ws/pods/{ns}/{pod}/logs`, `/ws/pods/{ns}/{pod}/exec` — all `cluster.admin`, DNS-1123 name validation, fixed shell argv; exec start/end audited at High severity (`exec`, `view_logs` actions). RBAC adds `pods/log` get and `pods/exec` create,get. Docs: [docs/PODS.md](docs/PODS.md).
- **Disk Images terminal listing** — `/app/disk-images` renders the catalog as a black Terminal.app `ls -l` view: color-coded format / size / registry refs, `grep` filter in the title bar, keyboard-selectable rows.
- **Social / README share cards** — rebuildable HTML → PNG/JPG under [`docs/social/`](docs/social/README.md) (`zorvia-share-card.png` for README hero + docs Open Graph; `zorvia-social-card.jpg` for LinkedIn/X). Website serves `../docs/social` and sets `themeConfig.image`.
- **Positioning refresh** — tagline and about copy centered on “the control plane for KubeVirt VMs” (README, docs site hero, social cards).
- **Security hardening** — pin GitHub Actions and container base images by digest; tighten workflow `permissions`; fix sign-in XSS (`js/xss-through-dom`); bump `jsonwebtoken` 10.x + website overrides for Trivy CVEs; migrate `totp-rs` 6 Builder API.
- **Secure OIDC (Beta)** — opt-in with `ZORVIA_OIDC_ENABLED=1`: OpenID discovery, PKCE S256, authorization-code token exchange, JWKS-verified `id_token` (iss/aud/nonce/exp), JIT local user (`oidc:<sub>`), then mint a normal Zorvia JWT with `token_version` revocation. Docs: [docs/OIDC.md](docs/OIDC.md).
- **Phase 5 enterprise plan APIs** — gated by `ZORVIA_EXPERIMENTAL=1` + `ZORVIA_FEATURE_*`: S3 immutable backup, Transiva, golden pipeline, cross-cluster DR, GPU/NUMA placement, fleet inventory (`/api/v1/enterprise/...`). Dry-run plans only; admin RBAC required. Docs: [docs/PHASE5_ENTERPRISE.md](docs/PHASE5_ENTERPRISE.md).
- **Expanded GitHub CI** — Helm lint/template, ShellCheck, actionlint, Hadolint, typos, kubeconform, CodeQL, Scorecard, Trivy, Semgrep, coverage, MSRV, nightly, rustdoc, feature matrix, Docker on PRs, dependency-review, PR labeler/stale/title lint, lockfile checks, license/docs gates, security-secret scan, web/website dedicated workflows.
- **CI hardening follow-ups** — remote deploy generates random lab auth secrets (no fixed JWT/password in tree); Playwright config valid for ESLint; Scorecard/Trivy action pins fixed.
- **Feature maturity registry** — `GET /api/v1/features` and `docs/FEATURE_MATURITY.md` (GA / Beta / Experimental / Model-only). Model-only surfaces (`ai-troubleshoot`, `dr-replication`) require `ZORVIA_EXPERIMENTAL=1`.
- **Supply-chain CI** — Dependabot, CODEOWNERS, `deny.toml`, `.github/workflows/supply-chain.yml` (audit/deny/SBOM/gitleaks).
- **E2E skeletons** — Playwright console smoke (`web/e2e`) and kind/KubeVirt workflow stubs.
- **Release hardening** — GHCR image digests, optional cosign keyless sign, `SHA256SUMS` on GitHub Releases; Helm `image.digest` pinning for production.
- **Upgrade guide** — `docs/UPGRADE.md` for 0.3.2 → 0.3.3+.
- **Helm chart** (`charts/zorvia`) with `values-lab.yaml` and `values-production.yaml`: Ingress/cert-manager hooks, PDB, NetworkPolicy, topology spread, namespace-scoped RBAC mode, optional Rook bootstrap SA, Lease RBAC for scheduler leader election.
- **Persistent audit trail** — SQLite at `ZORVIA_AUDIT_DB` (default alongside auth.db) survives restarts.
- **Scheduler leader election** — Kubernetes Lease (`ZORVIA_LEADER_ELECTION=1`) so only one API replica runs backup/power/alert/warm-pool loops.

### Added (earlier)

- **Cilium-style platform status** — `zorvia status` with no VM name prints a colorful interlocking logo plus KubeVirt / CDI / Zorvia API / Snapshots / Rook Storage (`✅ OK` / `ℹ️ disabled` / `❌ errors` / `⚠️ warnings`), then Deployments/DaemonSets, containers, Cluster VMs, image versions, and an ✨ Features block (Backup, HA, migration, Kryton, …). Flags: `-o summary|json`, `--wait`, `--wait-duration`, `--interactive`. `zorvia status <vm>` remains for per-VM detail (now colorized). New module: `src/platform_status/`. `make status` and `make deploy-remote H=<host> U=sus` wrap the same commands. `make help` lists every target.

### Fixed

- **CI Clippy** — `handle_status` exceeded Clippy's argument limit after platform-status flags were added; platform status now dispatches from `lib.rs`, and the disabled-state unit test initializes `ErrorCount` in one expression so `-D warnings` stays green.

### Changed

- **Broader dependency refresh** — Rust mid-risk bumps (dialoguer 0.12, indicatif 0.18, ratatui 0.30, rustyline 18, dirs 6, bcrypt 0.17, rusqlite 0.37, tokio-tungstenite 0.26) with WS/TUI adapters; web npm (vitest 5.0.1, eslint 10.11, lucide-react 1.47, react-router 8.4); website lockfile refresh. Deferred: kube/k8s-openapi, axum 0.8, secrecy 0.10, schemars/toml 1.x, TS 7.

### Changed (follow-up)

- **Full remaining Dependabot stack** — kube 2.0 + k8s-openapi 0.26 + schemars 1 + toml 1 + secrecy 0.10 + thiserror 2 + tokio-tungstenite 0.30; website TypeScript 7; deploy `ubuntu:26.04` + `alpine/openssl:3.5.8`; MSRV **1.85**.

- **kube 4.x + axum 0.8** — kube **4.2** / k8s-openapi **0.28** (v1_32, jiff timestamps), axum **0.8** / axum-server **0.8** (route `{param}` syntax, WS Utf8Bytes); MSRV **1.89**.

- **Beta→GA / Phase 5 deepen / lab E2E** — audit JSONL export (`GET /api/audit/export`, `ZORVIA_AUDIT_JSONL`); Helm production hardening; OIDC lab bake-off doc; golden-pipeline `/run` applies CDI; `scripts/lab-smoke.sh` + Playwright live suite.

## [0.3.3] - 2026-09-22

### Security

- **Server-side RBAC** — JWT roles (`admin` / `user` / `viewer`) map to coarse permissions (`vm.read`, `vm.power`, `vm.create`, `vm.delete`, `storage.admin`, `cluster.admin`, `users.admin`) enforced in `auth_middleware`. Viewer accounts can no longer call mutating APIs.
- **OIDC disabled** — the unsafe callback that minted a local JWT without token exchange is removed. `ZORVIA_OIDC_*` is ignored; OIDC routes return 404 until a secure implementation lands.
- **Lab credential guards** — known defaults (`Admin@321`, `zorvia-lab-jwt-change-me-30152`) refuse startup unless `ZORVIA_LAB_MODE=1`. Auth Secrets are no longer committed; use `./scripts/create-auth-secret.sh`.
- **Scoped API tokens** — `POST/GET/DELETE /api/v1/api-tokens` stores SHA-256 hashes with role, scopes, and optional expiry. Shared `ZORVIA_API_KEY` is ignored outside lab mode.
- **JWT revocation** — `token_version` on users; access TTL defaults to 60 minutes (`ZORVIA_JWT_TTL_MINUTES`). Disable/delete/role/password/TOTP-disable bumps the version so outstanding JWTs fail validation.
- **TOTP disable step-up** — requires password + current TOTP code and revokes sessions.
- **Rook privilege split** — core ClusterRole no longer creates CRDs/ClusterRoles/workloads; optional `deploy/rook-bootstrap-rbac.yaml` for bootstrap only.
- **Webhook SSRF** — DNS resolution, private-IP rejection, connect pinning, redirect revalidation, optional `ZORVIA_WEBHOOK_ALLOWLIST`.

### Added

- Regression suite `tests/security_p0.rs` and Cursor rule `.cursor/rules/zorvia-pr-security.mdc`.

## [0.3.2] - 2026-09-14

### Fixed

- **Resource Optimizer no-op recommendation** — a VM already at the 1-core/1GB right-sizing floor with low usage got a `RightSize` recommendation reading "reduce from 1C/1GB to 1C/1GB" at `High` priority despite `0` potential savings. `analyze_right_sizing` now skips the recommendation once the floor leaves nothing to actually reduce (`src/cost/optimization.rs`).
- **Migration Readiness false "shared storage" pass** — the storage pre-check tested "every volume is `emptyDisk` or `containerDisk`" to decide a VM was local-storage-only; a `containerDisk` VM with a cloud-init volume (present on virtually every cloud-init VM) failed that `all()`, so it fell through to reporting "uses shared storage (PVC/DataVolume)" despite having zero PVC/DataVolume volumes. The check now tests for the actual presence of a PVC/DataVolume instead (`src/migration/assistant.rs`).
- **Silent no-op backups/snapshots** — a VM with no PVC/DataVolume-backed disks still gets a KubeVirt `VirtualMachineSnapshot` reporting `Succeeded`/`readyToUse: true`, because "succeeded" there just means the VM's spec was captured, not that any disk data was. Backups and Snapshots showed this as a plain "Completed" backup with no indication every volume was excluded. Both the Backups and Snapshots APIs now track `snapshotVolumes.excludedVolumes` from the real CRD status and return a `warning` field when nothing was actually captured; both web pages surface it as a hover-tooltipped warning icon on the affected row (`src/snapshots/`, `src/api/http_server/web/backup_handlers.rs`, `src/api/http_server.rs`, `web/src/pages/Backups.tsx`, `web/src/pages/Snapshots.tsx`). See the new caveat in [docs/SNAPSHOTS.md](docs/SNAPSHOTS.md).

- **CI unblocked** — `main` had been red for several commits across every job:
  - `cargo fmt --check` had accumulated formatting drift across 19 files; `cargo fmt --all` clears it.
  - Clippy failed on a real `unnecessary_lazy_evaluations` lint in `src/kube/mod.rs` (`get_or_insert_with(|| ...)` → `get_or_insert(...)`).
  - `npm ci` failed outright — `typescript@^7.0.2` has no supporting `@typescript-eslint` release yet (checked latest and alpha/canary; all cap at `<6.1.0`). Downgraded to `typescript@^5.9.3`. That unmasked a second problem `npm ci`'s failure had been hiding: `eslint-plugin-react-hooks`'s `recommended` preset had silently become its newer React Compiler ruleset (mostly hard errors) that this codebase's `useEffect` data-fetching patterns were never written against — `eslint.config.js` now declares the two classic hook-safety rules explicitly instead of spreading an unstable preset name, plus one genuine `no-control-regex` false positive fixed in `ansi.ts`.
  - `vitest`/`@vitest/coverage-v8` bumped 4 → 5 while in there (only other outdated deps), full suite re-verified.
  - `Dockerfile`'s builder image was pinned to `rust:1.76-slim-bookworm`, but `Cargo.lock` has been lockfile format v4 since 0.3.0 — Cargo below 1.78 can't even parse it. Every Docker build off this Dockerfile has been failing since that bump; the `release.yml` `docker` job would have failed the same way on the next tag push. Bumped to `rust:1.98-slim-bookworm` and corrected `rust-version` in `Cargo.toml` (and the README) from 1.76 to 1.78, the real minimum. Also installed `build-essential`/`pkg-config`/`libssl-dev` in the builder stage — the slim image had none of them, which `openssl-sys` and rusqlite's bundled-SQLite build both need.

### Changed

- **Inline-panel redesign for 7 "create action" dialogs** — Start Migration, Clone VM, Manage Tags, Resize Disk, Create Snapshot, Create Golden Image, and Download an OS Image each hand-rolled the same `fixed inset-0` popup-modal recipe independently. All seven now use the same bordered inline-expanding-panel pattern already shipped on Quotas/Network Policies/Alerts/Schedules — no backdrop, no overlay, mounted directly in the page's own layout. `ConfirmDialog`, the command palette, and read-only help panels are unchanged; those are a different UX category (destructive confirmations, search, reference).

## [0.3.1] - 2026-09-11

### Fixed

- **Stale-chunk error after redeploy** — a tab left open across a deploy still held the old `index.html`, whose content-hashed chunk filenames no longer exist once the new build lands; navigating to any not-yet-loaded route threw `Failed to fetch dynamically imported module` and landed on the "Section error" fallback until the user manually reloaded. `ErrorBoundary` now recognizes this error shape and reloads once per tab session (`web/src/utils/chunkReload.ts`), and `main.tsx` adds Vite's `vite:preloadError` listener for the same failure outside a render boundary.

### Changed

- README rewritten with a logo header, a table of contents, real product screenshots from a live deploy, and a new "Platform surface" section documenting the security, cost/FinOps, multi-tenancy, backup/DR, HA, automation, and observability command categories.

## [0.3.0] - 2026-09-11

### Added

- **User & role management** — `admin`/`user`/`viewer` accounts backed by a real backend: `GET/POST /api/v1/users`, `DELETE /api/v1/users/:id`, `PUT /api/v1/users/:id/role`, `PUT /api/v1/users/:id/enabled`, all admin-only via a dedicated `route_layer` middleware (`require_admin_middleware` in `src/api/http_server.rs`) rather than per-handler checks. Guards against dropping the last enabled admin (409 on delete/demote/disable). Disabled accounts are rejected at login (403). New `/app/access-control` page, admin-gated in both the nav (hidden for non-admins) and the route itself (`AdminRoute` in `web/src/App.tsx`). Replaces a previous Access Control page that called `/api/users` endpoints that never existed on the server.
- **Multi-disk / multi-NIC Create VM wizard** — the wizard previously created VMs with exactly one disk and one NIC even though the backend (`POST /api/vms`'s `disks`/`interfaces` arrays) already accepted more; the wizard now has collapsible "Additional disks" and "Additional NICs" sections to add more of either at create time.
- **RDP `.rdp` connect launcher** — VM Details and the Kryton Windows page offer a one-click download of a ready-to-open `.rdp` file (host, port, and username for Kryton machines) instead of requiring the user to copy connection details into their own RDP client by hand.
- **VM hotplug** — CPU (`POST /api/vms/:name/hotplug/cpu`), memory (`…/hotplug/memory`), disk attach/detach (`…/hotplug/disk[/:id]`), NIC attach/detach (`…/hotplug/nic[/:id]`); web console Hotplug tab. Fabric `POST /api/vms` now sets `cpu.maxSockets`/`memory.maxGuest` headroom by default (4x sockets / 2x memory) so VMs created through the wizard are hotplug-capable without extra steps.
- **Disk resize** — `POST /api/vms/:name/disks/:disk_name/resize` grows a PVC-backed disk in place; `GET /api/vms/:name/disks` lists disks with bus/source/resizable
- **Live migration, for real** — `POST /api/vms/:name/migrate` creates a `VirtualMachineInstanceMigration`; `GET /api/vms/:name/migrations`, `GET/POST /api/migrations/:id[/cancel]`; `/app/migrations` rewritten around KubeVirt's actual migration phases (Pending → Scheduling → PreparingTarget → TargetReady → Running → Succeeded/Failed) — previously real at the kube-client layer but CLI-only, with a UI mockup that never routed
- **VM creation feature parity** — `POST /api/vms` accepts the full `VMConfig` surface: CPU model, dedicated placement, isolate-emulator-thread, memory hugepages, firmware (BIOS/UEFI/secure boot), machine type, TPM/RNG, HyperV/ACPI/APIC features, multiple disks and NICs. Create VM wizard gained a collapsible Advanced Options step
- **Rook-Ceph storage** — `src/rook`: typed CephCluster/CephBlockPool/CephFilesystem/CephObjectStore client, pinned-manifest operator bootstrap, StorageClass + VolumeSnapshotClass provisioning; `/api/storage/rook/*`; `/app/storage` page
- **Kryton in the main wizard** — Create VM's Windows path now renders the live Kryton golden-image catalog and creates through `POST /api/v1/kryton/machines`, instead of requiring a separate flow; see [docs/KRYTON_INTEGRATION.md](docs/KRYTON_INTEGRATION.md)
- **Live metrics graph** — metrics API returns a 30-point `history` ring; `ZORVIA_PROM_SAMPLES` overlays Prometheus text; console shows source
- **Terraform module** — `terraform/modules/zorvia_vm` create/destroy via the Fabric API
- **Guest ready wait** — create+start waits for Ready+IP; `zorvia wait-ready`; `POST /api/vms/:name/wait-ready`
- **Prometheus** — `/api/metrics` exposition, virt-launcher text parser, `deploy/servicemonitor.yaml`; readiness uses `/api/readyz` (kube reachable)
- **Guest-agent metrics** — `GET /api/vms/:name/metrics` reads `guestosinfo` + `filesystemlist`; `GET /api/vms/:name/guest-insight`
- **CDI wait** — clone waits for DataVolume Succeeded before start; `zorvia wait-image`; `POST /api/datavolumes/:name/wait`
- **Terraform provider schema** — scaffold writes `schema.json` (`zorvia_vm`, snapshots, downloads)
- **In-browser SSH** — `/ws/ssh/:vm?user=` proxies `ssh` or `virtctl ssh` into an xterm tab
- **CDI clone** — `POST /api/vms/:name/clone` with `clone_mode=cdi` creates a DataVolume from the source PVC
- **Cloud download jobs** — `POST /api/images/cloud/download` + `GET /api/images/downloads` (SPA-compatible)
- **Terraform scaffold** — `zorvia terraform-scaffold` writes example TF that drives the Fabric API
- **Pause / resume** — CLI (`zorvia pause|resume`), Fabric `POST /api/vms/:name/pause|resume`, and console buttons call KubeVirt VMI `pause` / `unpause` instead of returning 501
- **Template-backed cloud catalog** — `GET /api/images/cloud` lists unique containerdisks from the OS template library
- **Linux expose_vnc** — create-time VNC NodePort is no longer Windows-only
- **PVC-aware clone** — clone allocates empty same-size PVCs for PVC-backed source disks
- **Live-ish metrics/logs** — metrics include phase/paused/node; logs read virt-launcher pods
- **Web console VM ops** — Create VM (Linux cloud-init / Windows), serial console + VNC WebSocket proxies to KubeVirt, NodePort expose (SSH/VNC/RDP), clone, snapshot create/delete/revert; SPA routes under `/app/create` and `/app/vms/:name/console`
- **Fabric-compatible HTTP** — `POST /api/vms`, `/api/images`, port-forwards, cloud-init annotate, clone, snapshots; metrics/logs from KubeVirt; pause/resume via VMI subresources
- **Kube expose helpers** — managed NodePort Services labeled `zorvia.io/vm`; `ZORVIA_EXPOSE_HOST` for UI connection hints
- **Docs** — [docs/WEB_CONSOLE.md](docs/WEB_CONSOLE.md) for UI/API/WebSocket/RBAC
- **Drift Guard** — semantic desired-vs-live VM drift detection with Kubernetes-noise normalization, named-list canonicalization, operational risk scoring, JSON-pointer ignores, CI severity gates, and table/JSON/YAML output
- **Change Planner** — `zorvia plan` turns Drift Guard findings into conservative online/restart/recreate/manual-review execution plans with downtime gates
- **Guest Insight** — `zorvia guest-insight` summarizes QEMU Guest Agent state, guest OS/kernel, interfaces, and readiness score
- **CDI Golden Images** — `zorvia image-bundle` generates versioned DataVolumes plus stable DataSource aliases

### Changed

- **Console top nav** — dropped the "zyvor" wordmark next to the Zorvia logo mark; only the product name shows there now.
- **Kubernetes HTTPS (Veyron-style)** — in-pod rustls TLS via openssl init container; Service NodePort **30152** (`https://HOST:30152`). Host systemd `zorvia-web` is no longer the lab front door.
- **SPA Core nav** — Dashboard, VMs, Create VM, Favorites, Snapshots; product branding **Zorvia**
- **Renamed project to Zorvia** — crate, binary, config paths, deploy manifests, and docs now use `zorvia` / `Zorvia` (repository: [zyvorai/zorvia](https://github.com/zyvorai/zorvia))
- **Apache License 2.0 only** — removed the MIT dual-license; `LICENSE` is Apache-2.0 exclusively

### Removed

- **~37,000 lines of dead code** — an entire backend handler tree (`src/api/handlers/`, 44 files) that was never mounted on the live router (merged into an `all_routes()` function nothing called), and ~125 orphaned frontend pages/sub-components/API clients in `web/src/` that only that dead backend tree (or each other) referenced, and were unreachable from any real route or nav item. `src/api/routes.rs` — a different, live module backing the `zorvia api-routes` CLI command — was explicitly kept.

### Security

- **Path traversal prevention** - Profile and blueprint storage now sanitize names to block directory traversal attacks
- **CORS restricted by default** - API server CORS defaults to disabled instead of wildcard `*` origins
- **RDP cert validation enforced** - `ignore_cert` field is now ignored; TLS certificate validation is always enforced
- **Error message sanitization** - HTTP API responses no longer leak internal Kubernetes error details to clients
- **Request ID uniqueness** - API request IDs now include random suffix to prevent collisions under concurrency
- **PAM username length** - Username validation tightened from 256 to 32 characters (PAM LOGIN_NAME_MAX)
- **Console WS auth** — in-cluster proxy uses SA `token_file` + cluster CA when dialing KubeVirt subresources

### Fixed

- **`expose_rdp` did nothing for Linux VMs** — the "Expose RDP" checkbox in the Create VM wizard was gated on `guestOs === 'windows'` and the Linux submit path hardcoded `expose_rdp: false`, so choosing Linux silently dropped the option no matter what the user picked. Checkbox now gates on Linux (RDP is a Linux/xrdp scenario in this wizard; Windows exposure goes through Kryton) and the value is actually sent.
- **In-browser SSH couldn't authenticate with a password** — the SSH tab spawned `ssh -tt user@host` with plain `Stdio::piped()` stdin/stdout/stderr, i.e. no controlling terminal. OpenSSH's password prompt reads from `/dev/tty`, not stdin; with no tty available, that open fails and `ssh` silently submits 3 empty passwords and gives up — instantly, with no chance for the user to type anything, regardless of whether the password was correct. `proxy_ssh` (`src/api/http_server/web/ws_proxy_handlers.rs`) now allocates a real pty via `pty-process` for the spawned process, which also merges stdout+stderr into one stream like an actual terminal (the separate stderr pipe/reader is gone). Also fixes a prerequisite found while diagnosing this: the deployed container image had no `ssh` client binary at all (`deploy/Dockerfile.local` now installs `openssh-client`).
- **User database didn't survive a restart** — `deploy/k8s.yaml`'s `auth-data` volume was an `emptyDir`; every pod restart or redeploy silently reset all users back to just the bootstrap admin. Now backed by a `PersistentVolumeClaim` (`zorvia-auth-data`, `storageClassName` intentionally left unset so it binds to whatever the cluster's default class is, rather than hardcoding one that might not exist on another host).
- **Deploy manifest hardcoded a stale host's IP** — `ZORVIA_EXPOSE_HOST`/`HOST` in `deploy/k8s.yaml` had a literal IP address left over from an earlier deploy target, silently carried into every later deploy to a different host and producing wrong NodePort connection hints (e.g. in RDP `.rdp` files). `remote-deploy.sh` now substitutes the real target host into a `__ZORVIA_EXPOSE_HOST__` placeholder at apply time.

#### Error Messages Hidden Behind Generic 500s
Found while browser-testing VM creation and day-2 ops end-to-end against a real cluster: several handlers ran the generic `sanitize_error()` *before* their own classification logic, which collapsed Zorvia's own safe, structured error messages (e.g. `ZorviaError::VmExists`, `"VOLUME_NOT_FOUND: …"`, `"SHRINK_NOT_SUPPORTED: …"` — none start with `sanitize_error`'s allowed prefixes) down to a bare "Internal server error" before the classification checks ever saw the real text — so the classification always fell through to a generic 500.
- **VM create name conflicts** — `POST /api/vms` now reports `409` with the real "VM 'x' already exists" message instead of a generic 500
- **Disk resize failures** — `POST /api/vms/:name/disks/:name/resize` now reports `404`/`501`/`409` with the real reason instead of a generic 500
- **`sanitize_error()` itself** — cut the "keep the first sentence" boundary at the first `": "`, which for kube-rs's `"ApiError: <reason>"` format meant *any* passthrough error was truncated to the literal word `"ApiError"` with zero detail; now cuts at sentence-end (`". "`), bounded to 500 chars
- **NIC hotplug 404s** — `addinterface`/`removeinterface` unconditionally turned any 404 into "VM not found", including the case where the subresource route itself isn't registered on the cluster's KubeVirt version — now reports `501 UNSUPPORTED` for that case instead of falsely claiming a running VM doesn't exist
- **vCPU count after hotplug** — every VM API response (list/get/hotplug) computed vCPU count from `domain.cpu.cores` alone; CPU hotplug raises `sockets`, not `cores`, so the reported count silently reverted to the pre-hotplug value forever after a successful hotplug. Now `cores * sockets * threads`

#### Golden Image Downloads Were a No-Op
`DownloadRegistry::start()` built the CDI DataVolume/DataSource manifests and reported "Completed" without ever calling the Kubernetes API — a VM "created" from a downloaded image would fail since nothing was ever imported. Now actually applies both objects; the `dv:`-prefixed image reference it previously returned (which nothing recognized) is now `datavolume:<name>`, handled by the Create VM disk-image parser. Also added an explicit `accessModes: [ReadWriteOnce]` to the DataVolume spec — CDI rejects the import with `ErrClaimNotValid` on any StorageClass without a StorageProfile access mode (e.g. k3s's built-in `local-path`).

#### Crash Prevention
- **Terminal cleanup on panic** - TUI now restores terminal state even if `app.run()` panics or errors
- **Remove server panics** - Replaced `.unwrap()` with safe fallbacks in HTTP server JSON serialization and K8s client initialization
- **Lock poisoning recovery** - TUI blueprint/profile views use `unwrap_or_else` instead of `.expect()` on RwLock
- **Storage init fallback** - Profile/blueprint storage falls back to read-only mode instead of panicking on init failure
- **Rollback lifetime safety** - `execute_rollback()` returns owned `RollbackExecution` instead of borrowed reference

#### Error Handling
- **K8s connection failures surfaced** - Replaced `.unwrap_or_default()` with proper `?` error propagation on `list_vms()` calls in handlers and HTTP server
- **Evacuation error reporting** - `list_all_vms()` in backup handler now logs warnings on failure instead of silently returning empty
- **Audit log overflow warning** - Audit log now emits `log::warn!` when dropping oldest events at capacity
- **Buffer trim logging** - Anomaly detector, autoscaler, leak detector, and log aggregator now log when trimming history buffers

#### Arithmetic Safety
- **Integer overflow prevention** - Cost handler casts use `(val as u64).min(u32::MAX as u64) as u32` for memory/storage values
- **Pagination precision** - Page count calculation uses `u64` arithmetic before clamping to `u32` to avoid truncation
- **Year overflow** - Cost report `monthly_report()` uses `year.saturating_add(1)` instead of `year + 1`
- **Division by zero** - Cost forecast `project_weighted()` now guards `recent_days > 0.0` before dividing

#### Drain Panic Prevention
- Fixed 10 `Vec::drain()` operations across `audit_trail`, `search_history`, `tui/state`, `autoscaler`, `anomaly`, `log_aggregation`, `custom_metrics`, `leak_detector`, and `notifications` that could panic on boundary conditions

#### Logic Bugs
- **Anti-affinity rule fix** - Empty `vm_selector` now correctly means "no match" instead of unconditionally matching all nodes with VMs
- **Cron range validation** - Invalid ranges like `"5-1"` now return `false` instead of silently misbehaving
- **String slice bounds check** - Log pattern extraction guards against out-of-bounds string slicing on trailing quote characters

#### TUI Fixes
- **Tab state preserved** - VM details view retains selected tab when switching views (was always reset to 0)
- **Widget rendering bounds** - Input widget help text uses `saturating_add/sub` to prevent rendering outside allocated area
- **Placement bounds check** - Placement engine uses `.get(i)` instead of direct `[i]` indexing for node alternatives
- **Filter index validation** - `cycle_status_filter()` resets selection index safely against filtered list bounds
- **IP lookup error logging** - TUI state refresh logs debug message on `get_vm_ip()` failure instead of silently dropping
- **Unused import removed** - Removed unused `Span` import from bar chart widget (eliminated compiler warning)

#### Connection Pooling
- **HTTP server client reuse** - All 8 API handlers refactored to use shared `WebState.get_client()` instead of creating new `KubeClient::new()` per request

#### RDP Session
- **Serialization error handling** - RDP session creation logs error and returns error JSON instead of silently returning empty object

## [0.2.0] - 2026-02-28

### Added

#### Application Configuration
- Layered config file support: `/etc/zorvia/config.toml` (system) + `~/.config/zorvia/config.toml` (user)
- `config-show` command - display active configuration with source indicators
- `config-init` command - generate default config file
- Configurable: namespace, kubeconfig, API port/host/TLS/auth, logging level, output format, TUI preferences
- CLI args always take priority over config file values

#### Storage Module
- PVC management types: `PvcSpec`, `PvcStatus`, `StorageClassInfo`
- Storage size utilities: `parse_size_to_bytes()`, `format_bytes()` for K8s size strings (Ki/Mi/Gi/Ti)
- Builder pattern for PVC specs with namespace, storage class, access modes, volume mode

#### TUI Improvements
- Implemented actual VM creation in interactive mode (was stub)
- Implemented actual snapshot creation in interactive mode (was stub)
- Extract disk info from KubeVirt volumes instead of hardcoded values
- Extract node info from VM status conditions

#### CLI Tests
- 25 new CLI argument parsing tests
- Tests for core commands, resource overrides, flags, error cases

#### Integration Tests
- 15 new integration tests (6 → 21 total)
- All 44 templates validated and converted to KubeVirt
- All profiles and blueprints validated
- Example file parsing tests
- End-to-end workflow tests

### Changed

#### Architecture Refactor
- Extracted all command handlers from `lib.rs` into `src/handlers/` module (11 submodules)
- `lib.rs` reduced from 5,335 to 575 lines (-89%)
- Handler modules: vm, profiles, infra, backup, security, cost, automation, observability, multitenancy, devexp, api

#### Code Quality
- Eliminated all 79 compiler warnings
- Eliminated all 64 clippy warnings
- Replaced ~30 unsafe `.unwrap()` calls with proper error handling
- Fixed RwLock guards held across await points
- Renamed `from_str()` methods to `parse()` to avoid `FromStr` trait confusion
- Applied `cargo fmt` across entire codebase (189 files)

#### Naming Conventions
- Fixed non-camel-case enum variants: `PCI_DSS` → `PciDss`, `AI_ML` → `AiMl`, `AWS_KMS` → `AwsKms`, etc.
- Fixed deprecated `Frame::size()` → `Frame::area()`

#### CI/CD
- Added `RUST_MIN_STACK` to prevent test stack overflow
- Added job dependencies: fmt → clippy → test → build
- Consolidated cache paths

#### Documentation
- Updated `DEVELOPMENT.md` to reflect current state
- Removed 11 stale progress/completion reports
- Moved feature docs into `docs/` directory
- Clean project root: README, DEVELOPMENT, CONTRIBUTING, CHANGELOG, SECURITY, QUICK_REFERENCE

### Fixed
- Fixed 2 failing tests (`test_create_custom` in profiles and blueprints) - stale test data cleanup
- Fixed 5 snapshot test compilation errors (async/await, type mismatches)
- Fixed test imports broken by unused import cleanup
- Fixed 17 unused `mut` warnings in test code

#### Release Build
- Added LTO, single codegen unit, strip symbols to release profile
- Binary size reduced from 17MB to 11MB

### Statistics
- Commands: 147 (145 + config-show + config-init)
- Templates: 44 OS templates
- Resource Profiles: 8 built-in
- Deployment Blueprints: 5 built-in
- Tests: 2,076 (all passing)
- Compiler warnings: 0
- Clippy warnings: 0
- Lines of code: ~76,400

## [0.1.0] - 2024-02-05

### Added

#### Core VM Management
- `create` command - Create VMs from templates or configuration files
- `list` command - List VMs with table, YAML, or JSON output
- `get` command - Get detailed VM information
- `delete` command - Delete VMs with confirmation prompt
- `start`, `stop`, `restart` commands - VM lifecycle management
- `status` command - Detailed VM status with watch mode
- `clone` command - Clone existing VMs
- `resources` command - Cluster-wide resource usage summary
- `export` command - Export VM configurations
- `wizard` command - Interactive VM creation
- `batch` command - Batch VM creation from files

#### Templates & Configuration
- 6 built-in VM templates (Ubuntu, CentOS, Fedora, Debian, RHEL, Windows)
- `generate` command - Generate VM manifests
- `validate` command - Validate configuration files
- Cloud-init support, Builder pattern

#### Kubernetes Integration
- Full KubeVirt VirtualMachine CRD support
- VMConfig to KubeVirt manifest converter
- CRUD operations via Kubernetes API

#### Developer Features
- 31 unit and integration tests
- Library API for programmatic usage
- CI/CD with GitHub Actions

[Unreleased]: https://github.com/zyvorai/zyvor-zorvia/compare/v0.10.0...HEAD
[0.10.0]: https://github.com/zyvorai/zyvor-zorvia/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/zyvorai/zyvor-zorvia/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/zyvorai/zyvor-zorvia/releases/tag/v0.8.0
