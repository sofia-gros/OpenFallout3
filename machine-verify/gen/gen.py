#!/usr/bin/env python3
"""Generator driver: canon C++ -> Rust transpilation, S-class templates,
harness adapter emission, and coverage measurement."""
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
    em = Emitter(info, img=img)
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
                lines.append("    let %s: f64 = f64::from_bits(((io.args[%d].u as u64) << 32) | io.args[%d].u as u64);" % (v, i, i))
            elif pty == ("prim", "bool"):
                lines.append("    let %s: bool = io.args[%d].u != 0;" % (v, i))
            elif pty in (("prim", "unsigned short"), ("prim", "unsigned short int")):
                lines.append("    let %s: u16 = io.args[%d].u as u16;" % (v, i))
            else:
                lines.append("    let %s: %s = io.args[%d].i as %s;" % (v, rt, i, rt))
        elif pty[0] in ("ptr", "ref"):
            lines.append("    let %s: u32 = if io.args[%d].kind == \"null\" { PTR_NULL } else { io.args[%d].u };" % (v, i, i))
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
    elif ret_ty == ("prim", "bool"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r as u32)"
    elif ret_ty == ("prim", "char"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r as u8 as u32)"
    elif ret_ty[0] == "prim":
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r as u32)"
    elif ret_ty[0] in ("ptr", "ref"):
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


def _whole_info(unit_rel):
    if unit_rel not in _whole_info_cache:
        try:
            _whole_info_cache[unit_rel] = decl.parse_block(load_unit(unit_rel))
        except Exception as e:  # noqa: BLE001 - negative cache
            _whole_info_cache[unit_rel] = e
    info = _whole_info_cache[unit_rel]
    if isinstance(info, Exception):
        raise info
    return info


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


def _merge_info(base, over):
    """Overlay `over` (the target's own namespace block) onto `base`
    (the whole-unit parse). The block's entries win; a resolved struct
    layout is never replaced by an unresolved stub. The whole-unit side
    supplies cross-namespace types the block alone cannot lay out."""
    if base is None:
        return over
    if over is None:
        return base
    m = decl.BlockInfo()
    m.structs = dict(base.structs)
    for k, v in over.structs.items():
        cur = m.structs.get(k)
        if cur is None or cur.get("unresolved") or not v.get("unresolved"):
            m.structs[k] = v
    m.functions = dict(base.functions)
    m.functions.update(over.functions)
    m.methods = dict(base.methods)
    m.methods.update(over.methods)
    m.globals = dict(base.globals)
    m.globals.update(over.globals)
    m.typedefs = dict(base.typedefs)
    m.typedefs.update(over.typedefs)
    m.errors = list(base.errors) + list(over.errors)
    return m


def _emit_for(unit_rel, va, info, entry, kind, owner, name, dem, img):
    em = Emitter(info, img=img)
    em.name_prefix = "g" + va
    if kind == "free":
        text = em.emit_target(name)
        rust_fn = em.functions[name]
    else:
        text = em.emit_method_target(owner, name)
        rust_fn = em.methods[(owner, name)]
    tinfo = {"unit": unit_rel, "kind": kind, "owner": owner, "name": name,
             "entry": entry, "info": info, "rust_fn": rust_fn, "dem": dem}
    return text, em, tinfo


def _transpile_in_unit(unit_rel, va, dem, img):
    """Generation attempt within one unit. Preference order: the
    target's own namespace block alone (the pilot-proven configuration),
    then the block merged over the whole-unit parse (for cross-namespace
    types and callees), then the whole-unit parse alone."""
    di = _unit_def_index(unit_rel)
    ref = di["marker"].get(va) or di["fun_va"].get(va)
    block_info = None
    if ref is not None and ref.get("ns_va") == va:
        block_text, _ = extract_block_from_text(load_unit(unit_rel), va,
                                                unit_rel)
        if block_text and block_text != "__WHOLE_FILE__":
            block_info = decl.parse_block(block_text)
    last_fail = None
    if block_info is not None:
        try:
            entry, kind, owner, name = _search_entry(block_info, va, dem, ref)
        except GenFail as e:
            last_fail = e
        else:
            try:
                return _emit_for(unit_rel, va, block_info, entry, kind,
                                 owner, name, dem, img)
            except (GenFail, ParseError) as e:
                last_fail = e
    whole = _whole_info(unit_rel)
    merged = _merge_info(whole, block_info) if block_info is not None \
        else whole
    try:
        entry, kind, owner, name = _search_entry(merged, va, dem, ref)
    except GenFail as e:
        raise last_fail or e
    return _emit_for(unit_rel, va, merged, entry, kind, owner, name,
                     dem, img)


def transpile_target(unit_hint, va_hex, img):
    """Method-aware generation entry point. Returns
    (rust_text, emitter, target_info) or raises GenFail/ParseError."""
    va = va_hex.lower()
    unit_rel, dem = resolve_target(unit_hint, va)
    units = [unit_rel]
    if unit_hint and unit_hint != unit_rel:
        units.append(unit_hint)
    last = None
    for u in units:
        try:
            return _transpile_in_unit(u, va, dem, img)
        except GenFail as e:
            last = e
            if "not found" not in str(e) and "declaration only" not in str(e):
                raise
    raise last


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
                lines.append("    let %s: f64 = f64::from_bits(((io.args[%d].u as u64) << 32) | io.args[%d].u as u64);" % (v, i, i))
            elif pty == ("prim", "bool"):
                lines.append("    let %s: bool = io.args[%d].u != 0;" % (v, i))
            elif pty in (("prim", "unsigned short"), ("prim", "unsigned short int")):
                lines.append("    let %s: u16 = io.args[%d].u as u16;" % (v, i))
            else:
                lines.append("    let %s: %s = io.args[%d].i as %s;" % (v, rt, i, rt))
        elif pty[0] in ("ptr", "ref"):
            lines.append("    let %s: u32 = if io.args[%d].kind == \"null\" { PTR_NULL } else { io.args[%d].u };" % (v, i, i))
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
    elif ret_ty == ("prim", "bool"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r as u32)"
    elif ret_ty == ("prim", "char"):
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r as u8 as u32)"
    elif ret_ty[0] == "prim":
        lines.append("    let __r = %s;" % call)
        ret_fmt = "format!(\"RET eax={:08x} edx=00000000\", __r as u32)"
    elif ret_ty[0] in ("ptr", "ref"):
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
    lines.append("    io.fixture = env.fixture;")
    lines.append("    out.push_str(&__ret);")
    lines.append("    out.push('\\n');")
    lines.append("    for (i, (fmt, bits)) in env.prints.iter().enumerate() {")
    lines.append("        out.push_str(&format!(\"EV {} - PRINT key=PRINT value={:016x}\\n\", i, bits));")
    lines.append("        out.push_str(&format!(\"EVSTR {} {}\\n\", i, fmt));")
    lines.append("    }")
    lines.append("}")
    return "\n".join(lines) + "\n"
