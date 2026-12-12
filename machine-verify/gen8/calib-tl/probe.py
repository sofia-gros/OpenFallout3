#!/usr/bin/env python3
"""Probe: regenerate 3 sampled rows with the bundle code (in-process)
and introspect what metadata is available."""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
BUNDLE = os.path.join(HERE, "work", "machine-verify", "gen8")
BROOT = os.path.join(HERE, "work")
sys.path.insert(0, BUNDLE)
sys.path.insert(0, os.path.join(BUNDLE, "work"))
os.environ["GEN2_FORCE_CFG"] = "1"

import extract  # noqa: E402
extract.EXE_PATH = os.path.join(BROOT, "Fallout3.exe")
extract.CANON_ROOT = os.path.join(BROOT, "f3_decomp")
img = extract.Image(os.path.join(BROOT, "Fallout3.exe"))

import defindex  # noqa: E402
defindex.CANON_ROOT = os.path.join(BROOT, "f3_decomp")
defindex.UNITS_JSON = os.path.join(BROOT, "f3_decomp", "build", "units.json")

import gen  # noqa: E402
import adapter  # noqa: E402
adapter.BASE = BROOT
adapter.DECOMP = os.path.join(BROOT, "f3_decomp")
adapter.HEADERS = os.path.join(BUNDLE, "headers")
import xindex  # noqa: E402
xindex.BASE = BROOT
xindex.DECOMP = os.path.join(BROOT, "f3_decomp")
xindex.CACHE = os.path.join(BUNDLE, "out", "xindex.json")
from emit import GenFail  # noqa: E402

e2e = __import__("e2e")
e2e._img = img
e2e.MODE = "cfg"

sample = json.load(open(os.path.join(HERE, "sample.json")))["rows"]
picks = []
for want in ("free", "method", "ctor"):
    for r in sample:
        if r["kind"] == want:
            picks.append(r)
            break

for r in picks:
    res = e2e.attempt({"va": r["va"], "unit": r["unit"]}, keep_module=True)
    print(r["va"], r["kind"], "->", res["stage"], res.get("reason", ""))
    if res["stage"] == "ok":
        pc = open(os.path.join(
            HERE, "pc-full", "modules", r["def_unit"], r["va"] + ".rs"),
            encoding="utf-8").read()
        print("  byte_match:", pc == res["module"],
              "len pc/regen:", len(pc), len(res["module"]))
