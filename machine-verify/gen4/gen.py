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
                lines.append("    let %s: f64 = f64::from_bits(((io.args[%d].u as u64) << 32) | io.args[%d].u as u64);" % (v, i, i))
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


def _whole_info(unit_rel):
    if unit_rel not in _whole_info_cache:
        try:
            info = decl.parse_block(load_unit(unit_rel))
            _supplement_from_namespaces(info, load_unit(unit_rel))
            _whole_info_cache[unit_rel] = info
        except Exception as e:  # noqa: BLE001 - negative cache
            _whole_info_cache[unit_rel] = e
    info = _whole_info_cache[unit_rel]
    if isinstance(info, Exception):
        raise info
    return info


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
        groups.setdefault(_layout_sig(st), []).append(st)
    if len(groups) == 1:
        members = next(iter(groups.values()))
        result = max(members,
                     key=lambda st: len(st["methods"]) + len(st["ctors"]))
    _consensus_cache[key] = result
    return result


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
def _struct_layout_sig_of(name):
    """(size, align, fields) layout signature of a struct name from
    the canon-wide consensus, or None when the name has no agreeing
    layout. [gen4 patch]"""
    try:
        st = struct_consensus(name, {})
    except Exception:
        return None
    if st is None:
        return None
    return _layout_sig(st)


def _shallow_sig(ty, depth=0):
    """A type signature with struct names replaced by their consensus
    layout size/alignment: equal for two per-unit renames of the same
    underlying type. [gen4 patch]"""
    if not isinstance(ty, tuple) or depth > 3:
        return repr(ty)
    if ty[0] == "struct":
        sig = _struct_layout_sig_of(ty[1])
        if sig is None:
            return ("struct", ty[1])
        return ("struct@", sig[0], sig[1])
    if ty[0] == "ptr":
        return ("ptr", _shallow_sig(ty[1], depth + 1))
    if ty[0] == "arr":
        return ("arr", _shallow_sig(ty[1], depth + 1), ty[2])
    return (ty[0],) + tuple(
        _shallow_sig(x, depth + 1) if isinstance(x, tuple) else x
        for x in ty[1:])


def _type_equiv_modulo(a, b):
    """Type equality up to per-unit struct renames (same layout).
    [gen4 patch]"""
    if a == b:
        return True
    return _shallow_sig(a) == _shallow_sig(b)


def _params_match_modulo(param_types, entry_params):
    """Parameter-list match allowing per-unit struct renames. Only
    used where the correspondence is pinned by other evidence (a VA,
    or a unique bodied candidate). [gen4 patch]"""
    if param_types is None:
        return True
    want = list(param_types)
    have = [p[0] for p in entry_params]
    if want == have:
        return True
    if len(want) != len(have):
        return False
    return all(_type_equiv_modulo(x, y) for x, y in zip(want, have))


def make_extern_resolver():
    def from_unit(unit_rel, name, va):
        info2 = _whole_info(unit_rel)
        e = info2.functions.get(name)
        if e is None or e["body_toks"] is None:
            # definition text lost by the whole-file parse: recover
            # it from its textual site [gen4 patch]
            _supplement_from_sites(info2, unit_rel, va=va, name=name)
            e = info2.functions.get(name)
        if e is None:
            # the defining unit may only carry the definition as a
            # static method (the decompiler's per-unit class renames
            # make the same VA appear under a class there while the
            # caller treats it as a free function). A static method
            # has no `this`, so it can be generated as a free function.
            statics = [m for (o, mn), m in info2.methods.items()
                       if mn == name and m["body_toks"] is not None
                       and m.get("static")]
            if len(statics) == 1:
                info2.functions[name] = statics[0]
                e = statics[0]
        return info2, e

    def resolve(name):
        va = name[4:].lower()
        unit_rel, _sym = defindex.units_index().get(va, (None, ""))
        tried = []
        if unit_rel is not None:
            tried.append(unit_rel)
            info2, e = from_unit(unit_rel, name, va)
            if e is not None and e["body_toks"] is not None:
                return info2, e
        # the VA may be absent from units.json, or its registered
        # unit may not carry the definition text: fall back to the
        # units that textually define it [gen4 patch]
        import gindex
        for unit2, _site in gindex.sites_for_va(va):
            if unit2 in tried:
                continue
            tried.append(unit2)
            try:
                info2, e = from_unit(unit2, name, va)
            except Exception:
                continue
            if e is not None and e["body_toks"] is not None:
                return info2, e
        if unit_rel is None and len(tried) <= 1:
            raise GenFail("unmodeled call %s (extern: unit unknown)" % name)
        raise GenFail("unmodeled call %s (extern: declaration only)"
                      % name)
    return resolve


