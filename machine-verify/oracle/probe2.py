import os, sys
H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H); sys.path.insert(0, os.path.join(H, "work"))
os.chdir(os.path.join(H, "work"))
import gen
coll = gen.make_method_candidates()
pool = coll("NiTransformController", "CopyMemberData", None)
print("pool size:", len(pool))
for info2, e, o2, va in pool:
    print("va:", va, "owner:", o2, "params:", [p[0] for p in e["params"]], "ret:", e["ret"])
