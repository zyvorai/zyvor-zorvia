---
title: Troubleshooting
sidebar_position: 4
---

# Troubleshooting

Each entry was met during real install and VM testing.

| Symptom | Cause | Fix |
|---|---|---|
| Browser shows "Your connection is not private" | Self-signed certificate | Proceed once, or install your own certificate. See [First sign-in](first-sign-in.md). |
| Pod `ErrImageNeverPull` | Chart default `pullPolicy: Never` with an image that is not on the node | `--set image.repository=ghcr.io/zyvorai/zorvia --set image.tag=<version> --set image.pullPolicy=IfNotPresent` |
| Startup log says known default passwords are refused | `labMode=false` with a default password | Create the Secret with `scripts/create-auth-secret.sh` and use `auth.existingSecret`. |
| "Invalid credentials" | Secret was regenerated, or a default password was used | Read the current password from the Secret. |
| Signed out after every restart (older manifests) | Data directory was an `emptyDir` | Use the current manifests or chart: `/data` is a persistent volume. |
| Log lines with `leases ... forbidden` | Older RBAC without `leases` | Re-apply the current manifest or `helm upgrade`. |
| Expose SSH/VNC does nothing | RBAC missing `services` permission | Same fix; current versions also tell you which expose failed. |
| `helm uninstall` leaves a volume and Secret | By design | `kubectl delete namespace <ns>` to remove them. |
| Second install fails or interferes with the first | ClusterRole names and NodePort collide | Use a different release name, namespace and NodePort. |
| VM stays `Failed`/`Scheduling` on an AppArmor host | Compute container blocked | Add `container.apparmor.security.beta.kubernetes.io/compute: unconfined` to the VM template annotations, then recreate the VM instance. Only do this on hosts where you accept the trade-off. |
| A Fleet or enterprise plan page or API says "Enterprise feature disabled" | Feature flag off | Informational; see [Feature maturity](../FEATURE_MATURITY.md). |
| Health returns 200 but sign-in is slow | Password hashing on a loaded node | Wait 5 to 20 seconds; do not click repeatedly. |
