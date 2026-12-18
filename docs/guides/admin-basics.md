---
title: Administrator basics
sidebar_position: 5
---

# Administrator basics

## Production checklist

- `labMode=false` (the chart default is `true`).
- Credentials come from `auth.existingSecret`; never from chart values.
- Persistent data volume enabled (it is by default); back it up. See [Upgrade](../UPGRADE.md) for what to back up.
- Your own TLS certificate via `tls.existingSecret`, or fronted by Ingress/Route. See [TLS rotation](../TLS_ROTATION.md).
- Identity: [OIDC](../OIDC.md) or [SAML](../SAML.md). Roles and tenancy: [Tenancy](../TENANCY.md).
- High availability and PostgreSQL: [HA](../HA.md), [PostgreSQL](../POSTGRES.md).

## What the chart creates

A Deployment, a Service, a ServiceAccount, a ClusterRole and ClusterRoleBinding (named `<release>-zorvia`), a 1 Gi data volume and (with Secret you supply) the credentials. In testing the installed ClusterRole granted all 34 permissions the server requires; the repository checks this in CI (`tests/rbac_manifest_parity.rs`).

## Upgrade

```bash
helm upgrade <release> charts/zorvia -n <ns> --reuse-values --set image.tag=<new>
```

Changing a value such as `labMode` rolls the pod in about a minute. Read the release section of [Upgrade](../UPGRADE.md) first for RBAC changes.

## Several installs in one cluster

Possible, with a different release name, namespace and NodePort for each. Cluster-scoped RBAC is named after the release.
