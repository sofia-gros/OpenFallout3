#!/usr/bin/env python3
"""Build the method-row judgment sample.

Selects newly-generatable method rows (class M) from coverage output,
applies the harness-drivability restrictions documented in
GEN-METHOD-REPORT.md, and emits into out/m/:
  gen_m.rs            Rust side (drop into a genharness copy as gen_rows.rs)
  driver_m_<tag>.cpp  canon-side driver per unit (UNIT_M sections generated)
  cases_m_<tag>.txt   case file per unit
  sample.json         the sample manifest (rows, kinds, restrictions hit)

Canon driver = phase2/harness/driver.cpp with the call_target function
replaced by generated branches. Declarations reproduce the canon
signature inside a struct of the same name and scope nesting (from the
mangled name), so the referenced symbol is the canon one; instance
methods are invoked through qualified calls (Cls::Method), which call
the exact body without vtable dispatch.
"""
import json
import os
import random
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen  # noqa: E402
import extract  # noqa: E402
import defindex  # noqa: E402
import msvc_sig  # noqa: E402
from emit import GenFail  # noqa: E402
from cpp import ParseError  # noqa: E402

GEN_DIR = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(GEN_DIR, "out", "m")
DRIVER_SRC = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/phase2/harness/driver.cpp")
img = extract.Image()

SCALAR_OK = {"bool", "char", "signed char", "unsigned char", "wchar_t",
             "short", "short int", "unsigned short", "unsigned short int",
             "int", "unsigned", "unsigned int", "long", "long int",
             "unsigned long", "unsigned long int", "float"}
IDENT_RE = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*$")


def cxx_type(t):
    if t[0] == "prim":
        return t[1]
    if t[0] == "struct":
        return t[1]
    if t[0] == "ptr":
        return cxx_type(t[1]) + "*"
    if t[0] == "ref":
        return cxx_type(t[1]) + "&"
    raise GenFail("driver type %r" % (t,))


def type_ok(t, depth=0):
    """Harness-drivable type check for params/returns."""
    if t is None:
        return True
    if t[0] == "prim":
        return t[1] in SCALAR_OK
    if t[0] in ("ptr", "ref"):
        if depth >= 1:
            return False  # no pointer-to-pointer
        inner = t[1]
        if inner[0] == "prim":
            return True  # any scalar pointee incl. double (out64 read)
        if inner[0] == "struct":
            return bool(IDENT_RE.match(inner[1]))
        return False
    return False


def ret_ok(t):
    if t is None or t == ("prim", "void"):
        return True
    return type_ok(t)


def type_has_ptr(t, info, seen=None):
    """True if a value of this type can hold a pointer, directly or
    inside a nested struct/array. An unknown or unresolved struct
    layout counts as pointer-bearing (conservative)."""
    if seen is None:
        seen = set()
    if t[0] in ("ptr", "ref"):
        return True
    if t[0] == "array":
        return type_has_ptr(t[1], info, seen)
    if t[0] == "struct":
        if t[1] in seen:
            return False
        seen.add(t[1])
        st = info.structs.get(t[1])
        if st is None or st.get("unresolved"):
            return True
        return any(type_has_ptr(ft, info, seen)
                   for ft in st["fields"].values())
    return False


def accessed_idents(ti):
    """Identifiers appearing in the target body and in every method /
    ctor body of the same owner struct (a callee on `this` reads the
    same object's fields)."""
    info = ti["info"]
    owner = ti["owner"]
    ids = set()

    def eat(entry):
        bt = entry.get("body_toks") if entry else None
        if bt:
            ids.update(t.text for t in bt if t.kind == "id")

    eat(ti["entry"])
    st = info.structs.get(owner) or {}
    for e in (st.get("methods") or {}).values():
        eat(e)
    for e in st.get("ctors") or []:
        eat(e)
    for (ow, _nm), e in info.methods.items():
        if ow == owner:
            eat(e)
    return ids


