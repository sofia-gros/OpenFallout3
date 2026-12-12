#!/usr/bin/env python3
"""Parse ONE specific canon definition of a struct name (the one in
a given unit) with decl.parse_block, seeding dependencies from the
typedb layouts, and print the resulting layout as JSON.

Usage: parse_def.py <name> <unit>
"""
import json
import os
import re
import sys

H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H)
sys.path.insert(0, os.path.join(H, "work"))
os.chdir(os.path.join(H, "work"))
os.environ.setdefault("TYPEDB_WIRE", "1")
import decl  # noqa: E402
import gen  # noqa: E402
import typedb_wire as tw  # noqa: E402


def detuple(x):
    if isinstance(x, tuple):
        return [detuple(i) for i in x]
    if isinstance(x, dict):
        return {k: detuple(v) for k, v in x.items()}
    if isinstance(x, list):
        return [detuple(i) for i in x]
    return x


name, unit = sys.argv[1], sys.argv[2]
cands = gen.struct_index().get(name, {})
text = None
tparams = None
for _h, (u, t, tp) in cands.items():
    if u == unit:
        text, tparams = t, tp
        break
if text is None:
    print("NO DEF TEXT for", name, "in", unit,
          "; units with defs:", sorted({u for u, _, _ in cands.values()}))
    sys.exit(0)
# seed: typedb layouts for every index-known name the text mentions
words = set(re.findall(r"[A-Za-z_]\w*", text))
seed = {}
for w in sorted(words):
    if w == name:
        continue
    st = tw.layout_struct(w)
    if st is not None:
        seed[w] = st
prefix = ""
if tparams is not None:
    parts = [p.strip() for p in tparams.split(",")]
    pnames = []
    ok = True
    for p in parts:
        mm = re.match(r"(?:class|typename)\s+([A-Za-z_]\w*)$", p)
        if not mm:
            ok = False
            break
        pnames.append(mm.group(1))
    if ok:
        for pn in pnames:
            prefix += "struct %s { void* _dummy; };\n" % pn
            seed[pn] = {"name": pn, "fields": {"_dummy": ("ptr", ("void",))},
                        "offsets": {"_dummy": 0}, "size": 8, "extent": 8,
                        "align": 8, "methods": {}, "ctors": [],
                        "has_bitfield": False, "has_vtable": False,
                        "bases": [], "base_offsets": {},
                        "own_fields": ["_dummy"]}
try:
    sub = decl.parse_block(prefix + text, seed_structs=seed)
except Exception as e:  # noqa: BLE001
    print("PARSE FAIL", type(e).__name__, str(e)[:200])
    sys.exit(0)
st = sub.structs.get(name)
if st is None:
    print("NOT IN PARSE RESULT; structs:", sorted(sub.structs)[:20])
    sys.exit(0)
if st.get("unresolved"):
    print("UNRESOLVED after seeded parse; fields:",
          list(st.get("fields") or {}))
    sys.exit(0)
out = {k: detuple(st.get(k)) for k in
       ("name", "fields", "offsets", "size", "extent", "align",
        "has_bitfield", "has_vtable", "bases", "base_offsets",
        "own_fields")}
out["methods"] = {}
out["ctors"] = []
print(json.dumps(out, ensure_ascii=False))
