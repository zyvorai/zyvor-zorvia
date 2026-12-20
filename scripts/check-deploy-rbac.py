#!/usr/bin/env python3
# Copyright 2026 Zyvor AI Labs · https://zyvor.dev
# SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
"""Fail if the `zorvia` ClusterRole in deploy/k3s-zorvia-web.yaml grants a different set of
permissions than the one in deploy/k8s.yaml.

k3s applies deploy/k3s-zorvia-web.yaml on its own, so a rule that is only in k8s.yaml is silently
missing on those hosts (the Storage page showed "forbidden" for cephclusters that way). Rules are
compared as (apiGroup, resource, verb) triples, so ordering and grouping do not matter.

Usage: scripts/check-deploy-rbac.py            (run from the repository root)
"""
import sys
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent
A, B = ROOT / "deploy/k8s.yaml", ROOT / "deploy/k3s-zorvia-web.yaml"


def grants(path: Path) -> set[tuple[str, str, str]]:
    for doc in yaml.safe_load_all(path.read_text()):
        if doc and doc.get("kind") == "ClusterRole" and doc["metadata"]["name"] == "zorvia":
            return {
                (g, res, verb)
                for rule in doc["rules"]
                for g in rule.get("apiGroups", [""])
                for res in rule.get("resources", [])
                for verb in rule["verbs"]
            }
    sys.exit(f"{path}: no ClusterRole named zorvia")


def main() -> int:
    a, b = grants(A), grants(B)
    ok = True
    for name, missing, other in ((B.name, a - b, A.name), (A.name, b - a, B.name)):
        if missing:
            ok = False
            print(f"{name} lacks {len(missing)} grant(s) that {other} has:")
            for g, res, verb in sorted(missing):
                print(f"  {g or 'core'}/{res}: {verb}")
    if ok:
        print(f"ClusterRole zorvia matches in {A.name} and {B.name} ({len(a)} grants)")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
