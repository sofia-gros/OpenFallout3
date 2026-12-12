import json, os, sys
H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H); sys.path.insert(0, os.path.join(H, "work"))
os.chdir(os.path.join(H, "work"))
import gen, defindex, demangle
idx = gen.method_symbol_index()
hits = idx.get(("method", "NiTransformController", "CopyMemberData"), [])
print("symbol index hits:", hits)
for va, unit in hits:
    info = gen._whole_info(unit)
    ks = [(o, n) for (o, n) in info.methods if n == "CopyMemberData"]
    print(unit, "methods named CopyMemberData:", ks)
    for (o, n) in ks:
        e = info.methods[(o, n)]
        print("  owner:", o, "bodied:", e["body_toks"] is not None,
              "params:", [p[0] for p in e["params"]], "ret:", e["ret"])
