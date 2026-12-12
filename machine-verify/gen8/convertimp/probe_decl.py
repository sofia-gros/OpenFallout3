import sys, os
HERE = os.path.dirname(os.path.abspath(__file__))
GEN8 = os.path.dirname(HERE)
sys.path.insert(0, GEN8); sys.path.insert(0, os.path.join(GEN8, "work"))
import driver
driver._init(os.path.join(GEN8, "work", "adapter.py"))
from clang import cindex as C
va, unit = sys.argv[1].lower(), sys.argv[2]
found, stage, reason = driver._locate({"va": va, "unit": unit})
cu, cur, du = found
src = open(cu.path, encoding="utf-8", errors="replace").read()
def show(c, depth=0, maxdepth=4):
    if depth > maxdepth: return
    ext = src[c.extent.start.offset:c.extent.end.offset][:80].replace("\n", " ")
    print("  "*depth + "%s spell=%r type=%r src=%r" % (str(c.kind).split(".")[-1], c.spelling, c.type.spelling if c.type else None, ext))
    for ch in c.get_children():
        show(ch, depth+1, maxdepth)
for c in cur.walk_preorder():
    if c.kind == C.CursorKind.DECL_STMT:
        print("=== DECL_STMT at line", c.extent.start.line)
        show(c, 0, 3)
