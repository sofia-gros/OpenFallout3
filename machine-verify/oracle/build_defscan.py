import os, sys, json
H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H)
import defindex
CANON = "/home/hatch/workspace/openfallout3/f3_decomp"
index = {}
n = 0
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
        n += 1
        idx = defindex.unit_def_index(src)
        for (o, nm), ref in idx["owner_name"].items():
            index.setdefault(nm, []).append(
                {"unit": rel, "owner": o, "kind": ref["kind"],
                 "ns_va": ref.get("ns_va")})
        for va, ref in idx["fun_va"].items():
            index.setdefault(ref["name"], []).append(
                {"unit": rel, "owner": ref["owner"], "kind": ref["kind"],
                 "ns_va": va, "fun_va": True})
json.dump(index, open("defscan.json", "w"))
print("units scanned:", n, "names:", len(index))
