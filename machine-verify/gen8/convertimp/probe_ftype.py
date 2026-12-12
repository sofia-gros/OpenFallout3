import sys, os
HERE = os.path.dirname(os.path.abspath(__file__))
GEN8 = os.path.dirname(HERE)
sys.path.insert(0, GEN8); sys.path.insert(0, os.path.join(GEN8, "work"))
import driver
driver._init(os.path.join(GEN8, "work", "adapter.py"))
from clang import cindex as C
import json
va, unit = sys.argv[1].lower(), sys.argv[2]
found, stage, reason = driver._locate({"va": va, "unit": unit})
cu, cur, du = found
print("def_unit", du, "cursor", cur.kind, cur.spelling)
print("result_type:", cur.result_type.kind, cur.result_type.spelling)
for p in cur.get_arguments():
    t = p.type
    print("param", p.spelling, "| kind", t.kind, "| spelling", t.spelling,
          "| canonical", t.get_canonical().kind, t.get_canonical().spelling)
    if t.kind == C.TypeKind.POINTER:
        pt = t.get_pointee()
        print("   pointee:", pt.kind, pt.spelling)
    if t.get_canonical().kind == C.TypeKind.FUNCTIONPROTO:
        ct = t.get_canonical()
        print("   fn result:", ct.get_result().kind, ct.get_result().spelling,
              "| args:", [(a.kind, a.spelling) for a in ct.argument_types()])
# also walk body for VAR_DECLs / casts with function-ish types
n=0
for c in cur.walk_preorder():
    if c.kind in (C.CursorKind.VAR_DECL, C.CursorKind.CSTYLE_CAST_EXPR,
                  C.CursorKind.CXX_STATIC_CAST_EXPR, C.CursorKind.CXX_FUNCTIONAL_CAST_EXPR,
                  C.CursorKind.CXX_REINTERPRET_CAST_EXPR):
        k = c.type.kind if c.type else None
        if k == C.TypeKind.FUNCTIONPROTO or (k == C.TypeKind.POINTER and c.type.get_pointee().kind == C.TypeKind.FUNCTIONPROTO):
            print("body node", c.kind, c.spelling, "| type", k, c.type.spelling)
            n+=1
            if n>8: break
