import sys, os
HERE = os.path.dirname(os.path.abspath(__file__))
GEN8 = os.path.dirname(HERE)
sys.path.insert(0, GEN8); sys.path.insert(0, os.path.join(GEN8, "work"))
import driver
driver._init(os.path.join(GEN8, "work", "adapter.py"))
import adapter_under_test as A
from clang import cindex as C
va, unit = sys.argv[1].lower(), sys.argv[2]
found, stage, reason = driver._locate({"va": va, "unit": unit})
cu, cur, du = found
src = open(cu.path, encoding="utf-8", errors="replace").read()
hits = 0
for c in cur.walk_preorder():
    t = c.type
    if t is None: continue
    try:
        A.conv_type(t)
    except A.Fail as e:
        if "function type" in e.reason or "member pointer" in e.reason:
            print("node", str(c.kind).split(".")[-1], repr(c.spelling),
                  "| type", t.kind, repr(t.spelling),
                  "| src:", src[c.extent.start.offset:c.extent.end.offset][:120].replace("\n"," "))
            hits += 1
            if hits >= 10: break
print("hits", hits)
