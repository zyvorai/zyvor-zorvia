#!/usr/bin/env python3
"""Regenerate (or verify) the generated reference pages.

  scripts/gen-reference-docs.py rest            write docs/reference/rest-api.md from build_router
  scripts/gen-reference-docs.py rest --check    exit 1 if the committed page differs (CI)
  scripts/gen-reference-docs.py cli --bin target/release/zorvia [--check]
                                                 same for docs/reference/cli/*.md from `--help`
"""
import argparse, collections, os, re, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def gen_rest():

    root=ROOT
    src=open(root+"/src/api/http_server.rs").read()
    a=src.index("pub fn build_router"); b=src.index("pub async fn start_server")
    body=src[a:b]
    # admin-only block
    ai=body.index("let admin_only = Router::new()"); ae=body.index("let api_core")
    def routes(text,base=0):
        out=[];i=0
        while True:
            i=text.find(".route(",i)
            if i<0: break
            j=i+len(".route(");d=1;k=j
            while d:
                c=text[k]
                if c=="(":d+=1
                elif c==")":d-=1
                k+=1
            inner=text[j:k-1]
            m=re.match(r'\s*"([^"]+)"\s*,(.*)$',inner,re.S)
            if m:
                path,rest=m.group(1),m.group(2)
                # strip nested parens content to find top-level method calls
                depth=0;top=[];buf=""
                for c in rest:
                    if c=="(":
                        if depth==0: top.append(buf)
                        depth+=1
                    elif c==")": depth-=1;
                    if depth==0 and c not in "()": buf+=c
                    if depth==0 and c==")": buf=""
                meths=sorted(set(re.findall(r'\b(get|post|put|delete|patch)\s*$',t)[-1] for t in top if re.search(r'\b(get|post|put|delete|patch)\s*$',t)))
                out.append((path,meths,base+i))
            i=k
        return out
    admin=[(p,m) for p,m,_ in routes(body[ai:ae])]
    allr=routes(body)
    adminset={(p,tuple(m)) for p,m in admin}
    PUBLIC={"/v1/health","/health","/readyz","/metrics","/v1/auth/login","/v1/auth/providers","/v1/features","/v1/commercial/catalog","/v1/instance","/instance"}
    rows=collections.OrderedDict();seen=set()
    for p,m,_ in allr:
        if not p.startswith("/") or p.startswith("/dashboard") : continue
        key=(p,tuple(m))
        if key in seen: continue
        seen.add(key)
        seg=[s for s in p.split("/") if s]
        g=seg[1] if seg and seg[0]=="v1" and len(seg)>1 else (seg[0] if seg else "root")
        flag="public" if (p in PUBLIC or p.startswith("/v1/auth/oidc/") or p.startswith("/v1/auth/saml/") or p.startswith("/volume-encryption/guest-luks/redeem/")) else ("admin" if key in adminset else "")
        rows.setdefault(g,[]).append((p,m,flag))
    n=sum(len(v) for v in rows.values())
    o=[]
    o.append("""---
title: REST API reference
sidebar_position: 2
---

# REST API reference

All routes are served under `/api` on the same address as the console. This table is generated from the server's router (`build_router` in `src/api/http_server.rs`) for **%d route registrations** in %d groups, so it lists what exists; it does not describe request or response bodies. Regenerate it with `scripts/gen-reference-docs.py rest`; CI fails when it is stale. Bodies are JSON. `GET /api/openapi.json` serves an OpenAPI document built by `src/api/openapi.rs`; it describes VMs, templates, profiles, blueprints, snapshots, events, health and RDP, not every route in the table below.

## Authentication

Send one credential on every request except the public routes:

```bash
# sign in, then use the token
TOKEN=$(curl -sk -X POST https://<host>:<port>/api/v1/auth/login \\
  -H 'content-type: application/json' \\
  -d '{"username":"admin","password":"<password>"}' | jq -r .token)
curl -sk https://<host>:<port>/api/vms -H "Authorization: Bearer $TOKEN"
```

- `Authorization: Bearer <token>` (a session token from login or an API token), or the header `X-API-Key: <token>`.
- **API tokens** are created by an admin with `POST /api/v1/api-tokens`.
- `-k` is only needed while the server uses its self-signed certificate.

| Status | Meaning |
|---|---|
| 401 `UNAUTHORIZED` | Missing or invalid credential |
| 403 `FORBIDDEN` | The role lacks the permission; the message names it (`Missing permission: ...`) |
| 403 `PASSWORD_CHANGE_REQUIRED` | A generated bootstrap password must be changed first: `POST /api/v1/auth/password` |
| 503 `AUTH_STORE_UNAVAILABLE` | The user database is unreachable; retry after the `Retry-After` seconds. Do not sign the user out |

Responses are rate limited (default 1200 requests per minute). Request bodies are capped at 10 MiB; image upload has its own streaming route.

**Public routes (no credential):** `/api/v1/health`, `/api/health`, `/api/readyz`, `/api/metrics`, `/api/v1/auth/login`, `/api/v1/auth/providers`, `/api/v1/features`, `/api/v1/commercial/catalog`, `/api/v1/instance`, `/api/instance`, and the OIDC/SAML sign-in paths. Marked *public* below.

Marked *admin* below: restricted to the admin role.

## Permissions

Each request needs a permission, taken from the caller's role (or, for an API token, from its scopes, never more than the role allows):

| Role | Permissions |
|---|---|
| viewer | `vm.read` |
| user | `vm.read`, `vm.power`, `vm.create` |
| admin | all of the above plus `vm.delete`, `storage.admin`, `cluster.admin`, `users.admin` |

The server maps method and path to one permission (`required_permission` in `src/api/auth/permissions.rs`); a missing permission returns 403 `FORBIDDEN` naming it.

| Request | Needs |
|---|---|
| Most `GET` requests | any signed-in role |
| `GET` of the audit log, webhooks, `/operations`, `/vm-imports`, `/certificates`, `/volume-encryption`, off-cluster backups, `/v1/pods`, `/v1/namespaces`, `/v1/apps`, `/v1/devices`, resource pools, the maintenance plan, VM rescue, and the enterprise fleet, DR and autoscaler routes | `cluster.admin` |
| `GET` of a VM's logs, guest-agent data (`/guest/`) and AI diagnosis | `vm.power` |
| `/v1/users`, `/v1/api-tokens` and the `admin` sub-routes of commercial, support, services, managed and billing | `users.admin` |
| Start, stop, restart, pause, resume | `vm.power` |
| Create, update, clone, hotplug, snapshot create or revert, backup create, migrate, images, templates, data volumes | `vm.create` |
| Delete a VM, a snapshot or a backup | `vm.delete` |
| Storage and Atlas routes (`/storage/`, `/v1/atlas/`) | `storage.admin` |
| Webhooks, alerts, schedules, warm pools, network policies, backup policies, quotas, compliance, enterprise routes, and any other write not listed | `cluster.admin` |


WebSocket routes (outside `/api`, same authentication): `/ws/console/{name}`, `/ws/vnc/{name}`, `/ws/ssh/{name}`, `/ws/pods/{ns}/{name}/logs`, `/ws/pods/{ns}/{name}/exec`.

## Routes
""" % (n,len(rows)))
    for g in sorted(rows):
        o.append(f"\n### {g}\n\n| Method | Path | Access |\n|---|---|---|")
        for p,m,f in sorted(rows[g]):
            o.append(f"| {', '.join(x.upper() for x in m) or '?'} | `/api{p}` | {f} |")
    return {"docs/reference/rest-api.md":"\n".join(o)+"\n"}