def check_row(unit, va):
    """Returns (tinfo, em, skip_reason). Exactly one of the first two
    and the last is not None."""
    try:
        text, em, ti = gen.transpile_target(unit, va, img)
    except (GenFail, ParseError) as e:
        return None, None, "genfail: %s" % e
    except Exception as e:  # noqa: BLE001
        return None, None, "exc: %s: %s" % (type(e).__name__, e)
    if ti["kind"] == "free":
        return None, None, "not a method row"
    if em.global_list:
        return None, None, "binds globals (%d)" % len(em.global_list)
    dem = ti["dem"]
    if dem is None:
        return None, None, "no mangled symbol"
    owner = ti["owner"]
    if not IDENT_RE.match(owner or ""):
        return None, None, "owner not a plain identifier"
    for sc in dem["scopes"]:
        if not IDENT_RE.match(sc):
            return None, None, "scope not a plain identifier: %s" % sc
    info = ti["info"]
    st = info.structs.get(owner)
    if st is None or st.get("unresolved"):
        return None, None, "owner struct unresolved"
    if not (1 <= st["size"] <= 2048):
        # the canon driver's SETFIX hex buffer holds 2048 bytes
        return None, None, "owner size %d" % st["size"]
    entry = ti["entry"]
    sym = defindex.units_index().get(va, (None, ""))[1]
    if sym:
        ti = dict(ti)
        ti["symbol"] = sym
    if not ret_ok(entry["ret"]):
        return None, None, "return type %r" % (entry["ret"],)
    n_out = 0
    for pty, _pn in entry["params"]:
        if not type_ok(pty):
            return None, None, "param type %r" % (pty,)
        if pty[0] in ("ptr", "ref") and pty[1][0] == "prim":
            n_out += 1
    if n_out > 1:
        return None, None, "more than one out-param"
    # Resolution consistency: when units.json carries a mangled symbol
    # for this VA, the resolved (owner, name) must match it. A mismatch
    # means the block/marker fallback bound a neighboring function
    # (measured case: VA 007500f0 is ZCtl::FUN_007500f0 in units.json
    # but the marker fallback resolved ZGameForm::IsB5 in the same
    # unit). Judging such a row would compare the wrong function on
    # both sides and could manufacture a pass, so it is excluded.
    if dem is not None:
        dname = dem.get("name")
        downer = None
        if dem.get("scopes"):
            downer = dem["scopes"][0]
        elif dem.get("first_comp"):
            downer = dem["first_comp"]
        if ti["kind"] == "free":
            downer = None  # owner check applies to method rows only
        # A symbol named FUN_<va> carries no name information (the
        # decomp build could not name the function); the source-side
        # real name found via the marker association is then the
        # correct one and only the owner is checked. An informative
        # symbol name must match exactly.
        if dem.get("kind") in ("method", "ctor", "dtor") and dname \
                and dname != "FUN_" + va and ti["name"] != dname:
            return None, None, "resolution mismatch: symbol %s vs %s" \
                % (dname, ti["name"])
        if downer and ti["owner"] != downer:
            return None, None, "resolution mismatch: owner %s vs %s" \
                % (downer, ti["owner"])
    # Fixture pointer consistency: in the harness model a pointer is
    # an offset on the generated side and a real address on the canon
    # side, so a pointer value stored IN memory cannot mean the same
    # thing on both sides (canon null is 0; generated null is
    # u32::MAX; pattern bytes are wild addresses for canon but
    # in-fixture offsets for the generated side). A row whose body can
    # read a pointer-bearing field of the this-object, or a pointee
    # struct with a pointer-bearing layout, is therefore out of scope
    # for judgment under this model (counted, not silently dropped).
    acc = accessed_idents(ti)
    for fname, fty in st["fields"].items():
        if fname == "__vptr":
            continue
        if fname in acc and type_has_ptr(fty, info):
            return None, None, "reads pointer field %s (fixture model)" \
                % fname
    for pty, _pn in entry["params"]:
        if pty[0] in ("ptr", "ref") and pty[1][0] == "struct" \
                and type_has_ptr(pty[1], info):
            return None, None, \
                "pointee layout pointer-bearing (fixture model)"
    return ti, em, None


