#!/usr/bin/env python3
"""Diagnose SET-resolution ambiguity: per (row, used global), how many
stubmap D/T candidates share the base name, and does the row-function
scope preference resolve it? Usage: py diag_ambig.py <calib_dir>"""
import collections
import json
import os
import re
import sys

CALIB = sys.argv[1]
meta = json.load(open(os.path.join(CALIB, "casemeta.json"), encoding="utf-8"))
us = json.load(open(os.path.join(CALIB, "unit_syms.json")))


def base(m):
    s = m.lstrip("?")
    if s.startswith("__imp_"):
        s = s[len("__imp_"):].lstrip("?")
    return s.split("@")[0]


def scope(m):
    p = m.lstrip("?").split("@")
    return p[1] if len(p) > 2 else ""


cnt = collections.Counter()
examples = []
for va, m in meta.items():
    tag = re.sub(r"[^A-Za-z0-9]+", "_", m["unit"]).strip("_")
    ents = {}
    for line in open(os.path.join(CALIB, "stubs", "stubmap_%s.txt" % tag)):
        p = line.split()
        if len(p) >= 3 and p[0] in ("D", "T"):
            ents.setdefault(base(p[2]), []).append(p[2])
    rs = scope(us.get(tag, {}).get(va, ""))
    for g in m["used_globals"]:
        c = ents.get(g["name"], [])
        if not c:
            cnt["none"] += 1
        elif len(c) == 1:
            cnt["unique"] += 1
        elif sum(1 for x in c if scope(x) == rs) == 1:
            cnt["scope-resolved"] += 1
        else:
            cnt["arbitrary"] += 1
            if len(examples) < 10:
                examples.append((va, g["name"], rs, c))
print(dict(cnt))
for va, name, rs, c in examples:
    print("ARB", va, name, "row-scope=", rs)
    for x in c:
        print("    cand:", x)