def gen_cli(BIN):

    root=ROOT
    files={}
    def help_(args):
        r=subprocess.run([BIN]+args+["--help"],capture_output=True,text=True,timeout=30)
        return (r.stdout or r.stderr).rstrip()
    def subs(text):
        m=re.search(r'^Commands:\n((?:  .*\n?)+)',text,re.M)
        if not m: return []
        res=[]
        for l in m.group(1).splitlines():
            mm=re.match(r'^  (\S+)\s*(.*)$',l)
            if mm and mm.group(1)!="help": res.append((mm.group(1),mm.group(2)))
        return res
    top=help_([]); tops=subs(top)
    total=0
    def walk(args,depth,buf):
        nonlocal total
        h=help_(args); total+=1
        buf.append(f"{'#'*min(depth,5)} `zorvia {' '.join(args)}`\n\n```text\n{h}\n```\n")
        for n,_ in subs(h): walk(args+[n],depth+1,buf)
    idx=["---\ntitle: CLI reference\nsidebar_position: 1\n---\n\n# CLI reference\n",
    "These pages are generated from `zorvia --help` of the **v%s** binary, walking every subcommand, so flags and defaults are exactly what the binary reports. Run `zorvia <command> --help` for the same text, and `zorvia commands` for the grouped list.\n" % subprocess.run([BIN,"--version"],capture_output=True,text=True).stdout.split()[-1],
    "## Global options\n\n```text\n"+top.split("Options:")[1].strip("\n")+"\n```\n",
    "Commands marked *via the REST API* call a running Zorvia server (see [REST API reference](../rest-api.md)); the others use your kubeconfig directly.\n",
    "## Commands\n\n| Command | What it does |\n|---|---|"]
    for i,(n,d) in enumerate(tops):
        buf=[f"---\ntitle: zorvia {n}\nsidebar_position: {i+1}\n---\n\n# `zorvia {n}`\n\n{d}\n"]
        walk([n],2,buf)
        files[f"docs/reference/cli/{n}.md"]="\n".join(buf)
        idx.append(f"| [`{n}`]({n}.md) | {d} |")
    files["docs/reference/cli/index.md"]="\n".join(idx)+"\n"
    return files

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["rest", "cli"])
    ap.add_argument("--bin", default=os.path.join(ROOT, "target/release/zorvia"))
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args()
    files = gen_rest() if a.what == "rest" else gen_cli(a.bin)
    stale = []
    for rel, text in files.items():
        p = os.path.join(ROOT, rel)
        if a.check:
            if not os.path.exists(p) or open(p).read() != text:
                stale.append(rel)
        else:
            os.makedirs(os.path.dirname(p), exist_ok=True)
            open(p, "w").write(text)
    if a.check and stale:
        print("generated docs are out of date, run scripts/gen-reference-docs.py %s:" % a.what)
        print("\n".join("  " + s for s in stale))
        return 1
    print("%s: %d file(s) %s" % (a.what, len(files), "up to date" if a.check else "written"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
