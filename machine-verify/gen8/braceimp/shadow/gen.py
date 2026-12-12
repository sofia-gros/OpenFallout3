#!/usr/bin/env python3
"""Generator driver: canon C++ -> Rust transpilation, S-class templates,
harness adapter emission, and coverage measurement."""
import hashlib
import json
import os
import re
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cpp
import decl
import emit
from cpp import ParseError
from emit import Emitter, GenFail
from extract import Image, extract_block, CANON_ROOT

GEN_DIR = os.path.dirname(os.path.abspath(__file__))
OUT_DIR = os.path.join(GEN_DIR, "out")

_unit_cache = {}
_unit_index = {}


def load_unit(unit_rel):
    if unit_rel not in _unit_cache:
        path = os.path.join(CANON_ROOT, unit_rel)
        _unit_cache[unit_rel] = open(path, encoding="utf-8", errors="replace").read()
    return _unit_cache[unit_rel]


def unit_index(unit_rel):
    """Per-unit index: function name -> [(dstart, brace, fend)], namespace
    name -> [starts]. Built once per unit for coverage runs."""
    if unit_rel in _unit_index:
        return _unit_index[unit_rel]
    src = load_unit(unit_rel)
    defs = {}
    for m in re.finditer(r"(FUN_[0-9a-fA-F]{8})\s*\(", src):
        name = m.group(1).lower()
        i = m.start()
        j = i
        depth = 0
        found = None
        while j < len(src):
            c = src[j]
            if c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
            elif c == ";" and depth == 0:
                break
            elif c == "{" and depth == 0:
                found = j
                break
            j += 1
        if found is None:
            continue
        depth = 0
        j = found
        while j < len(src):
            if src[j] == "{":
                depth += 1
            elif src[j] == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        defs.setdefault(name, []).append((i, found, j + 1))
    nss = {}
    for m in re.finditer(r"namespace\s+(f3m_[0-9a-fA-F]+)\s*\{", src):
        nss.setdefault(m.group(1).lower(), []).append(m.start())
    _unit_index[unit_rel] = (defs, nss)
    return _unit_index[unit_rel]


def get_block(unit_rel, va_hex):
    """Return (BlockInfo, target_fname) or raise GenFail."""
    src = load_unit(unit_rel)
    fname = "FUN_" + va_hex.lower()
    block_text, _fn = extract_block_from_text(src, va_hex)
    if block_text is None:
        raise GenFail("canon function not found in unit")
    info = decl.parse_block(block_text)
    if fname not in info.functions:
        # maybe a method (owner::name) — search methods
        for (owner, mname), e in info.methods.items():
            if mname == fname:
                raise GenFail("target is a method %s::%s" % (owner, mname))
        raise GenFail("target not in parsed block")
    return info, fname


def extract_block_from_text(src, va_hex, unit_rel=None):
    """extract_block but on already-loaded text."""
    fname = "FUN_" + va_hex.lower()
    defs = []
    if unit_rel is not None:
        idx_defs, _idx_nss = unit_index(unit_rel)
        raw = idx_defs.get(fname, [])
        if len(raw) > 1:
            return None, None
        if raw:
            dstart, brace, fend0 = raw[0]
            defs = [(dstart, brace)]
            fend = fend0
    if not defs:
        for m in re.finditer(re.escape(fname) + r"\s*\(", src):
            i = m.start()
            j = i
            depth = 0
            while j < len(src):
                c = src[j]
                if c == "(":
                    depth += 1
                elif c == ")":
                    depth -= 1
                elif c == ";" and depth == 0:
                    break
                elif c == "{" and depth == 0:
                    defs.append((i, j))
                    break
                j += 1
        if not defs:
            return None, None
        if len(defs) > 1:
            return None, None
        dstart, brace = defs[0]
        fend = None
    depth = 0
    j = brace
    while j < len(src):
        if src[j] == "{":
            depth += 1
        elif src[j] == "}":
            depth -= 1
            if depth == 0:
                break
        j += 1
    fend = j + 1
    func_text = src[dstart:fend]
    ns = None
    for m in re.finditer(r"namespace\s+f3m_" + va_hex.lower() + r"\s*\{", src):
        if m.start() < dstart:
            ns = m
    if ns is not None and (dstart - ns.start()) < 20000:
        bstart = ns.start()
        pos = bstart
        while True:
            prev_nl = src.rfind("\n", 0, pos - 1)
            prev_line = src[prev_nl + 1:pos].rstrip("\n")
            if prev_line.strip() == "":
                break
            if re.match(r"\s*(extern|//|/\*|\*|struct|class|union|typedef|__declspec)", prev_line) or prev_line.rstrip().endswith(";"):
                if "{" in prev_line or "}" in prev_line:
                    break
                pos = prev_nl + 1
            else:
                break
        bstart = pos
        depth = 0
        j = src.index("{", ns.start())
        while j < len(src):
            if src[j] == "{":
                depth += 1
            elif src[j] == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        bend = j + 1
        # the function definition may sit just after the namespace closes
        # (gap = whitespace, comments, and the signature's return type)
        if fend > bend:
            gap = src[bend:dstart]
            if len(gap) < 400 and not any(c in gap for c in ";{}"):
                bend = fend
        return src[bstart:bend], func_text
    # top-level: whole-file tolerant parse is handled by caller via marker
    return ("__WHOLE_FILE__", func_text)


_whole_info_cache = {}


def get_block_for_row(unit_rel, va_hex):
    block_text, _ = extract_block_from_text(load_unit(unit_rel), va_hex, unit_rel)
    if block_text is None:
        raise GenFail("canon function not found in unit")
    if block_text == "__WHOLE_FILE__":
        if unit_rel not in _whole_info_cache:
            try:
                _whole_info_cache[unit_rel] = decl.parse_block(load_unit(unit_rel))
            except Exception as e:  # noqa: BLE001 - negative cache: re-raise per row
                _whole_info_cache[unit_rel] = e
        info = _whole_info_cache[unit_rel]
        if isinstance(info, Exception):
            raise info
    else:
        info = decl.parse_block(block_text)
    fname = "FUN_" + va_hex.lower()
    if fname not in info.functions:
        for (owner, mname) in info.methods:
            if mname == fname:
                raise GenFail("target is a method %s::%s" % (owner, mname))
        raise GenFail("target not in parsed block")
    return info, fname


def transpile_row(unit_rel, va_hex, img):
    """Returns (rust_module_text, emitter) or raises GenFail/ParseError."""
    info, fname = get_block_for_row(unit_rel, va_hex)
    em = prepare_emitter(info, unit_rel, img)
    em.name_prefix = "g" + va_hex.lower()
    em.emit_target(fname)
    return "\n".join(em.emitted), em


# ---------------------------------------------------------------- S class
CA_CTOR_RE = re.compile(
    r"^(?:\w+::)?DAT_([0-9a-fA-F]+)\.(?:\w+::)?Setting::Setting\(\);"
    r"atexit\((?:\w+::)?FUN_([0-9a-fA-F]+)\);$")
F4_RE = re.compile(
    r"^DAT_([0-9a-fA-F]+)\.FUN_([0-9a-fA-F]+)\(&DAT_([0-9a-fA-F]+),"
    r"DAT_([0-9a-fA-F]+)\);atexit\(FUN_([0-9a-fA-F]+)\);$")


def body_text_of(info, fname):
    fn = info.functions[fname]
    return "".join(t.text for t in fn["body_toks"])