# ------------------------------------------------------------ rust side
def build_rust(sample):
    chunks = ["//! Generated reference implementations (method sample).",
              "//! Produced by machine-verify/gen build_m.py.",
              "use crate::env::*;", ""]
    dispatch = ["pub fn run_row(va: &str, io: &mut Io, out: &mut String) -> bool {",
                "    match va {"]
    for unit, va in sample:
        text, em, ti = gen.transpile_target(unit, va, img)
        adapter = gen.emit_adapter_method(va, ti, em)
        chunks.append(text)
        chunks.append(adapter)
        dispatch.append("        \"%s\" => { run_%s(io, out); true }" % (va, va))
    dispatch.append("        _ => false,")
    dispatch.append("    }")
    dispatch.append("}")
    chunks.append("\n".join(dispatch))
    return "\n".join(chunks) + "\n"


# ------------------------------------------------------------ canon side
def eff_kind(ti):
    """Effective kind for driver generation: a method whose name is
    the owner name is a constructor whatever the resolver labeled it
    (MSVC rejects a return type on it, C2380)."""
    if ti["kind"] in ("ctor", "dtor"):
        return ti["kind"]
    if ti["name"] == ti["owner"]:
        return "ctor"
    if ti["name"] == "~" + (ti["owner"] or ""):
        return "dtor"
    return ti["kind"]


def sig_text(ti):
    """(decl_line_inside_struct, is_static) for the target method."""
    entry = ti["entry"]
    dem = ti["dem"]
    kind = eff_kind(ti)
    # Preferred: decode the true mangled symbol. decl.py drops
    # cv-qualifiers, but MSVC encodes them (const method QBE vs QAE,
    # pointer-to-const PBU vs PAU), so a declaration rebuilt from the
    # parsed signature alone can name a symbol that does not exist.
    sym = ti.get("symbol")
    if sym:
        try:
            dec = msvc_sig.decode_signature(sym)
            if len(dec["params"]) == len(entry["params"]):
                params = ", ".join(dec["params"])
                if kind == "ctor":
                    return "%s(%s);" % (ti["owner"], params), False
                if kind == "dtor":
                    return "~%s();" % ti["owner"], False
                if dec["static"]:
                    return "static %s %s(%s);" % (dec["ret"], ti["name"],
                                                  params), True
                virt = "virtual " if dem.get("is_virtual") else ""
                return "%s%s %s(%s)%s;" % (
                    virt, dec["ret"], ti["name"], params,
                    " const" if dec["const"] else ""), False
        except msvc_sig.DecodeFail:
            pass
    params = ", ".join(cxx_type(p[0]) + (" " + p[1] if p[1] else "")
                       for p in entry["params"])
    if kind == "ctor":
        return "%s(%s);" % (ti["owner"], params), False
    if kind == "dtor":
        return "~%s();" % ti["owner"], False
    ret = cxx_type(entry["ret"]) if entry["ret"] else "void"
    virt = "virtual " if dem.get("is_virtual") else ""
    if entry.get("static"):
        cc = entry.get("cc") or ""
        return "static %s %s(%s);" % (ret + (" " + cc if cc else ""),
                                      ti["name"], params), True
    return "%s%s %s(%s);" % (virt, ret, ti["name"], params), False


def decl_block(ti_list):
    """Declarations grouped by (scope chain, owner)."""
    groups = {}
    for ti in ti_list:
        dem = ti["dem"]
        key = (tuple(dem["scopes"][1:]), ti["owner"])
        groups.setdefault(key, []).append(ti)
    out = []
    for (scopes, owner), tis in sorted(groups.items()):
        lines = []
        indent = ""
        for ns in reversed(scopes):
            lines.append("%snamespace %s {" % (indent, ns))
            indent += "    "
        lines.append("%sstruct %s {" % (indent, owner))
        for ti in tis:
            decl, _st = sig_text(ti)
            lines.append("%s    %s" % (indent, decl))
        lines.append("%s};" % indent)
        for ns in reversed(scopes):
            indent = indent[:-4]
            lines.append("%s}" % indent)
        out.extend(lines)
    return "\n".join(out)