def prepare_emitter(info, unit_rel, img):
    """Augment structs, then create an Emitter wired with the cross-unit
    resolver and whole-file fallback globals."""
    augment_structs(info, unit_rel)
    em = Emitter(info, img=img)
    em.extern_resolver = make_extern_resolver()
    em.method_resolver = make_method_resolver()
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


def make_method_resolver():
    def resolve(owner, name, param_types):
        # decompiler-named methods carry their own VA in the name
        m = re.fullmatch(r"FUN_([0-9a-fA-F]{8})", name or "")
        if m:
            va = m.group(1).lower()
            units = []
            unit_rel, _sym = defindex.units_index().get(va, (None, ""))
            if unit_rel is not None:
                units.append(unit_rel)
            # the VA's registered unit may not carry the definition
            # text (or the VA may be unregistered): add every unit
            # that textually defines it [gen4 patch]
            import gindex
            for unit2, _site in gindex.sites_for_va(va):
                if unit2 not in units:
                    units.append(unit2)
            for unit_rel in units:
                try:
                    info2 = _whole_info(unit_rel)
                except Exception:
                    continue
                probe = Emitter.__new__(Emitter)
                probe.info = info2
                for attempt in range(2):
                    e, owner2, _v = probe._find_method(owner, name)
                    if e is not None and e["body_toks"] is not None \
                            and _params_match_modulo(param_types,
                                                     e["params"]):
                        return info2, e, owner2
                    # the VA identifies the function uniquely; the
                    # owner class name is a per-unit decompiler rename,
                    # so fall back to any bodied definition of this
                    # name in the VA's unit whose parameter types
                    # match (unique signature required)
                    cands = [(o, mm) for (o, mn), mm in
                             info2.methods.items()
                             if mn == name
                             and mm["body_toks"] is not None
                             and _params_match_modulo(param_types,
                                                      mm["params"])]
                    sigs = {(tuple(p[0] for p in mm["params"]), mm["ret"])
                            for _o, mm in cands}
                    if len(sigs) == 1 and cands:
                        return info2, cands[0][1], cands[0][0]
                    if not cands and param_types is not None:
                        # the name is the VA itself and this is the
                        # VA's registered unit: a unique bodied
                        # definition under this name IS the VA's body,
                        # even when the caller's declaration carries
                        # stub-shaped parameter types that match
                        # neither the definition nor its renames
                        # [gen4 patch]
                        raw = [(o, mm) for (o, mn), mm in
                               info2.methods.items()
                               if mn == name
                               and mm["body_toks"] is not None]
                        if len(raw) == 1:
                            return info2, raw[0][1], raw[0][0]
                    if attempt == 0:
                        # definition text lost by the whole-file
                        # parse: recover from its textual site and
                        # retry once [gen4 patch]
                        if not _supplement_from_sites(info2, unit_rel,
                                                      va=va):
                            break
                # marker-guided correspondence: the unit's @fnv/@f3
                # marker for this VA directly precedes (<=200 chars)
                # a definition carrying a different (real) name —
                # the decomp's own claim that this body is the VA's
                # function. A site whose name is itself a FUN_ of a
                # different VA contradicts the claim and is rejected.
                # [gen4 patch]
                for _u2, site in gindex.sites_for_va(va):
                    if _u2 != unit_rel:
                        continue
                    sname = site["name"]
                    if sname == name:
                        continue
                    mm2 = re.fullmatch(r"FUN_([0-9a-fA-F]{8})",
                                       sname or "")
                    if mm2 and mm2.group(1).lower() != va:
                        continue
                    if _marker_gap(unit_rel, va, site["pos"]) > 200:
                        continue
                    _supplement_from_sites(info2, unit_rel,
                                           owner=site["owner"],
                                           name=sname)
                    probe.info = info2
                    e2, owner3, _v3 = probe._find_method(site["owner"],
                                                         sname)
                    if e2 is not None and e2["body_toks"] is not None \
                            and _params_match_modulo(param_types,
                                                     e2["params"]):
                        return info2, e2, owner3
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
        if not matches:
            # widen: recover definitions the whole-file parse lost
            # (textual sites in the candidate units) and units the
            # symbol index does not know but that textually define
            # this method; a parameter match modulo per-unit renames
            # is accepted only for a unique bodied candidate
            # [gen4 patch]
            import gindex
            extra_units = [u for _va, u in cands]
            for unit2, _site in gindex.sites_for_owner_name(owner, name):
                if unit2 not in extra_units:
                    extra_units.append(unit2)
            all_bodied = []
            for unit in extra_units:
                try:
                    info2 = _whole_info(unit)
                except Exception:
                    continue
                _supplement_from_sites(info2, unit, owner=owner,
                                       name=name)
                probe.info = info2
                e, owner2, _v = probe._find_method(owner, name)
                if e is not None and e["body_toks"] is not None:
                    all_bodied.append((info2, e, owner2))
            exact = [t for t in all_bodied
                     if param_types is None
                     or [p[0] for p in t[1]["params"]] == list(param_types)]
            if len(exact) == 1:
                return exact[0]
            if len(exact) > 1:
                raise GenFail("extern method ambiguous %s::%s "
                              "(%d candidates)" % (owner, name,
                                                    len(exact)))
            if len(all_bodied) == 1 \
                    and _params_match_modulo(param_types,
                                             all_bodied[0][1]["params"]):
                return all_bodied[0]
            raise GenFail("method declaration only: %s::%s" % (owner, name))
        raise GenFail("extern method ambiguous %s::%s (%d candidates)"
                      % (owner, name, len(matches)))
    return resolve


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
        # gather every candidate slot for this try and prefer a bodied
        # entry across all of them: a declaration in one slot must not
        # shadow a definition of the same entity in another (the
        # qualified out-of-line ctor definition lives in info.methods
        # while the class declaration's decl-only ctor sits in the
        # struct's ctor list). [gen4 patch]
        cands = []
        if kind == "free":
            e = info.functions.get(name)
            if e is not None:
                cands.append(e)
        elif kind == "ctor":
            st = info.structs.get(owner)
            if st is not None:
                cands.extend(st["ctors"])
            e = info.methods.get((owner, name))
            if e is not None:
                cands.append(e)
        else:
            e = info.methods.get((owner, name))
            if e is not None:
                cands.append(e)
            st = info.structs.get(owner)
            if st is not None:
                e = st["methods"].get(name)
                if e is not None:
                    cands.append(e)
        bodied = [c for c in cands if c["body_toks"] is not None]
        if bodied:
            if kind == "ctor":
                sigs = {tuple(p[0] for p in c["params"]) for c in bodied}
                if len(sigs) > 1:
                    raise GenFail("ambiguous ctor overloads: %s" % owner)
            return bodied[0], kind, owner, name
        if cands and first_decl is None:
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