def try_s_template(unit_rel, va_hex, img):
    """Attempt S-class template generation. Returns (kind, params_dict) or
    raises GenFail with reason."""
    info, fname = get_block_for_row(unit_rel, va_hex)
    fn = info.functions[fname]
    if fn["ret"] != ("prim", "void") or fn["params"]:
        raise GenFail("not a void() initializer")
    body = body_text_of(info, fname)
    inner = body.strip()
    if not (inner.startswith("{") and inner.endswith("}")):
        raise GenFail("s body shape")
    inner = inner[1:-1].strip()
    inner = re.sub(r"^usingnamespace\w+;", "", inner)
    m = CA_RE_match(inner)
    if m:
        obj_va, cleanup_va = m
        # verify ctor shape in block: Setting ctor = ensure + Register(this)
        st = info.structs.get("Setting")
        if st is None or not st["ctors"]:
            raise GenFail("ca: Setting ctor not in block")
        ctor_body = "".join(t.text for t in st["ctors"][0]["body_toks"])
        if "FUN_00403080" not in ctor_body or "Register" not in ctor_body:
            raise GenFail("ca: ctor shape differs")
        vtbl = img.u32(obj_va)
        val = img.u32(obj_va + 4)
        nptr = img.u32(obj_va + 8)
        name = img.cstr(nptr)
        return ("ca", {"obj_va": obj_va, "cleanup_va": cleanup_va,
                       "vtbl": vtbl, "value_bits": val, "name": name})
    m = F4_RE.match(inner)
    if m:
        obj_va = int(m.group(1), 16)
        ctor_va = int(m.group(2), 16)
        name_va = int(m.group(3), 16)
        val_va = int(m.group(4), 16)
        cleanup_va = int(m.group(5), 16)
        name = img.cstr(name_va)
        val = img.u32(val_va)
        return ("f4", {"obj_va": obj_va, "ctor_va": ctor_va,
                       "name_va": name_va, "value_va": val_va,
                       "cleanup_va": cleanup_va, "value_bits": val,
                       "name": name})
    raise GenFail("s body pattern mismatch")


def CA_RE_match(inner):
    m = CA_CTOR_RE.match(inner)
    if m:
        return int(m.group(1), 16), int(m.group(2), 16)
    return None


def emit_s_rust(va_hex, kind, p):
    name_lit = emit.rust_str_literal(p["name"])
    if kind == "ca":
        return (
            "pub fn gen_init_%s(env: &mut SEnv) {\n"
            "    env.ensure_defaults();\n"
            "    let obj = SettingObject::new(%s, 0x%08x);\n"
            "    env.register_setting(obj);\n"
            "    env.atexit_register(AtexitTarget::SettingCleanupOf(%s));\n"
            "}\n" % (va_hex, name_lit, p["value_bits"], name_lit))
    return (
        "pub fn gen_init_%s(env: &mut SEnv) {\n"
        "    env.register_float_setting(%s, 0x%08x);\n"
        "    env.atexit_register(AtexitTarget::FloatCleanupOf(%s));\n"
        "}\n" % (va_hex, name_lit, p["value_bits"], name_lit))


# ---------------------------------------------------------------- adapters
def base_symbol(mangled):
    m = re.match(r"\?([^@]+)", mangled)
    return m.group(1) if m else mangled


