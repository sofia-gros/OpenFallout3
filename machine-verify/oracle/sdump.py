#!/usr/bin/env python3
"""Dump the pipeline-parsed layout of a struct name in a unit, as
JSON (decl dict with tuples as lists).  Usage: sdump.py <unit> <name>
Prints the layout JSON, or a short note when absent/unresolved."""
import json
import os
import sys

H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H)
sys.path.insert(0, os.path.join(H, "work"))
os.chdir(os.path.join(H, "work"))
import gen  # noqa: E402


def detuple(x):
    if isinstance(x, tuple):
        return [detuple(i) for i in x]
    if isinstance(x, dict):
        return {k: detuple(v) for k, v in x.items()}
    if isinstance(x, list):
        return [detuple(i) for i in x]
    return x


unit, name = sys.argv[1], sys.argv[2]
info = gen._whole_info(unit)
st = info.structs.get(name)
if st is None:
    print("ABSENT in", unit)
    sys.exit(0)
if st.get("unresolved"):
    print("UNRESOLVED in", unit, "fields:", list(st.get("fields") or {}))
    sys.exit(0)
out = {k: detuple(st.get(k)) for k in
       ("name", "fields", "offsets", "size", "extent", "align",
        "has_bitfield", "has_vtable", "bases", "base_offsets",
        "own_fields")}
out["methods"] = {}
out["ctors"] = []
print(json.dumps(out, ensure_ascii=False))
