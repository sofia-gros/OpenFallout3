#!/usr/bin/env python3
"""Parse a struct's own definition text out of a canon unit, seeded
with that unit's resolved layouts (the parse_target2b technique),
and print the layout JSON.  Usage: parse_def2.py <unit> <name>"""
import json
import os
import re
import sys

H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H)
sys.path.insert(0, os.path.join(H, "work"))
os.chdir(os.path.join(H, "work"))
import decl  # noqa: E402
import defindex  # noqa: E402
import gen  # noqa: E402

CANON = "/home/hatch/workspace/openfallout3/f3_decomp"
unit, name = sys.argv[1], sys.argv[2]
src = open(os.path.join(CANON, unit), encoding="utf-8",
           errors="replace").read()
m = re.search(r"(?:struct|class)\s+%s\b[^{;]*\{" % re.escape(name), src)
if not m:
    print("NO DEF TEXT in", unit)
    sys.exit(0)
b, e = defindex._brace_span(src, m.end() - 1)
text = src[m.start():e]
# an immediately preceding template prefix belongs to the definition
pre = src[max(0, m.start() - 200):m.start()]
tm = re.search(r"template\s*<[^>]*>\s*$", pre)
prefix = ""
if tm:
    prefix = tm.group(0) + "\n"
    for pn in re.findall(r"(?:class|typename)\s+([A-Za-z_]\w*)",
                         tm.group(0)):
        prefix += "struct %s { void* _dummy; };\n" % pn
info = gen._whole_info(unit)
seed = {nm: st for nm, st in info.structs.items()
        if not st.get("unresolved")}
sub = decl.parse_block(prefix + text, seed_structs=seed)
st = sub.structs.get(name)
if st is None:
    print("NOT IN PARSE RESULT")
    sys.exit(0)
if st.get("unresolved"):
    print("UNRESOLVED; fields:", list(st.get("fields") or {}))
    sys.exit(0)


def detuple(x):
    if isinstance(x, tuple):
        return [detuple(i) for i in x]
    if isinstance(x, dict):
        return {k: detuple(v) for k, v in x.items()}
    if isinstance(x, list):
        return [detuple(i) for i in x]
    return x


out = {k: detuple(st.get(k)) for k in
       ("name", "fields", "offsets", "size", "extent", "align",
        "has_bitfield", "has_vtable", "bases", "base_offsets",
        "own_fields")}
out["methods"] = {}
out["ctors"] = []
print(json.dumps(out, ensure_ascii=False))