def emit_adapter(va_hex, info, fname, em):
    """Emit the harness adapter for a transpiled row. Returns rust text.
    Raises GenFail if the signature cannot be driven by the case protocol."""
    fn = info.functions[fname]
    params = fn["params"]
    lines = []
    lines.append("pub fn run_%s(io: &mut Io, out: &mut String) {" % va_hex)
    lines.append("    let mut env = Env::new();")
    lines.append("    env.fixture = io.fixture.clone();")
    for gb in em.global_list:
        lines.append("    env.cells.push(io.sets.get(%s).cloned().unwrap_or_default());"
                     % emit.rust_str_literal(gb.canon_name))
    lines.append("    env.next_local = LOCAL_REGION;")
    arg_vars = []
    for i, (pty, _pn) in enumerate(params):
        v = "a%d" % i
        arg_vars.append(v)
        if pty[0] == "prim":
            rt = emit.RUST_TYPE[pty[1]]
            if pty == ("prim", "float"):
                lines.append("    let %s: f32 = f32::from_bits(io.args[%d].u);" % (v, i))
            elif pty == ("prim", "double"):
                lines.append("    let %s: f64 = f64::from_bits(io.args[%d].d);" % (v, i))
            elif pty == ("prim", "bool"):
                lines.append("    let %s: bool = io.args[%d].u != 0;" % (v, i))
            elif pty in (("prim", "unsigned short"), ("prim", "unsigned short int")):
                lines.append("    let %s: u16 = io.args[%d].u as u16;" % (v, i))
            else:
                lines.append("    let %s: %s = io.args[%d].i as %s;" % (v, rt, i, rt))
        elif pty[0] in ("ptr", "ref"):
            lines.append("    let %s: u32 = if io.args[%d].kind == \"null\" { PTR_NULL } else { io.args[%d].u };" % (v, i, i))
        elif pty[0] == "struct":
            lines.append("    let %s: u32 = io.args[%d].u;" % (v, i))
        else:
            raise GenFail("adapter: param type %r" % (pty,))
    rust_fn = em.functions[fname]
    call = "%s(&mut env%s)" % (rust_fn, "".join(", " + v for v in arg_vars))
    ret_ty = fn["ret"]
    if ret_ty is None or ret_ty == ("prim", "void"):
        lines.append("    %s;" % call)
        ret_fmt = "\"RET eax=00000000 edx=00000000\".to_string()"
    elif ret_ty == ("prim", "float"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000 f32={:08x}\", __r.to_bits(), __r.to_bits())"
    elif ret_ty == ("prim", "double"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax=00000000 edx=00000000 f64={:016x}\", __r.to_bits())"
    elif ret_ty == ("prim", "bool"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r as u32)"
    elif ret_ty == ("prim", "char"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r as u8 as u32)"
    elif ret_ty[0] == "prim":
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r as u32)"
    elif ret_ty[0] in ("ptr", "ref", "struct"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r)"
    else:
        raise GenFail("adapter: return type %r" % (ret_ty,))
    # out64 fields for out-params (double*/float*/int* written via fixture)
    out_parts = []
    for i, (pty, _pn) in enumerate(params):
        if pty[0] in ("ptr", "ref") and pty[1][0] == "prim":
            out_parts.append(
                "    __ret.push_str(&format!(\" out64={:016x}\", read_u64(&env.fixture, a%d as usize)));" % i)
    lines.append("    let mut __ret = %s;" % ret_fmt)
    lines.extend(out_parts)
    lines.append("    env.dematerialize_all();")
    lines.append("    io.fixture = env.fixture;")
    lines.append("    out.push_str(&__ret);")
    lines.append("    out.push('\\n');")
    lines.append("    for (i, (fmt, bits)) in env.prints.iter().enumerate() {")
    lines.append("        out.push_str(&format!(\"EV {} - PRINT key=PRINT value={:016x}\\n\", i, bits));")
    lines.append("        out.push_str(&format!(\"EVSTR {} {}\\n\", i, fmt));")
    lines.append("    }")
    lines.append("}")
    return "\n".join(lines) + "\n"


# ------------------------------------------------------- method targets
import defindex  # noqa: E402
import demangle  # noqa: E402

_defindex_cache = {}


def _unit_def_index(unit_rel):
    if unit_rel not in _defindex_cache:
        _defindex_cache[unit_rel] = defindex.unit_def_index(load_unit(unit_rel))
    return _defindex_cache[unit_rel]


_augmenting_units = set()


def _whole_info(unit_rel):
    if unit_rel not in _whole_info_cache:
        try:
            info = decl.parse_block(load_unit(unit_rel))
            _supplement_from_namespaces(info, load_unit(unit_rel))
            _supplement_from_companion(info, unit_rel)
            _whole_info_cache[unit_rel] = info
        except Exception as e:  # noqa: BLE001 - negative cache
            _whole_info_cache[unit_rel] = e
    info = _whole_info_cache[unit_rel]
    if isinstance(info, Exception):
        raise info
    # Struct augmentation (canon-tree consensus for layouts the unit
    # parse left unresolved) used to run only for the primary unit
    # via prepare_emitter, so a transitive callee's home unit kept
    # its unresolved stubs and member access in its bodies failed.
    # Run it for every whole info, once per unit (augment_structs
    # itself consults _whole_info; the guard keeps that re-entrant
    # call from recursing).
    if unit_rel not in _augmented_units \
            and unit_rel not in _augmenting_units:
        _augmenting_units.add(unit_rel)
        try:
            augment_structs(info, unit_rel)
        except Exception:  # noqa: BLE001 - augmentation is best-effort
            pass
        finally:
            _augmenting_units.discard(unit_rel)
    return info


_header_info_cache = {}


def _header_info(rel):
    if rel not in _header_info_cache:
        try:
            _header_info_cache[rel] = decl.parse_block(load_unit(rel))
        except Exception:  # noqa: BLE001 - a bad header must not sink a unit
            _header_info_cache[rel] = None
    return _header_info_cache[rel]


def _supplement_from_companion(info, unit_rel):
    """Many canon units ship a companion `<unit>_decls.h` header with
    the class declarations the .cpp text itself only references (the
    original build included it; the flat unit parse never sees it, so
    types like NiBSplineBasis_float_3_ are unknown in the unit and
    declarations using them misparse as expressions).  Parse the
    header and fill gaps only: entries the unit itself defines
    (bodied functions/methods, resolved structs) always win, so this
    can only recover losses, never replace a definition.  The same
    gap-fill applies to the headers the unit names in its own
    `#include "..."` lines (e.g. nipoint3.cpp includes
    nipoint3_stream.h, which carries the real NiStream data layout
    the .cpp's methods-only NiStream block lacks)."""
    if not unit_rel.endswith(".cpp"):
        return
    cands = []
    decls_h = unit_rel[:-4] + "_decls.h"
    if os.path.exists(os.path.join(CANON_ROOT, decls_h)):
        cands.append(decls_h)
    base = os.path.dirname(unit_rel)
    for m in re.finditer(r'#\s*include\s*"([^"]+)"', load_unit(unit_rel)):
        rel = os.path.normpath(os.path.join(base, m.group(1))) \
            if base else m.group(1)
        if rel not in cands and rel != unit_rel \
                and os.path.exists(os.path.join(CANON_ROOT, rel)):
            cands.append(rel)
    for cand in cands:
        hinfo = _header_info(cand)
        if hinfo is not None:
            _gap_fill_from_header(info, hinfo)


def _gap_fill_from_header(info, hinfo):
    for name, st in hinfo.structs.items():
        cur = info.structs.get(name)
        if cur is None or (isinstance(cur, dict)
                           and not st.get("unresolved")
                           and (cur.get("unresolved")
                                or (not cur["fields"] and st["fields"]))):
            # an unresolved entry, or a methods-only block carrying
            # no data layout at all, yields to the header's layout
            info.structs[name] = st
    for table in ("methods", "functions"):
        dst = getattr(info, table)
        for k, e in getattr(hinfo, table).items():
            cur = dst.get(k)
            if cur is None or (cur.get("body_toks") is None
                               and e.get("body_toks") is not None):
                dst[k] = e
    for k, v in hinfo.typedefs.items():
        info.typedefs.setdefault(k, v)
    for k, v in hinfo.globals.items():
        info.globals.setdefault(k, v)


def _supplement_from_namespaces(info, text):
    """The flat whole-file parse occasionally loses a definition when
    an earlier item's braces unbalance the top-level splitter (the
    entry then never registers). Re-parse each namespace block on its
    own and fill in method/function entries that are missing or
    body-less in the flat parse. Existing bodied entries always win,
    so this can only recover losses, never replace a definition."""
    for m in re.finditer(r"namespace\s+[A-Za-z_]\w*\s*\{", text):
        i = m.end() - 1
        depth = 0
        j = i
        while j < len(text):
            c = text[j]
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        if depth != 0:
            continue
        try:
            sub = decl.parse_block(text[m.start():j + 1])
        except Exception:
            continue
        for k, v in sub.methods.items():
            cur = info.methods.get(k)
            if v["body_toks"] is not None \
                    and (cur is None or cur["body_toks"] is None):
                info.methods[k] = v
        for k, v in sub.functions.items():
            cur = info.functions.get(k)
            if v["body_toks"] is not None \
                    and (cur is None or cur["body_toks"] is None):
                info.functions[k] = v


# ------------------------------------------------- struct resolution (c)
_struct_index_cache = None


def struct_index():
    """Canon-tree-wide index of struct/class definitions:
    name -> {body_hash: [unit_rel, definition_text, template_params]}.
    template_params is the raw parameter list of an immediately
    preceding `template <...>` prefix, or None. Built once and cached
    under out/struct_index2.json."""
    global _struct_index_cache
    if _struct_index_cache is not None:
        return _struct_index_cache
    path = os.path.join(OUT_DIR, "struct_index2.json")
    if os.path.exists(path):
        with open(path) as f:
            _struct_index_cache = json.load(f)
        return _struct_index_cache
    idx = {}
    pat = re.compile(r"(?:struct|class)\s+([A-Za-z_]\w*)\s*(?::[^{;]*)?\{")
    tpat = re.compile(r"template\s*<([^>]*)>\s*$")
    for dirpath, _dirs, files in os.walk(CANON_ROOT):
        for fn in files:
            if not fn.endswith(".cpp"):
                continue
            full = os.path.join(dirpath, fn)
            rel = os.path.relpath(full, CANON_ROOT)
            text = open(full, encoding="utf-8", errors="replace").read()
            for m in pat.finditer(text):
                i = m.end() - 1
                depth = 0
                j = i
                while j < len(text):
                    c = text[j]
                    if c == "{":
                        depth += 1
                    elif c == "}":
                        depth -= 1
                        if depth == 0:
                            break
                    j += 1
                if depth != 0:
                    continue
                body = text[m.start():j + 1]
                norm = re.sub(r"\s+", " ", body)
                h = hashlib.sha1(norm.encode()).hexdigest()[:12]
                tm = tpat.search(text[max(0, m.start() - 200):m.start()])
                idx.setdefault(m.group(1), {})[h] = [
                    rel, body, tm.group(1) if tm else None]
    os.makedirs(OUT_DIR, exist_ok=True)
    with open(path, "w") as f:
        json.dump(idx, f)
    _struct_index_cache = idx
    return idx


_consensus_cache = {}


def _layout_sig(st):
    return (st["size"], st["align"], tuple(sorted(
        (repr(f), repr(st["fields"][f]), st["offsets"][f])
        for f in st["fields"])))


def struct_consensus(name, seed):
    """Resolve a struct name from all its canon-tree definitions:
    parse every distinct definition (with the caller's resolved
    structs as layout seed) and accept the layout only when every
    definition that lays out agrees on it. Method tables are taken
    from the agreeing definition with the most methods. Single-type-
    parameter templates are laid out with the parameter seeded as a
    dummy one-pointer struct (the parameter only ever appears behind
    pointers in layout-relevant positions for these classes); a name
    whose definitions disagree on layout is never guessed."""
    key = (name, tuple(sorted(seed.keys())))
    if key in _consensus_cache:
        return _consensus_cache[key]
    result = None
    cands = struct_index().get(name, {})
    groups = {}
    for _h, (_unit, text, tparams) in cands.items():
        prefix = ""
        if tparams is not None:
            parts = [p.strip() for p in tparams.split(",")]
            pnames = []
            ok = True
            for p in parts:
                mm = re.match(r"(?:class|typename)\s+([A-Za-z_]\w*)$", p)
                if not mm:
                    ok = False
                    break
                pnames.append(mm.group(1))
            if not ok or len(pnames) != 1:
                continue
            prefix = "struct %s { void* _dummy; };\n" % pnames[0]
        try:
            sub = decl.parse_block(prefix + text, seed_structs=seed)
        except Exception:
            continue
        st = sub.structs.get(name)
        if st is None or st.get("unresolved"):
            continue
        if not st["fields"]:
            # a definition with no fields at all is a declaration-only
            # view (the decompiler routinely re-declares a class with
            # only the methods a unit calls); it carries no layout
            # information and must not win consensus over -- or worse,
            # replace a stub ahead of -- a field-carrying definition.
            continue
        groups.setdefault(_layout_sig(st), []).append(st)
    if len(groups) == 1:
        members = next(iter(groups.values()))
        result = max(members,
                     key=lambda st: len(st["methods"]) + len(st["ctors"]))
    elif groups:
        result = _consensus_superset(groups, seed)
    _consensus_cache[key] = result
    return result


def _field_spans(st, seed):
    """[(offset, size)] of a layout's fields, or None when some field's
    size cannot be determined in the seed context."""
    spans = []
    for f, t in st["fields"].items():
        try:
            sz, _a = decl.type_size_align(t, seed)
        except Exception:
            return None
        spans.append((st["offsets"][f], sz))
    return spans


def _layout_byte_compatible(partial, full, seed):
    """True when `partial` can be a partial view of `full`: no field of
    partial partially overlaps a field of full, no field extends past
    full's size, and a field starting at the same offset as a full
    field has the same size.  (Decompiled units routinely declare only
    the fields they touch; a partial declaration is consistent with
    the complete one when their byte layouts do not contradict.)"""
    if partial["size"] > full["size"]:
        return False
    pspans = _field_spans(partial, seed)
    fspans = _field_spans(full, seed)
    if pspans is None or fspans is None:
        return False
    for po, psz in pspans:
        if po + psz > full["size"]:
            return False
        for fo, fsz in fspans:
            if po == fo:
                if psz != fsz:
                    return False
            elif po < fo + fsz and fo < po + psz:
                return False  # partial overlap: contradiction
    return True


def _consensus_superset(groups, seed):
    """Accept a multi-group name only when one layout group is the
    unique largest and every other group is a byte-compatible partial
    view of it.  Anything else keeps the never-guess rule."""
    reps = []
    for members in groups.values():
        reps.append(max(members,
                        key=lambda st: len(st["methods"])
                        + len(st["ctors"])))
    max_size = max(st["size"] for st in reps)
    tops = [st for st in reps if st["size"] == max_size]
    if len(tops) != 1:
        return None
    top = tops[0]
    for st in reps:
        if st is top:
            continue
        if not _layout_byte_compatible(st, top, seed):
            return None
    return top


_augmented_units = set()
_extra_names_cache = {}
_snippet_cache = {}
_unit_snippet_cache = {}


def _extra_names(unit_rel):
    if unit_rel not in _extra_names_cache:
        idx = struct_index()
        words = set(re.findall(r"[A-Za-z_]\w*", load_unit(unit_rel)))
        _extra_names_cache[unit_rel] = [nm for nm in words if nm in idx]
    return _extra_names_cache[unit_rel]


def _unit_snippet_structs(unit_rel):
    """Per-unit one-time resolution pass: for every struct the unit's
    whole-file parse left unresolved (plus every index-known name the
    unit mentions), take the canon-tree layout consensus, seeded with
    the unit's resolved layouts (consensus results chain into the
    seed). Returns {name: layout}."""
    if unit_rel in _unit_snippet_cache:
        return _unit_snippet_cache[unit_rel]
    result = {}
    try:
        winfo = _whole_info(unit_rel)
    except Exception:
        winfo = None
    if winfo is not None:
        seed = {nm: st for nm, st in winfo.structs.items()
                if not st.get("unresolved")}
        names = [nm for nm, st in winfo.structs.items()
                 if st.get("unresolved")]
        names += [nm for nm in _extra_names(unit_rel)
                  if nm not in winfo.structs]
        for nm in names:
            st = struct_consensus(nm, dict(seed))
            if st is not None:
                result[nm] = st
                seed[nm] = st
    _unit_snippet_cache[unit_rel] = result
    return result


def augment_structs(info, unit_rel):
    """Resolve structs the block parse left unresolved (or never saw):
    (1) the same unit file's other blocks, (2) the per-unit consensus
    pass, (3) direct per-name layout consensus over the canon tree.
    A name whose definitions disagree on layout is never guessed."""
    if winfo_is_cached(info, unit_rel) and unit_rel in _augmented_units:
        return
    for _round in range(3):
        changed = False
        try:
            winfo = _whole_info(unit_rel)
        except Exception:
            winfo = None
        if winfo is not None and winfo is not info:
            for nm, st in winfo.structs.items():
                cur = info.structs.get(nm)
                if (cur is None or cur.get("unresolved")) \
                        and not st.get("unresolved"):
                    info.structs[nm] = st
                    changed = True
        for nm, st in _unit_snippet_structs(unit_rel).items():
            cur = info.structs.get(nm)
            if cur is None or cur.get("unresolved"):
                info.structs[nm] = st
                changed = True
        wanted = [nm for nm, st in info.structs.items()
                  if st.get("unresolved")]
        extra = []
        if winfo_is_cached(info, unit_rel):
            extra = [nm for nm in _extra_names(unit_rel)
                     if nm not in info.structs]
        if wanted or extra:
            seed = {nm: st for nm, st in info.structs.items()
                    if not st.get("unresolved")}
            for nm in wanted + extra:
                st = struct_consensus(nm, seed)
                if st is not None:
                    info.structs[nm] = st
                    seed[nm] = st
                    changed = True
        if not changed:
            break
    if winfo_is_cached(info, unit_rel):
        _augmented_units.add(unit_rel)


def winfo_is_cached(info, unit_rel):
    return _whole_info_cache.get(unit_rel) is info


# --------------------------------------- cross-unit calls / fallbacks
def make_extern_resolver():
    def resolve(name):
        va = name[4:].lower()
        units = []
        unit_rel, _sym = defindex.units_index().get(va, (None, ""))
        if unit_rel is not None:
            units.append(unit_rel)
        for u in _xindex_units_for_va(va):
            if u not in units:
                units.append(u)
        if not units:
            raise GenFail("unmodeled call %s (extern: unit unknown)" % name)
        found = []
        seen = set()
        for unit in units:
            try:
                info2 = _whole_info(unit)
            except Exception:
                continue
            e = info2.functions.get(name)
            if e is None:
                # the defining unit may only carry the definition as a
                # static method (the decompiler's per-unit class renames
                # make the same VA appear under a class there while the
                # caller treats it as a free function). A static method
                # has no `this`, so it can be generated as a free
                # function.
                statics = [m for (o, mn), m in info2.methods.items()
                           if mn == name and m["body_toks"] is not None
                           and m.get("static")]
                if len(statics) == 1:
                    info2.functions[name] = statics[0]
                    e = statics[0]
            if e is None or e["body_toks"] is None:
                continue
            key = (tuple(p[0] for p in e["params"]), e["ret"],
                   " ".join(t.text for t in e["body_toks"]))
            if key in seen:
                continue
            seen.add(key)
            found.append((info2, e))
        if len(found) == 1:
            return found[0]
        if found:
            raise GenFail("unmodeled call %s (extern: ambiguous)" % name)
        if unit_rel is None:
            raise GenFail("unmodeled call %s (extern: not a free function)"
                          % name)
        info2 = _whole_info(unit_rel)
        e = info2.functions.get(name)
        if e is None:
            raise GenFail("unmodeled call %s (extern: not a free function)"
                          % name)
        raise GenFail("unmodeled call %s (extern: declaration only)"
                      % name)
    return resolve


def prepare_emitter(info, unit_rel, img):
    """Augment structs, then create an Emitter wired with the cross-unit
    resolver and whole-file fallback globals."""
    global _resolver_home_unit
    _resolver_home_unit = unit_rel
    augment_structs(info, unit_rel)
    em = Emitter(info, img=img)
    em.extern_resolver = make_extern_resolver()
    em.method_resolver = make_method_resolver()
    em.method_candidates = make_method_candidates()
    em.named_resolver = make_named_resolver()
    em.va_target = make_va_target()
    em.td_class = make_td_class(img)
    em.call_edges = call_graph()
    em.symbol_vas = make_symbol_va()
    em.method_index = method_symbol_index()
    em.vtable_va_lookup = make_vtable_va_lookup()
    em.census = vtable_census()
    try:
        winfo = _whole_info(unit_rel)
    except Exception:
        winfo = None
    if winfo is not None:
        em.home_info = winfo
    if winfo is not None and winfo is not info:
        em.fallback_globals = {
            n: (g[0], g[1]) for n, g in winfo.globals.items()
            if n not in info.globals}
    return em


_method_symbol_index = None


def method_symbol_index():
    """(kind, owner, name) -> [(va, unit)] from the units index's
    mangled symbols, demangled lightly. Built once."""
    global _method_symbol_index
    if _method_symbol_index is not None:
        return _method_symbol_index
    idx = {}
    for va, (unit, sym) in defindex.units_index().items():
        dem = demangle.demangle_lite(sym)
        if dem is None or dem["kind"] not in ("method", "ctor", "dtor"):
            continue
        if not dem["scopes"]:
            continue
        owner = dem["scopes"][0]
        name = dem["name"]
        if dem["kind"] == "dtor":
            name = "~" + owner
        elif dem["kind"] == "ctor":
            name = owner
        idx.setdefault((dem["kind"], owner, name), []).append((va, unit))
    _method_symbol_index = idx
    return idx


_xindex = None
_xindex_name_only = None
_resolver_home_unit = None


def _order_units(units):
    """Order candidate units by proximity to the target's unit (same
    directory first, then same subtree).  Cross-unit name searches
    probe whole-unit parses, so order decides how soon the likely
    definition is reached under the probe cap."""
    home = _resolver_home_unit
    if not home:
        return list(units)
    hdir = home.rsplit("/", 1)[0] if "/" in home else ""
    hsub = "/".join(home.split("/")[:3])

    def keyf(u):
        if u == home:
            return (0, u)
        udir = u.rsplit("/", 1)[0] if "/" in u else ""
        if udir == hdir:
            return (1, u)
        if "/".join(u.split("/")[:3]) == hsub:
            return (2, u)
        return (3, u)

    return sorted(units, key=keyf)


_PROBE_CAP = 32


def xindex():
    """gen8 cross-unit definition index (out/xindex.json, built from
    units.json + @fnv scan + gen4's global definition index): {"va":
    {va: [units]}, "name": {"Owner::Name": [units]}}.  Used only as a
    candidate hint -- every candidate is verified against the parsed
    definition itself before use.  Returns None when unavailable."""
    global _xindex, _xindex_name_only
    if _xindex is not None:
        return _xindex
    path = os.path.join(GEN_DIR, "out", "xindex.json")
    try:
        _xindex = json.load(open(path))
    except Exception:
        _xindex = {"va": {}, "name": {}}
    name_only = {}
    for key, units in _xindex.get("name", {}).items():
        if "::" not in key:
            continue
        owner, nm = key.rsplit("::", 1)
        for u in units:
            name_only.setdefault(nm, []).append((owner, u))
    _xindex_name_only = name_only
    return _xindex


def _xindex_units_for_va(va_hex):
    xi = xindex()
    return list(xi.get("va", {}).get(va_hex.lower(), []))


def _xindex_name_candidates(name):
    xindex()
    return list(_xindex_name_only.get(name, []))


def _bodied_matches(units, owner_names, name, param_types):
    """All (info, entry, owner) with a bodied definition of `name`
    across the candidate units, probing each candidate owner spelling.
    Duplicates of the same function (identical signature and body
    token text, e.g. a definition repeated across merged-block files)
    collapse to one."""
    probe = Emitter.__new__(Emitter)
    out = []
    seen = set()
    for unit in units:
        try:
            info2 = _whole_info(unit)
        except Exception:
            continue
        probe.info = info2
        for ow in owner_names:
            e, owner2, _v = probe._find_method(ow, name)
            if e is None or e["body_toks"] is None:
                continue
            if param_types is not None \
                    and [p[0] for p in e["params"]] != list(param_types):
                continue
            key = (tuple(p[0] for p in e["params"]), e["ret"],
                   " ".join(t.text for t in e["body_toks"]))
            if key in seen:
                continue
            seen.add(key)
            out.append((info2, e, owner2))
    return out


def make_method_candidates():
    """All verified (bodied, parameter-matching) definitions of a
    method name across the canon, as (info, entry, owner, va|None)
    with identical duplicates collapsed.  Unlike make_method_resolver
    this does not require uniqueness: the emitter uses it to
    disambiguate with call-site evidence (the binary call graph and
    the static type's hierarchy)."""
    def collect(owner, name, param_types):
        kind = "ctor" if name == owner else \
            ("dtor" if name == "~" + (owner or "") else "method")
        out = []
        seen = set()

        def add(info2, e, owner2, va):
            if e is None or e["body_toks"] is None:
                return
            if param_types is not None \
                    and [p[0] for p in e["params"]] != list(param_types):
                return
            key = (tuple(p[0] for p in e["params"]), e["ret"],
                   " ".join(t.text for t in e["body_toks"]))
            if key in seen:
                return
            seen.add(key)
            out.append((info2, e, owner2, va))

        probe = Emitter.__new__(Emitter)
        for va, unit in method_symbol_index().get((kind, owner, name), []):
            try:
                info2 = _whole_info(unit)
            except Exception:
                continue
            probe.info = info2
            e, owner2, _v = probe._find_method(owner, name)
            add(info2, e, owner2, int(va, 16) if va else None)
        cand_units = []
        cand_owners = {}
        for ow, u in _xindex_name_candidates(name):
            if u not in cand_owners:
                cand_owners[u] = []
                cand_units.append(u)
            if ow and ow not in cand_owners[u]:
                cand_owners[u].append(ow)
        for unit in _order_units(cand_units)[:_PROBE_CAP]:
            try:
                info2 = _whole_info(unit)
            except Exception:
                continue
            probe.info = info2
            for ow in cand_owners[unit] + [owner]:
                e, owner2, _v = probe._find_method(ow, name)
                add(info2, e, owner2, None)
        return out
    return collect


def make_method_resolver():
    def resolve(owner, name, param_types):
        # decompiler-named methods carry their own VA in the name
        m = re.fullmatch(r"FUN_([0-9a-fA-F]{8})", name or "")
        if m:
            va_hex = m.group(1).lower()
            units = []
            unit_rel, _sym = defindex.units_index().get(
                va_hex, (None, ""))
            if unit_rel is not None:
                units.append(unit_rel)
            for u in _xindex_units_for_va(va_hex):
                if u not in units:
                    units.append(u)
            probe = Emitter.__new__(Emitter)
            for unit in units:
                try:
                    info2 = _whole_info(unit)
                except Exception:
                    continue
                probe.info = info2
                e, owner2, _v = probe._find_method(owner, name)
                if e is not None and e["body_toks"] is not None \
                        and (param_types is None
                             or [p[0] for p in e["params"]]
                             == list(param_types)):
                    return info2, e, owner2
            # the VA identifies the function uniquely; the owner class
            # name is a per-unit decompiler rename, so fall back to any
            # bodied definition of this name in a candidate unit whose
            # parameter types match (identical duplicates collapse;
            # distinct bodies stay a failure -- never guessed)
            matches = []
            seen = set()
            for unit in units:
                try:
                    info2 = _whole_info(unit)
                except Exception:
                    continue
                for (o, mn), e in info2.methods.items():
                    if mn != name or e["body_toks"] is None:
                        continue
                    if param_types is not None \
                            and [p[0] for p in e["params"]] \
                            != list(param_types):
                        continue
                    key = (tuple(p[0] for p in e["params"]), e["ret"],
                           " ".join(t.text for t in e["body_toks"]))
                    if key in seen:
                        continue
                    seen.add(key)
                    matches.append((info2, e, o))
            if len(matches) == 1:
                return matches[0]
            if not matches and param_types is not None:
                # Second tier: caller-side declarations of the same
                # function routinely disagree with the definition's
                # signature in type spelling (int vs unsigned int, a
                # pointer parameter declared as an integer).  The VA
                # in the name is the identity, so accept the unique
                # bodied definition whose parameter COUNT matches the
                # call site; its own signature is authoritative.
                matches = []
                seen = set()
                for unit in units:
                    try:
                        info2 = _whole_info(unit)
                    except Exception:
                        continue
                    for (o, mn), e in info2.methods.items():
                        if mn != name or e["body_toks"] is None:
                            continue
                        if len(e["params"]) != len(param_types):
                            continue
                        key = (tuple(p[0] for p in e["params"]), e["ret"],
                               " ".join(t.text for t in e["body_toks"]))
                        if key in seen:
                            continue
                        seen.add(key)
                        matches.append((info2, e, o))
                if len(matches) == 1:
                    return matches[0]
            # Third tier: the definition may be spelled as a
            # __fastcall free function with an explicit this pointer
            # and an EDX dummy (the decompiler's thiscall recovery),
            # e.g. FUN_00a6cc80(TCEq* pThis, int edx, NiObject*).
            # The VA in the name is the identity.  The shape is
            # verified strictly: fastcall convention recorded on the
            # definition, first parameter a pointer to a struct (the
            # this), second an integer dummy, the remaining parameter
            # count equal to the call's, and the dummy never read in
            # the body (its value is undefined at the call site, so a
            # body that reads it is not bridged).  The body is
            # re-spelled as a method body by renaming the this
            # parameter to `this`; identical duplicates collapse and
            # distinct bodies stay a failure.
            bridged = []
            for unit in units:
                try:
                    info2 = _whole_info(unit)
                except Exception:
                    continue
                fe = info2.functions.get(name)
                if fe is None or fe["body_toks"] is None:
                    continue
                if fe.get("cc") != "__fastcall":
                    continue
                fp = fe["params"]
                if len(fp) < 2:
                    continue
                if param_types is not None \
                        and len(fp) != len(param_types) + 2:
                    continue
                if fp[0][0][0] not in ("ptr", "ref") \
                        or fp[0][0][1][0] != "struct":
                    continue
                if fp[1][0][0] != "prim" or "int" not in fp[1][0][1]:
                    continue
                dummy_name = fp[1][1]
                if dummy_name is not None and any(
                        t.text == dummy_name for t in fe["body_toks"]):
                    continue
                this_name = fp[0][1]
                owner2 = fp[0][0][1][1]
                if this_name is not None:
                    import cpp as _cpp
                    new_toks = [
                        _cpp.Tok(t.kind, "this")
                        if t.kind == "id" and t.text == this_name else t
                        for t in fe["body_toks"]]
                else:
                    new_toks = fe["body_toks"]
                e2 = dict(fe)
                e2["params"] = list(fp[2:])
                e2["body_toks"] = new_toks
                e2["static"] = False
                e2["init"] = None
                bridged.append((info2, e2, owner2))
            seen = set()
            uniq = []
            for info2, e2, owner2 in bridged:
                key = (tuple(p[0] for p in e2["params"]), e2["ret"],
                       " ".join(t.text for t in e2["body_toks"]))
                if key in seen:
                    continue
                seen.add(key)
                uniq.append((info2, e2, owner2))
            if len(uniq) == 1:
                return uniq[0]
            raise GenFail("method declaration only: %s::%s" % (owner, name))
        kind = "ctor" if name == owner else \
            ("dtor" if name == "~" + owner else "method")
        cands = method_symbol_index().get((kind, owner, name), [])
        matches = []
        probe = Emitter.__new__(Emitter)
        for _va, unit in cands:
            try:
                info2 = _whole_info(unit)
            except Exception:
                continue
            probe.info = info2
            e, owner2, _v = probe._find_method(owner, name)
            if e is None or e["body_toks"] is None:
                continue
            if param_types is not None \
                    and [p[0] for p in e["params"]] != list(param_types):
                continue
            matches.append((info2, e, owner2))
        if len(matches) == 1:
            return matches[0]
        if matches:
            raise GenFail("extern method ambiguous %s::%s (%d candidates)"
                          % (owner, name, len(matches)))
        # The units-index symbol table misses a measurable share of
        # definitions (and the caller's owner spelling may be a
        # per-unit rename): fall back to the cross-unit definition
        # index's name sites, probing each candidate under its own
        # owner spelling.  Only a unique verified definition (bodied,
        # parameter types equal, duplicates identical) is accepted.
        cand_units = []
        cand_owners = {}
        for ow, u in _xindex_name_candidates(name):
            if u not in cand_owners:
                cand_owners[u] = []
                cand_units.append(u)
            if ow and ow not in cand_owners[u]:
                cand_owners[u].append(ow)
        extra = []
        seen = set()
        for unit in _order_units(cand_units)[:_PROBE_CAP]:
            try:
                info2 = _whole_info(unit)
            except Exception:
                continue
            probe.info = info2
            for ow in cand_owners[unit] + [owner]:
                e, owner2, _v = probe._find_method(ow, name)
                if e is None or e["body_toks"] is None:
                    continue
                if param_types is not None \
                        and [p[0] for p in e["params"]] \
                        != list(param_types):
                    continue
                key = (tuple(p[0] for p in e["params"]), e["ret"],
                       " ".join(t.text for t in e["body_toks"]))
                if key in seen:
                    continue
                seen.add(key)
                extra.append((info2, e, owner2))
        if len(extra) == 1:
            return extra[0]
        if extra:
            raise GenFail("extern method ambiguous %s::%s (%d candidates)"
                          % (owner, name, len(extra)))
        # Final tier: caller-side type spellings disagree with the
        # definition's under per-unit owner renames (the same class
        # spelled NiObject in one unit and A5d470Object in another),
        # so type equality can fail for the true definition.  Accept
        # the canon-wide unique bodied definition of this name whose
        # parameter count equals the call's (identical duplicates
        # collapse; a name with several distinct definitions stays
        # a failure -- never guessed).
        if param_types is not None:
            by_count = []
            seen = set()
            for unit in _order_units(cand_units)[:_PROBE_CAP]:
                try:
                    info2 = _whole_info(unit)
                except Exception:
                    continue
                probe.info = info2
                for ow in cand_owners[unit] + [owner]:
                    e, owner2, _v = probe._find_method(ow, name)
                    if e is None or e["body_toks"] is None:
                        continue
                    if len(e["params"]) != len(param_types):
                        continue
                    key = (tuple(p[0] for p in e["params"]), e["ret"],
                           " ".join(t.text for t in e["body_toks"]))
                    if key in seen:
                        continue
                    seen.add(key)
                    by_count.append((info2, e, owner2))
            if len(by_count) == 1:
                return by_count[0]
        raise GenFail("method declaration only: %s::%s" % (owner, name))
    return resolve


# ------------------------- gen5: named calls / vtables / call graph
_free_name_index = None


def free_name_index():
    """Simple name -> [(va, unit, owner|None)] for free functions from
    the units index's symbols (MSVC-mangled via demangle_lite, plain C
    names matched literally).  Built once."""
    global _free_name_index
    if _free_name_index is not None:
        return _free_name_index
    idx = {}
    for va, (unit, sym) in defindex.units_index().items():
        dem = demangle.demangle_lite(sym)
        if dem is not None:
            if dem["kind"] != "free":
                continue
            owner = dem["scopes"][0] if dem["scopes"] else None
            idx.setdefault(dem["name"], []).append((va, unit, owner))
        elif sym and not sym.startswith("?"):
            idx.setdefault(sym.lstrip("_"), []).append((va, unit, None))
    _free_name_index = idx
    return idx


def make_named_resolver():
    """Resolve a called free-function NAME (not in FUN_ form) to a
    bodied definition in another unit.  Candidates must agree on the
    parameter types when those are known; ambiguity is a failure,
    never a guess.  Returns (info2, entry, owner|None)."""
    cache = {}

    def resolve(name, param_types):
        if name in cache:
            hit = cache[name]
            if hit is None:
                raise GenFail("unmodeled call %s (named: no definition)"
                              % name)
            return hit
        out = []
        seen = set()
        for _va, unit, owner in free_name_index().get(name, []):
            try:
                info2 = _whole_info(unit)
            except Exception:
                continue
            e = info2.functions.get(name)
            o2 = None
            if e is None and owner is not None:
                e = info2.methods.get((owner, name))
                if e is not None:
                    o2 = owner
            if e is None or e["body_toks"] is None:
                continue
            if param_types is not None and \
                    [p[0] for p in e["params"]] != list(param_types):
                continue
            key = (unit, o2, tuple(p[0] for p in e["params"]), e["ret"])
            if key in seen:
                continue
            seen.add(key)
            out.append((info2, e, o2))
        if len(out) != 1:
            cache[name] = None
            raise GenFail("unmodeled call %s (named: %s)"
                          % (name, "no definition" if not out
                             else "ambiguous"))
        cache[name] = out[0]
        return out[0]

    return resolve


_vtable_census = None


def vtable_census():
    """RTTI vtable census extracted from the original binary by the
    wiring lane (wiring/analysis/vtables.json): entries {va, type,
    col_offset, slots}.  Returns (by_type, by_va): by_type maps a
    demangled class name to its vtable entries, by_va maps a vtable
    VA to its entry (slots as ints)."""
    global _vtable_census
    if _vtable_census is not None:
        return _vtable_census
    import json as _json
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                        "..", "wiring", "analysis", "vtables.json")
    by_type = {}
    by_va = {}
    try:
        raw = _json.load(open(path))
    except Exception:
        raw = []
    for e in raw:
        va = int(e["va"], 16)
        m = re.match(r"\.\?AV(.+)@@$", e["type"])
        cname = m.group(1) if m else e["type"]
        ent = {"va": va, "col": int(e["col_offset"]),
               "slots": [int(s, 16) for s in e["slots"]], "type": cname}
        by_va[va] = ent
        by_type.setdefault(cname, []).append(ent)
    _vtable_census = (by_type, by_va)
    return _vtable_census


