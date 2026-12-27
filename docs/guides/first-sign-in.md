---
title: First sign-in
sidebar_position: 2
---

# First sign-in

## The certificate warning

Zorvia generates its own certificate on first start, so the browser shows a full-page warning such as **Your connection is not private** (`ERR_CERT_AUTHORITY_INVALID` in Chrome). This is expected on a fresh install.

1. Choose **Advanced**, then **Proceed to `<address>` (unsafe)**.
2. With the deploy script and the raw manifests, the certificate is kept on the data volume, so the warning does not return after a pod restart while you keep using the same address. **With the Helm chart it is made again at every pod start**, so the warning returns after each restart unless you set `tls.existingSecret`. If you change the address the console is served on, a new certificate is issued and the browser asks again.

To remove the warning permanently, supply your own certificate with the chart value `tls.existingSecret` (see [TLS rotation](../TLS_ROTATION.md)).

## Find the admin password

The username is `admin`. The password lives in the Secret you created:

```bash
kubectl -n zorvia-system get secret zorvia-auth \
  -o jsonpath='{.data.admin-password}' | base64 -d; echo
```

Enter it on the sign-in page. Signing in can take a few seconds on a busy node; wait for the result before retrying.

:::note
**Remember me on this device** stores only the username, not the password.
:::

## If sign-in says "Invalid credentials"

- You re-ran `create-auth-secret.sh`, which generated a new password. Read the Secret again as above.
- Lab mode is off and you typed a well-known password such as `admin`. It is refused on purpose.
- Check the server answers: `curl -sk https://<node-ip>:30152/api/v1/health` should return 200.

## What you should see

An empty fleet: the headline **Your fleet is empty.**, a **Live** badge in the top bar, and a **Get started** panel. Continue with [Create your first VM](create-first-vm.md).

![The Zorvia dashboard on a new install: zero VMs, a Live badge and a Get started panel](../screenshots/guide-dashboard.jpg)

The sun/moon button in the top bar switches between the dark theme shown above and a light theme. The choice is remembered in the browser.

![The same dashboard in the light theme](../screenshots/guide-dashboard-light.jpg)