_sites_cache = {}


def _unit_sites(unit_rel):
    if unit_rel not in _sites_cache:
        import defindex2
        _sites_cache[unit_rel] = defindex2.unit_def_sites(
            load_unit(unit_rel))
    return _sites_cache[unit_rel]


def _fill_bodied(info, sub):
    """Copy bodied entries from a snippet parse into info, filling
    only slots that are missing or body-less (a body is never
    replaced). Returns the number of entries filled. [gen4 patch]"""
    n = 0
    for k, v in sub.functions.items():
        cur = info.functions.get(k)
        if v["body_toks"] is not None \
                and (cur is None or cur["body_toks"] is None):
            info.functions[k] = v
            n += 1
    for k, v in sub.methods.items():
        cur = info.methods.get(k)
        if v["body_toks"] is not None \
                and (cur is None or cur["body_toks"] is None):
            info.methods[k] = v
            n += 1
    for sn, st in sub.structs.items():
        if st is None:
            continue
        cur = info.structs.get(sn)
        if cur is None:
            info.structs[sn] = st
            n += 1
            continue
        for mk, mv in st.get("methods", {}).items():
            cv = cur.get("methods", {}).get(mk)
            if mv["body_toks"] is not None \
                    and (cv is None or cv["body_toks"] is None):
                cur.setdefault("methods", {})[mk] = mv
                n += 1

        def _ckey(c):
            return tuple(repr(p[0]) for p in c.get("params", []))
        have_bodied = {_ckey(c) for c in cur.get("ctors", [])
                       if c["body_toks"] is not None}
        for c in st.get("ctors", []):
            if c["body_toks"] is None or _ckey(c) in have_bodied:
                continue
            for i, cc in enumerate(cur["ctors"]):
                if _ckey(cc) == _ckey(c) and cc["body_toks"] is None:
                    cur["ctors"][i] = c
                    n += 1
                    break
            else:
                cur["ctors"].append(c)
                n += 1
    return n


_LEAD_TYPE = re.compile(r"^[\w:<>,&*\s]+$")