_call_graph = None


def call_graph():
    """caller VA -> set of direct callee VAs, from the wiring lane's
    union call graph extracted from the original binary
    (wiring/data/canon_edges_union.tsv)."""
    global _call_graph
    if _call_graph is not None:
        return _call_graph
    g = {}
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                        "..", "wiring", "data", "canon_edges_union.tsv")
    try:
        for line in open(path):
            parts = line.rstrip("\n").split("\t")
            if len(parts) < 2 or parts[0] == "caller":
                continue
            try:
                c, d = int(parts[0], 16), int(parts[1], 16)
            except ValueError:
                continue
            g.setdefault(c, set()).add(d)
    except Exception:
        pass
    _call_graph = g
    return g


def make_va_target():
    def lookup(va):
        unit_rel, sym = defindex.units_index().get(
            "%08x" % va, (None, ""))
        if unit_rel is None:
            return None
        dem = demangle.demangle_lite(sym)
        if dem is None:
            return (None, (sym or "").lstrip("_"), "free", unit_rel)
        kind = dem["kind"]
        owner = dem["scopes"][0] if dem["scopes"] else None
        name = dem["name"]
        if kind == "dtor":
            name = "~" + owner
        elif kind == "ctor":
            name = owner
        return (owner, name, kind, unit_rel)

    return lookup