QUALS = {}  # owner name -> fully qualified name, set per unit


def cxx_type_q(t):
    if t[0] == "struct":
        return QUALS.get(t[1], t[1])
    if t[0] == "ptr":
        return cxx_type_q(t[1]) + "*"
    if t[0] == "ref":
        return cxx_type_q(t[1]) + "&"
    return cxx_type(t)


def arg_expr(i, pty):
    a = "c->args[%d]" % i
    if pty[0] == "prim":
        n = pty[1]
        if n == "float":
            return "bits_f32(%s.u)" % a
        if n == "bool":
            return "(%s.u != 0)" % a
        if n in ("char", "signed char", "unsigned char"):
            return "(%s)%s.i" % (pty[1], a)
        if n in ("short", "short int"):
            return "(short)%s.i" % a
        if n in ("unsigned short", "unsigned short int", "wchar_t"):
            return "(%s)%s.u" % (n, a)
        if n.startswith("unsigned"):
            return "(%s)%s.u" % (n, a)
        return "(%s)%s.i" % (n, a)
    if pty[0] == "ptr":
        t = cxx_type_q(pty)
        return "(%s.u == 0xFFFFFFFF ? (%s)0 : (%s)(g_arena + FIX_OFF + %s.u))" \
            % (a, t, t, a)
    if pty[0] == "ref":
        t = cxx_type_q(pty[1])
        return "*(%s*)(g_arena + FIX_OFF + %s.u)" % (t, a)
    raise GenFail("arg type %r" % (pty,))


def branch_body(ti):
    va = ti["va"]
    entry = ti["entry"]
    dem = ti["dem"]
    owner = ti["owner"]
    scopes = dem["scopes"][1:]
    qual = "::".join(list(reversed(scopes)) + [owner])
    args = ", ".join(arg_expr(i, p[0]) for i, p in enumerate(entry["params"]))
    lines = []
    ret = entry["ret"]
    kind = eff_kind(ti)
    capture = "{ unsigned ae, de; __asm { mov ae, eax } __asm { mov de, edx } r->eax_v = ae; r->edx_v = de; }"
    if kind == "ctor":
        lines.append("            %s* obj = (%s*)(g_arena + FIX_OFF);" % (qual, qual))
        lines.append("            new (obj) %s(%s);" % (qual, args))
        lines.append("            r->eax_v = 0; r->edx_v = 0;")
    elif kind == "dtor":
        lines.append("            %s* obj = (%s*)(g_arena + FIX_OFF);" % (qual, qual))
        lines.append("            obj->~%s();" % owner)
        lines.append("            r->eax_v = 0; r->edx_v = 0;")
    elif entry.get("static"):
        call = "%s::%s(%s)" % (qual, ti["name"], args)
        lines.extend(ret_capture(call, ret, entry, capture))
    else:
        lines.append("            %s* obj = (%s*)(g_arena + FIX_OFF);" % (qual, qual))
        call = "obj->%s::%s(%s)" % (owner, ti["name"], args)
        lines.extend(ret_capture(call, ret, entry, capture))
    # out64 for the single out-param
    for i, p in enumerate(entry["params"]):
        if p[0][0] in ("ptr", "ref") and p[0][1][0] == "prim":
            lines.append("            { double* op = (double*)(g_arena + FIX_OFF + c->args[%d].u); memcpy(&r->out64bits, op, 8); r->has_out64 = 1; }" % i)
    return lines


def branch_text(ti):
    """Branch lines for call_target. Constructor/destructor bodies
    cannot live inside call_target: a placement-new construction in a
    function that also contains __try makes MSVC require object
    unwinding (error C2712). They are emitted as separate do_m<va>
    functions (see build_driver) and invoked through call_guarded."""
    va = ti["va"]
    if eff_kind(ti) in ("ctor", "dtor"):
        return ["        else if (!strcmp(c->target, \"M%s\")) {" % va,
                "            { unsigned e = call_guarded(do_m%s, c, r);"
                " if (e) r->exc = e; }" % va,
                "        }"]
    lines = ["        else if (!strcmp(c->target, \"M%s\")) {" % va]
    lines.extend(branch_body(ti))
    lines.append("        }")
    return lines