def _site_snippet(src, site, idx):
    """Extract parseable text for one definition site: the enclosing
    f3m namespace block, the enclosing class definition (for in-class
    definitions), or the top-level statement together with its
    lead-in lines (a return type or template header on the preceding
    lines). [gen4 patch]"""
    if site["ns_va"]:
        for m in re.finditer(r"namespace\s+f3m_" + site["ns_va"]
                             + r"\s*\{", src):
            if m.start() > site["pos"]:
                break
            _b, end = defindex._brace_span(src, m.end() - 1)
            if end > site["pos"]:
                return src[m.start():end]
    if site["kind"] == "structbody":
        best = None
        for (s0, s1, _nm) in idx.get("struct_spans", []):
            if s0 <= site["pos"] < s1 and (best is None or s0 > best[0]):
                best = (s0, s1)
        if best is not None:
            return src[best[0]:best[1]]
    start = src.rfind("\n", 0, site["pos"]) + 1
    for _ in range(4):
        if start <= 1:
            break
        pe = start - 1
        ps = src.rfind("\n", 0, pe) + 1
        line = src[ps:pe].strip()
        if not line:
            break
        if line.startswith(("template", "extern", "static", "inline",
                            "virtual", "__declspec")) \
                or _LEAD_TYPE.match(line):
            start = ps
        else:
            break
    return src[start:site["end"]]


def _supplement_from_sites(info, unit_rel, va=None, dem=None, ref=None,
                           owner=None, name=None):
    """When the whole-unit parse lacks a bodied entry for the target,
    locate its textual definition sites in this unit (defindex2),
    parse just those snippets, and fill the missing/body-less slots.
    Returns the number of bodied entries filled. [gen4 patch]"""
    try:
        idx = _unit_sites(unit_rel)
    except Exception:
        return 0
    want = []
    seen_pos = set()

    def add(site):
        if site["pos"] not in seen_pos:
            seen_pos.add(site["pos"])
            want.append(site)

    sites = idx["sites"]
    if va:
        k = idx["markers"].get(va)
        if k is not None:
            add(sites[k])
        fname = "FUN_" + va
        for s in sites:
            if s["name"] == fname:
                add(s)
    pairs = set()
    if owner is not None and name is not None:
        pairs.add((owner, name))
    if dem is not None and dem["kind"] in ("method", "ctor", "dtor"):
        if dem["scopes"]:
            o = dem["scopes"][0]
            if dem["kind"] == "ctor":
                pairs.add((o, o))
            elif dem["kind"] == "dtor":
                pairs.add((o, "~" + o))
            else:
                pairs.add((o, dem["name"]))
    if ref is not None:
        pairs.add((ref["owner"], ref["name"]))
    for s in sites:
        if (s["owner"], s["name"]) in pairs:
            add(s)
    if not want:
        return 0
    src = load_unit(unit_rel)
    filled = 0
    for site in want:
        try:
            # seed with every canon-known struct/template name plus
            # this unit's resolved layouts: a definition whose
            # parameter types use a template declared outside the
            # snippet (NiPointer<...> and kin) is rejected as
            # "unknown type" by an unseeded snippet parse [gen4 patch]
            seed = dict(_name_registry())
            seed.update(info.structs)
            sub = decl.parse_block(_site_snippet(src, site, idx),
                                   seed_structs=seed)
        except Exception:
            continue
        filled += _fill_bodied(info, sub)
    return filled


_name_registry_cache = None


def _name_registry():
    """{struct_name: None} for every struct/template name defined
    anywhere in the canon tree (from the struct index). Name-only
    seeds: they let the declaration parser accept template types
    whose definitions live outside the parsed snippet. [gen4 patch]"""
    global _name_registry_cache
    if _name_registry_cache is None:
        _name_registry_cache = {name: None for name in struct_index()}
    return _name_registry_cache


def _marker_gap(unit_rel, va, pos):
    """Chars between this VA's @fnv/@f3 marker comment in the unit
    and the definition site at pos (inf when no marker precedes it).
    [gen4 patch]"""
    import defindex2
    src = load_unit(unit_rel)
    best = None
    for m in defindex2._MARKER.finditer(src):
        if m.group(1).lower() == va and m.end() <= pos:
            best = m
    if best is None:
        return float("inf")
    return pos - best.end()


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
    try:
        return _search_entry(info, va, dem, ref) + (info,)
    except GenFail as e:
        # the definition text exists in this unit but the whole-file
        # parse lost it: recover it from its textual site [gen4 patch]
        if "not found" not in str(e) and "declaration only" not in str(e):
            raise
        if _supplement_from_sites(info, unit_rel, va=va, dem=dem,
                                  ref=ref):
            return _search_entry(info, va, dem, ref) + (info,)
        raise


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
                lines.append("    let %s: f64 = f64::from_bits(((io.args[%d].u as u64) << 32) | io.args[%d].u as u64);" % (v, i, i))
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