def make_td_class(img):
    def lookup(td_va):
        try:
            s = img.cstr(td_va + 8)
        except Exception:
            return None
        m = re.match(r"\.\?A[VU](.+)@@$", s or "")
        return m.group(1) if m else None

    return lookup


def make_symbol_va():
    idx = method_symbol_index()

    def lookup(owner, name):
        for kind in ("method", "ctor", "dtor"):
            hits = idx.get((kind, owner, name))
            if hits:
                return hits
        return []

    return lookup


def make_vtable_va_lookup():
    """Class name -> vtable VA, from ctor/dtor bodies in ANY unit:
    MSVC ctors and dtors store the class's own vtable pointer, and
    the decompiled bodies write it as '&DAT_<va>'; that VA keys the
    RTTI census.  Cached per class."""
    cache = {}
    _by_type, by_va = vtable_census()

    def scan_toks(toks):
        for t in toks:
            if t.kind == "id":
                m = re.fullmatch(r"DAT_([0-9a-fA-F]{8})", t.text)
                if m and int(m.group(1), 16) in by_va:
                    return int(m.group(1), 16)
        return None

    def lookup(cname):
        if cname in cache:
            return cache[cname]
        va = None
        idx = method_symbol_index()
        units = []
        for kind in ("ctor", "dtor"):
            nm = cname if kind == "ctor" else "~" + cname
            for _va, unit in idx.get((kind, cname, nm), []):
                if unit not in units:
                    units.append(unit)
        for unit in units:
            try:
                info2 = _whole_info(unit)
            except Exception:
                continue
            for (o, mn), e in info2.methods.items():
                if o == cname and mn in (cname, "~" + cname) \
                        and e.get("body_toks"):
                    va = scan_toks(e["body_toks"])
                    if va is not None:
                        break
            if va is None:
                st2 = info2.structs.get(cname)
                if st2 is not None:
                    for e in st2.get("ctors", []):
                        if e.get("body_toks"):
                            va = scan_toks(e["body_toks"])
                            if va is not None:
                                break
            if va is not None:
                break
        cache[cname] = va
        return va

    return lookup