def do_fn_text(ti):
    """A standalone do_m<va>(CaseDef*, CallRes*) holding a ctor/dtor
    branch body, dedented out of call_target (see branch_text)."""
    body = branch_body(ti)
    out = ["static void do_m%s(CaseDef* c, CallRes* r) {" % ti["va"]]
    for ln in body:
        out.append(ln[8:] if ln.startswith("            ") else ln)
    out.append("}")
    return "\n".join(out)


def ret_capture(call, ret, entry, capture):
    lines = []
    if ret is None or ret == ("prim", "void"):
        lines.append("            %s;" % call)
        lines.append("            r->eax_v = 0; r->edx_v = 0;")
        return lines
    if ret == ("prim", "float"):
        lines.append("            float v = %s;" % call)
        lines.append("            memcpy(&r->f32bits, &v, 4); r->has_f32 = 1;")
        lines.append("            r->eax_v = r->f32bits; r->edx_v = 0;")
        return lines
    if ret[0] == "prim":
        n = ret[1]
        lines.append("            %s v = %s;" % (cxx_type(ret), call))
        lines.append("            " + capture)
        if n in ("bool", "char", "signed char", "unsigned char"):
            lines.append("            r->eax_v &= 0xFF;")
        elif n in ("short", "short int", "unsigned short",
                   "unsigned short int", "wchar_t"):
            lines.append("            r->eax_v &= 0xFFFF;")
        lines.append("            (void)v;")
        return lines
    if ret[0] in ("ptr", "ref"):
        lines.append("            void* v = (void*)%s;" % (
            call if ret[0] == "ptr" else "&" + call))
        lines.append("            if (!v) r->eax_v = 0xFFFFFFFF;")
        lines.append("            else if ((char*)v >= g_arena + FIX_OFF && (char*)v < g_arena + FIX_OFF + FIX_SIZE) r->eax_v = (unsigned)((char*)v - (g_arena + FIX_OFF));")
        lines.append("            else r->eax_v = (unsigned)(size_t)v;")
        lines.append("            r->edx_v = 0;")
        return lines
    raise GenFail("driver return %r" % (ret,))


def build_driver(ti_list):
    global QUALS
    QUALS = {}
    for ti in ti_list:
        scopes = ti["dem"]["scopes"]
        if scopes:
            QUALS[ti["owner"]] = "::".join(reversed(scopes))
    # forward declarations for struct types named in signatures that
    # are not sample owners (pointer/reference mentions only; by-value
    # struct params/returns were rejected in check_row)
    fwd = set()

    def walk(t):
        if t is None:
            return
        if t[0] == "struct":
            if t[1] not in QUALS and IDENT_RE.match(t[1]):
                fwd.add(t[1])
        elif t[0] in ("ptr", "ref", "array"):
            walk(t[1])

    for ti in ti_list:
        walk(ti["entry"]["ret"])
        for pty, _pn in ti["entry"]["params"]:
            walk(pty)
    src = open(DRIVER_SRC).read()
    # replace the targets declaration section
    t0 = src.index("// ---------------------------------------------------------------- targets")
    t1 = src.index("// ---------------------------------------------------------------- S batch")
    decls = "#include <new>\n// ---------------------------------------------------------------- targets (UNIT_M, generated)\n" \
        + "".join("struct %s;\n" % n for n in sorted(fwd)) \
        + decl_block(ti_list) + "\n\n"
    src = src[:t0] + decls + src[t1:]
    # replace call_target with a generated version
    c0 = src.index("static int call_target(CaseDef* c, CallRes* r) {")
    c1 = src.index("static void emit_diff")
    branches = []
    for ti in ti_list:
        branches.extend(branch_text(ti))
    helpers = ["static unsigned call_guarded(void (*fn)(CaseDef*, CallRes*),"
               " CaseDef* c, CallRes* r) {",
               "    __try { fn(c, r); } __except (1) {"
               " return GetExceptionCode(); }",
               "    return 0;",
               "}",
               ""]
    for ti in ti_list:
        if eff_kind(ti) in ("ctor", "dtor"):
            helpers.append(do_fn_text(ti))
            helpers.append("")
    fn = "\n".join(helpers) + """static int call_target(CaseDef* c, CallRes* r) {
    memset(r, 0, sizeof(*r));
    unsigned short cw_old, cw_new = (unsigned short)c->cw;
    __asm { fnstcw cw_old }
    __asm { fldcw cw_new }
    __try {
        if (0) { }
%s
        else {
            __asm { fldcw cw_old }
            return 0;
        }
    } __except (1) {
        r->exc = GetExceptionCode();
    }
    __asm { fldcw cw_old }
    return 1;
}

""" % "\n".join(branches)
    src = src[:c0] + fn + src[c1:]
    return src


