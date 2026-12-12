#!/usr/bin/env python3
"""Struct determination evidence: for a type name, list every typedb
identity (layout size/fields, cluster units, confidence) and whether
a given unit falls in its cluster.  Usage: sdet.py <Name> [unit]"""
import json
import os
import sys

H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H)
import typedb_wire as tw

name = sys.argv[1]
unit = sys.argv[2] if len(sys.argv) > 2 else None
rec = tw._name_rec(name)
if rec is None:
    print(name, ": no typedb record")
    sys.exit(0)
print(name, ": identities =", len(rec["identities"]))
for i, ident in enumerate(rec["identities"]):
    lay = ident.get("layout") or {}
    cu = ident.get("cluster_units") or ident.get("units") or []
    print(" [%d] id=%s conf=%s size=%s fields=%d cluster_units=%d in_cluster=%s"
          % (i, ident["id"], ident.get("confidence"), lay.get("size"),
             len(lay.get("fields") or []), len(cu),
             (unit in cu) if unit else None))
    if unit and unit in cu:
        print("     ^ row unit in this cluster")