def resolve_target(unit_hint, va_hex):
    """Resolve a VA to (primary_unit, demangle_dict|None) using the
    authoritative units.json map; the dataset's canon_file is the
    fallback unit."""
    va = va_hex.lower()
    unit_rel, symbol = defindex.units_index().get(va, (None, ""))
    if unit_rel is None:
        unit_rel = unit_hint
    if unit_rel is None:
        raise GenFail("target not in units index")
    dem = demangle.demangle_lite(symbol) if symbol else None
    return unit_rel, dem


def _search_entry(info, va, dem, ref):
    """Find (entry, kind, owner, name) for the target in a parsed block.
    kind: 'free' | 'method' | 'ctor' | 'dtor'. Raises GenFail."""
    fname = "FUN_" + va
    tries = []
    if dem is not None:
        if dem["kind"] == "free":
            tries.append(("free", None, dem["name"]))
        elif dem["kind"] in ("method", "ctor", "dtor"):
            owners = []
            if dem["scopes"]:
                owners.append(dem["scopes"][0])
            fc = dem.get("first_comp")
            if fc and fc not in owners:
                owners.append(fc)
            for o in owners:
                if dem["kind"] == "ctor":
                    tries.append(("ctor", o, o))
                elif dem["kind"] == "dtor":
                    tries.append(("dtor", o, "~" + o))
                else:
                    tries.append(("method", o, dem["name"]))
    if ref is not None:
        if ref["owner"]:
            if ref["name"] == ref["owner"]:
                k = "ctor"
            elif ref["name"].startswith("~"):
                k = "dtor"
            else:
                k = "method"
            tries.append((k, ref["owner"], ref["name"]))
        else:
            tries.append(("free", None, ref["name"]))
    tries.append(("free", None, fname))
    seen = set()
    first_decl = None
    for kind, owner, name in tries:
        if (kind, owner, name) in seen:
            continue
        seen.add((kind, owner, name))
        e = None
        if kind == "free":
            e = info.functions.get(name)
        elif kind == "ctor":
            st = info.structs.get(owner)
            if st is not None:
                bodied = [c for c in st["ctors"] if c["body_toks"] is not None]
                if len(bodied) > 1:
                    raise GenFail("ambiguous ctor overloads: %s" % owner)
                if bodied:
                    e = bodied[0]
                elif st["ctors"]:
                    e = st["ctors"][0]
            if e is None:
                e = info.methods.get((owner, name))
        else:
            e = info.methods.get((owner, name))
            if e is None:
                st = info.structs.get(owner)
                if st is not None:
                    e = st["methods"].get(name)
        if e is not None:
            if e["body_toks"] is not None:
                return e, kind, owner, name
            if first_decl is None:
                first_decl = (kind, owner, name)
    # last resort: any method entry carrying the FUN_ name
    for (o, n), e in info.methods.items():
        if n == fname and e["body_toks"] is not None:
            return e, "method", o, n
    for sn, st in info.structs.items():
        e = st["methods"].get(fname)
        if e is not None and e["body_toks"] is not None:
            return e, "method", sn, fname
    if first_decl is not None:
        raise GenFail("declaration only: %s::%s" % (first_decl[1], first_decl[2]))
    raise GenFail("canon function not found in unit")


