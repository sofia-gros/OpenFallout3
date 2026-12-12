#!/usr/bin/env python3
"""Synthetic verification of the brace-init implementation:
- cpp.py parses every brace form into ("initlist", ...) tuples.
- emit.py's fill produces the expected fixture stores (offsets,
  order, value-initialized tails) for hand-built struct layouts.
Run from the shadow tree so imports resolve to the patched copies.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SHADOW = os.path.join(HERE, "shadow")
sys.path.insert(0, SHADOW)
sys.path.insert(0, os.path.join(SHADOW, "work"))

import cpp  # noqa: E402
import decl  # noqa: E402
import emit as emitmod  # noqa: E402

FAILS = []


def check(label, cond, extra=""):
    print("%s %s %s" % ("PASS" if cond else "FAIL", label, extra))
    if not cond:
        FAILS.append(label)


# ---------------- cpp.py parsing ----------------
STRUCTS = {"Inner", "Outer", "WithStr"}

body = cpp.parse_body(
    "{ Outer o = {1, 2.0f, 3, 4, 5, nullptr, 9}; }", STRUCTS)
decl_stmt = body[0]
check("cpp decl brace", decl_stmt[0] == "decl"
      and decl_stmt[1][0][2][0] == "initlist"
      and len(decl_stmt[1][0][2][2]) == 7, repr(decl_stmt)[:120])

body = cpp.parse_body("{ Inner v = (Inner){1, 2.0f}; }", STRUCTS)
init = body[0][1][0][2]
check("cpp compound literal", init[0] == "initlist"
      and init[1] == ("struct", "Inner") and len(init[2]) == 2,
      repr(init)[:100])

body = cpp.parse_body("{ Inner v = Inner{1, 2.0f}; }", STRUCTS)
init = body[0][1][0][2]
check("cpp Type{...}", init[0] == "initlist"
      and init[1] == ("struct", "Inner"), repr(init)[:100])

body = cpp.parse_body("{ int a[4] = {1, 2,}; }", STRUCTS)
init = body[0][1][0][2]
check("cpp array + trailing comma", init[0] == "initlist"
      and len(init[2]) == 2, repr(init)[:100])

body = cpp.parse_body("{ Outer o = {.tail = 9, .in = {1}}; }", STRUCTS)
init = body[0][1][0][2]
check("cpp designators", init[0] == "initlist"
      and init[2][0][0] == "desig" and init[2][0][1] == "tail"
      and init[2][1][0] == "desig"
      and init[2][1][2][0] == "initlist", repr(init)[:160])

# ---------------- emit.py fill ----------------
def layout(name, fields, size):
    """fields: [(name, ty, offset)] in declaration order."""
    return {"name": name,
            "fields": {f[0]: f[1] for f in fields},
            "offsets": {f[0]: f[2] for f in fields},
            "size": size, "extent": size, "align": 4, "methods": {},
            "ctors": [], "has_bitfield": False, "has_vtable": False,
            "bases": [], "base_offsets": {},
            "own_fields": [f[0] for f in fields]}


INT = ("prim", "int")
FLT = ("prim", "float")
CHR = ("prim", "char")
CHARP = ("ptr", ("prim", "char"))

info = decl.BlockInfo()
info.structs["Inner"] = layout(
    "Inner", [("a", INT, 0), ("b", FLT, 4)], 8)
info.structs["Outer"] = layout("Outer", [
    ("in", ("struct", "Inner"), 0),
    ("arr", ("array", INT, 3), 8),
    ("name", CHARP, 20),
    ("tail", INT, 24)], 28)
info.structs["WithStr"] = layout("WithStr", [
    ("name", ("array", CHR, 8), 0), ("n", INT, 8)], 12)


def run_ctx(stmts, ret_ty=None):
    em = emitmod.Emitter(info)
    ctx = emitmod.FnCtx(em, ret_ty, None)
    for s in stmts:
        ctx.stmt(s)
    return ctx.out


def has(out, *subs):
    text = "\n".join(out)
    return all(s in text for s in subs)


# 1. elided flat list for a struct local
out = run_ctx([("decl", [("o", ("struct", "Outer"),
                          ("initlist", None,
                           [("num", "1"), ("num", "2.0"),
                            ("num", "3"), ("num", "4"), ("num", "5"),
                            ("null",), ("num", "9")]))])])
check("emit elided struct", has(
    out, "env.alloc(28)",
    "env.set_fix::<i32>(o, 1);",              # in.a @0
    "env.set_fix::<f32>((o + 4), (2.0f64 as f32));",  # in.b @4
    "env.set_fix::<i32>((o + 8), 3);",        # arr[0]
    "env.set_fix::<i32>(((o + 8) + 8), 5);",  # arr[2]
    "env.set_fix::<u32>((o + 20), (PTR_NULL as u32));",  # name
    "env.set_fix::<i32>((o + 24), 9);"),      # tail
    "\n".join(out))

# 2. braced partial: {{7}} -> in.a=7, everything else value-init
out = run_ctx([("decl", [("o", ("struct", "Outer"),
                          ("initlist", None,
                           [("initlist", None, [("num", "7")])]))])])
check("emit braced partial", has(
    out, "env.set_fix::<i32>(o, 7);",
    "env.set_fix::<f32>((o + 4), 0.0);",      # in.b zero
    "env.fix_memset((o + 8), 0, 12);",        # arr zeroed
    "env.set_fix::<u32>((o + 20), 0);",        # name zero
    "env.set_fix::<i32>((o + 24), 0);"),      # tail zero
    "\n".join(out))

# 3. partial array local
out = run_ctx([("decl", [("a", ("array", INT, 4),
                          ("initlist", None,
                           [("num", "1"), ("num", "2")]))])])
check("emit partial array", has(
    out, "env.alloc(16)",
    "env.set_fix::<i32>(a, 1);",
    "env.set_fix::<i32>((a + 4), 2);",
    "env.set_fix::<i32>((a + 8), 0);",
    "env.set_fix::<i32>((a + 12), 0);"), "\n".join(out))

# 4. array of structs, braced, second element partial
out = run_ctx([("decl", [("a", ("array", ("struct", "Inner"), 2),
                          ("initlist", None,
                           [("initlist", None,
                             [("num", "1"), ("num", "2.0")]),
                            ("initlist", None, [("num", "3")])]))])])
check("emit array of structs", has(
    out, "env.set_fix::<i32>(a, 1);",
    "env.set_fix::<f32>((a + 4), (2.0f64 as f32));",
    "env.set_fix::<i32>((a + 8), 3);",
    "env.set_fix::<f32>(((a + 8) + 4), 0.0);"), "\n".join(out))

# 5. char array field from a string literal
out = run_ctx([("decl", [("w", ("struct", "WithStr"),
                          ("initlist", None,
                           [("str", '"abc"'), ("num", "7")]))])])
check("emit char array from string", has(
    out, "env.set_fix::<u8>(w, 97);",
    "env.set_fix::<u8>((w + 2), 99);",
    "env.set_fix::<u8>((w + 3), 0);",
    "env.fix_memset((w + 4), 0, 4);",
    "env.set_fix::<i32>((w + 8), 7);"), "\n".join(out))

# 6. expression position: temporary materialization
em = emitmod.Emitter(info)
ctx = emitmod.FnCtx(em, ("struct", "Inner"), None)
rs, ty = ctx.expr(("initlist", ("struct", "Inner"),
                   [("num", "1"), ("num", "2.0")]))
check("emit temp materialize", ty == ("struct", "Inner")
      and has(ctx.out, "env.alloc(8)",
              "env.set_fix::<i32>(%s, 1);" % rs), "\n".join(ctx.out))

# 7. designator: only .tail given
out = run_ctx([("decl", [("o", ("struct", "Outer"),
                          ("initlist", None,
                           [("desig", "tail", ("num", "5"))]))])])
check("emit designator", has(
    out, "env.set_fix::<i32>((o + 24), 5);",
    "env.fix_memset(o, 0, 8);"), "\n".join(out))

# 8. too many initializers must fail, not silently drop
em = emitmod.Emitter(info)
ctx = emitmod.FnCtx(em, None, None)
try:
    ctx.stmt(("decl", [("a", ("array", INT, 2),
                        ("initlist", None,
                         [("num", "1"), ("num", "2"), ("num", "3")]))]))
    check("emit overflow fails", False, "no GenFail")
except emitmod.GenFail as e:
    check("emit overflow fails", "too many" in str(e), str(e))

print("FAILURES:", FAILS if FAILS else "none")
sys.exit(1 if FAILS else 0)