# ------------------------------------------------------------ cases
F32 = lambda x: struct.unpack("<I", struct.pack("<f", x))[0]  # noqa: E731
PTR_BASE = 8192


def obj_image(st, variant, rng):
    """SETFIX hex for the this-object image under one variant."""
    size = st["size"]
    buf = bytearray(size)
    if variant == 0:
        pass  # all zero (fill byte also 0)
    elif variant == 1:
        for i in range(size):
            buf[i] = rng.getrandbits(8)
    else:
        # per-field distinct scalar patterns from the layout
        for fname, fty in st["fields"].items():
            off = st["offsets"][fname]
            if fty[0] != "prim":
                continue
            n = fty[1]
            if n == "float":
                v = struct.pack("<f", 1.25 + 0.5 * (off % 7))
            elif n in ("double",):
                v = struct.pack("<d", 2.5 + (off % 5))
            elif n in ("bool",):
                v = bytes([off % 2])
            else:
                v = (0x01010101 * (off // 4 + 3) & 0xFFFFFFFF).to_bytes(4, "little")
                sz = {"char": 1, "signed char": 1, "unsigned char": 1,
                      "short": 2, "short int": 2, "unsigned short": 2,
                      "unsigned short int": 2, "wchar_t": 2}.get(n, 4)
                v = v[:sz]
            buf[off:off + len(v)] = v
    return buf.hex()


def arg_tokens(entry, aset):
    toks = []
    ptr_k = 0
    for pty, _pn in entry["params"]:
        if pty[0] == "prim":
            n = pty[1]
            if n == "float":
                vals = [0x00000000, 0x3F800000, 0xBF000000, 0x42C80000]
                toks.append("f32:%08x" % vals[aset % len(vals)])
            elif n == "bool":
                toks.append("i32:%d" % (aset % 2))
            elif n in ("unsigned short", "unsigned short int", "wchar_t"):
                toks.append("u16:%d" % [0, 1, 255, 65535][aset % 4])
            elif n.startswith("unsigned"):
                toks.append("i32:%d" % [0, 1, 7, 100000][aset % 4])
            else:
                toks.append("i32:%d" % [0, 1, -1, 7][aset % 4])
        elif pty[0] in ("ptr", "ref"):
            if pty[0] == "ptr" and aset == 3 and not (
                    pty[1][0] == "prim"):
                toks.append("null")
            else:
                toks.append("ptr:%d" % (PTR_BASE + 256 * ptr_k))
            ptr_k += 1
        else:
            raise GenFail("case arg %r" % (pty,))
    return toks


def build_cases(ti_list):
    lines = []
    for ti in ti_list:
        va = ti["va"]
        entry = ti["entry"]
        st = ti["info"].structs[ti["owner"]]
        lines.append("ROW %s GEN" % va)
        cid = 0
        for variant in range(3):
            for aset in range(4):
                cid += 1
                toks = arg_tokens(entry, aset)
                lines.append("CASE m%s_%02d M%s 007f 00 %s"
                             % (va, cid, va, " ".join(toks)))
                img_hex = obj_image(st, variant, random.Random(0xB00 + variant))
                if img_hex:
                    lines.append("SETFIX 0 %s" % img_hex)
                # pointee scratch images
                pk = 0
                for pty, _pn in entry["params"]:
                    if pty[0] in ("ptr", "ref"):
                        scr = bytes(random.Random(0xC00 + pk).getrandbits(8)
                                    for _ in range(64))
                        lines.append("SETFIX %d %s" % (PTR_BASE + 256 * pk,
                                                       scr.hex()))
                        pk += 1
                lines.append("RUN")
    return "\n".join(lines) + "\n"


# ------------------------------------------------------------ main
def main():
    cov_files = sys.argv[1:]
    if not cov_files:
        cov_files = [os.path.join(GEN_DIR, "out", "coverage_%s.jsonl" % p)
                     for p in ("located", "mismatch", "remaining")]
    cand = []
    seen = set()
    for path in cov_files:
        if not os.path.exists(path):
            continue
        for line in open(path):
            r = json.loads(line)
            if r.get("ok") and r.get("cls") == "M" and r["va"] not in seen:
                seen.add(r["va"])
                cand.append((r["unit"], r["va"]))
    print("M candidates:", len(cand))
    sample = []
    skipped = []
    by_unit = {}
    for unit, va in cand:
        ti, em, why = check_row(unit, va)
        if ti is None:
            skipped.append({"unit": unit, "va": va, "why": why})
            continue
        ti = dict(ti)
        ti["va"] = va
        by_unit.setdefault(unit, []).append(ti)
    # owner-name collision inside one unit (different layouts): keep the
    # first layout per owner name
    for unit, tis in by_unit.items():
        owners = {}
        keep = []
        for ti in tis:
            st = ti["info"].structs[ti["owner"]]
            sig = (st["size"], tuple(sorted(st["offsets"].items())))
            if ti["owner"] in owners and owners[ti["owner"]] != sig:
                skipped.append({"unit": unit, "va": ti["va"],
                                "why": "owner layout collision"})
                continue
            owners[ti["owner"]] = sig
            keep.append(ti)
        by_unit[unit] = keep
    # cap: up to 6 rows per unit, ~64 rows total; units with more
    # generatable rows first (they exercise more of the generator)
    for unit, tis in sorted(by_unit.items(),
                            key=lambda kv: -len(kv[1])):
        tis.sort(key=lambda t: (t["kind"] == "method", t["va"]))
        for ti in tis[:4]:
            if len(sample) >= 64:
                break
            sample.append((unit, ti))
        if len(sample) >= 64:
            break
    print("sample rows:", len(sample), "units:", len(set(u for u, _ in sample)))
    os.makedirs(OUT, exist_ok=True)
    # rust side (all rows in one module)
    rust = build_rust([(u, ti["va"]) for u, ti in sample])
    open(os.path.join(OUT, "gen_m.rs"), "w").write(rust)
    # per-unit drivers + cases
    manifest = {"rows": [], "skipped": skipped}
    units = {}
    for unit, ti in sample:
        units.setdefault(unit, []).append(ti)
    for unit, tis in sorted(units.items()):
        tag = os.path.basename(unit).replace(".cpp", "").replace(".", "_")
        drv = build_driver(tis)
        open(os.path.join(OUT, "driver_m_%s.cpp" % tag), "w").write(drv)
        cases = build_cases(tis)
        open(os.path.join(OUT, "cases_m_%s.txt" % tag), "w").write(cases)
        for ti in tis:
            manifest["rows"].append({
                "va": ti["va"], "unit": unit, "kind": ti["kind"],
                "owner": ti["owner"], "name": ti["name"],
                "static": bool(ti["entry"].get("static")),
                "tag": tag})
    json.dump(manifest, open(os.path.join(OUT, "sample.json"), "w"), indent=1)
    print("wrote sample artifacts to", OUT)


if __name__ == "__main__":
    main()