def _locate(unit_rel, va, dem):
    """Parse the unit (namespace block when the definition lives in its
    own f3m_<va> namespace, else the whole file) and find the entry."""
    di = _unit_def_index(unit_rel)
    ref = di["marker"].get(va) or di["fun_va"].get(va)
    if ref is not None and ref.get("ns_va") == va:
        block_text, _ = extract_block_from_text(load_unit(unit_rel), va,
                                                unit_rel)
        if block_text and block_text != "__WHOLE_FILE__":
            info = decl.parse_block(block_text)
            try:
                return _search_entry(info, va, dem, ref) + (info,)
            except GenFail:
                pass  # fall through to the whole-file parse
    info = _whole_info(unit_rel)
    return _search_entry(info, va, dem, ref) + (info,)


def transpile_target(unit_hint, va_hex, img):
    """Method-aware generation entry point. Returns
    (rust_text, emitter, target_info) or raises GenFail/ParseError."""
    va = va_hex.lower()
    unit_rel, dem = resolve_target(unit_hint, va)
    units = [unit_rel]
    if unit_hint and unit_hint != unit_rel:
        units.append(unit_hint)
    last = None
    located = None
    for u in units:
        try:
            located = _locate(u, va, dem) + (u,)
            break
        except GenFail as e:
            last = e
            if "not found" not in str(e) and "declaration only" not in str(e):
                raise
    if located is None:
        raise last
    entry, kind, owner, name, info, used_unit = located
    em = prepare_emitter(info, used_unit, img)
    em.self_va = int(va, 16)
    em.name_prefix = "g" + va
    if kind == "free":
        text = em.emit_target(name)
        rust_fn = em.functions[name]
    else:
        text = em.emit_method_target(owner, name)
        rust_fn = em.methods[(owner, name)]
    tinfo = {"unit": used_unit, "kind": kind, "owner": owner, "name": name,
             "entry": entry, "info": info, "rust_fn": rust_fn, "dem": dem}
    return text, em, tinfo


