import os, sys, json
H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H)
import defindex
CANON = "/home/hatch/workspace/openfallout3/f3_decomp"
name = sys.argv[1]
roots = sys.argv[2:] or ["src"]
hits = []
for root in roots:
    for dp, dn, fn in os.walk(os.path.join(CANON, root)):
        for f in fn:
            if not f.endswith(".cpp"):
                continue
            p = os.path.join(dp, f)
            rel = os.path.relpath(p, CANON)
            try:
                src = open(p, encoding="utf-8", errors="replace").read()
            except Exception:
                continue
            if name not in src:
                continue
            idx = defindex.unit_def_index(src)
            for (o, n), ref in idx["owner_name"].items():
                if n == name:
                    hits.append((rel, o, ref["kind"], ref.get("ns_va")))
            for va, ref in idx["fun_va"].items():
                if ref["name"] == name:
                    hits.append((rel, ref["owner"], ref["kind"], va))
for h in sorted(set(hits)):
    print(h)
