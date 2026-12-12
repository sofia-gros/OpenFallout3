import os, sys, json
H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H)
import defindex
CANON = "/home/hatch/workspace/openfallout3/f3_decomp"
markers = {}
for dp, dn, fn in os.walk(os.path.join(CANON, "src")):
    for f in fn:
        if not f.endswith(".cpp"):
            continue
        p = os.path.join(dp, f)
        rel = os.path.relpath(p, CANON)
        try:
            src = open(p, encoding="utf-8", errors="replace").read()
        except Exception:
            continue
        if "@f" not in src:
            continue
        idx = defindex.unit_def_index(src)
        for va, ref in idx["marker"].items():
            markers.setdefault(va, []).append(
                {"unit": rel, "owner": ref["owner"], "name": ref["name"],
                 "kind": ref["kind"]})
json.dump(markers, open("markers.json", "w"))
print("marker vas:", len(markers))