def emit_adapter_method(va_hex, tinfo, em):
    """Harness adapter for a method/ctor/dtor/static target. The `this`
    object lives at fixture offset 0; case SETFIX lines write its image
    before the run. A ctor's canon return value (the this pointer)
    corresponds to offset 0 on this side."""
    entry = tinfo["entry"]
    kind = tinfo["kind"]
    params = entry["params"]
    lines = []
    lines.append("pub fn run_%s(io: &mut Io, out: &mut String) {" % va_hex)
    lines.append("    let mut env = Env::new();")
    lines.append("    env.fixture = io.fixture.clone();")
    for gb in em.global_list:
        lines.append("    env.cells.push(io.sets.get(%s).cloned().unwrap_or_default());"
                     % emit.rust_str_literal(gb.canon_name))
    lines.append("    env.next_local = LOCAL_REGION;")
    arg_vars = []
    for i, (pty, _pn) in enumerate(params):
        v = "a%d" % i
        arg_vars.append(v)
        if pty[0] == "prim":
            rt = emit.RUST_TYPE[pty[1]]
            if pty == ("prim", "float"):
                lines.append("    let %s: f32 = f32::from_bits(io.args[%d].u);" % (v, i))
            elif pty == ("prim", "double"):
                lines.append("    let %s: f64 = f64::from_bits(io.args[%d].d);" % (v, i))
            elif pty == ("prim", "bool"):
                lines.append("    let %s: bool = io.args[%d].u != 0;" % (v, i))
            elif pty in (("prim", "unsigned short"), ("prim", "unsigned short int")):
                lines.append("    let %s: u16 = io.args[%d].u as u16;" % (v, i))
            else:
                lines.append("    let %s: %s = io.args[%d].i as %s;" % (v, rt, i, rt))
        elif pty[0] in ("ptr", "ref"):
            lines.append("    let %s: u32 = if io.args[%d].kind == \"null\" { PTR_NULL } else { io.args[%d].u };" % (v, i, i))
        elif pty[0] == "struct":
            lines.append("    let %s: u32 = io.args[%d].u;" % (v, i))
        else:
            raise GenFail("adapter: param type %r" % (pty,))
    rust_fn = tinfo["rust_fn"]
    if kind == "method" and entry.get("static"):
        call = "%s(&mut env%s)" % (rust_fn, "".join(", " + v for v in arg_vars))
    elif kind in ("method", "ctor", "dtor"):
        call = "%s(&mut env, 0%s)" % (rust_fn, "".join(", " + v for v in arg_vars))
    else:
        call = "%s(&mut env%s)" % (rust_fn, "".join(", " + v for v in arg_vars))
    ret_ty = entry["ret"]
    if kind in ("ctor", "dtor") or ret_ty is None or ret_ty == ("prim", "void"):
        lines.append("    %s;" % call)
        ret_fmt = "\"RET eax=00000000 edx=00000000\".to_string()"
    elif ret_ty == ("prim", "float"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000 f32={:08x}\", __r.to_bits(), __r.to_bits())"
    elif ret_ty == ("prim", "double"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax=00000000 edx=00000000 f64={:016x}\", __r.to_bits())"
    elif ret_ty == ("prim", "bool"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r as u32)"
    elif ret_ty == ("prim", "char"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r as u8 as u32)"
    elif ret_ty[0] == "prim":
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r as u32)"
    elif ret_ty[0] in ("ptr", "ref", "struct"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r)"
    else:
        raise GenFail("adapter: return type %r" % (ret_ty,))
    out_parts = []
    for i, (pty, _pn) in enumerate(params):
        if pty[0] in ("ptr", "ref") and pty[1][0] == "prim":
            out_parts.append(
                "    __ret.push_str(&format!(\" out64={:016x}\", read_u64(&env.fixture, a%d as usize)));" % i)
    lines.append("    let mut __ret = %s;" % ret_fmt)
    lines.extend(out_parts)
    lines.append("    env.dematerialize_all();")
    lines.append("    io.fixture = env.fixture;")
    lines.append("    out.push_str(&__ret);")
    lines.append("    out.push('\\n');")
    lines.append("    for (i, (fmt, bits)) in env.prints.iter().enumerate() {")
    lines.append("        out.push_str(&format!(\"EV {} - PRINT key=PRINT value={:016x}\\n\", i, bits));")
    lines.append("        out.push_str(&format!(\"EVSTR {} {}\\n\", i, fmt));")
    lines.append("    }")
    lines.append("}")
    return "\n".join(lines) + "\n"
