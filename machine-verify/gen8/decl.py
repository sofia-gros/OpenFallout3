#!/usr/bin/env python3
"""Block-level declaration analysis for f3_decomp canon blocks.

Collects struct definitions (with MSVC x86 field offsets), globals and
function signatures/bodies from one extracted block (or a whole unit file
for top-level functions).
"""
import re

from cpp import Parser, ParseError, lex, PRIMS

SPEC_WORDS = {
    "extern", "static", "inline", "virtual", "explicit", "friend",
    "__forceinline", "__inline", "__cdecl", "__thiscall", "__fastcall",
    "__stdcall", "__declspec", "const", "volatile", "mutable", "register",
    "typedef", "constexpr", "noexcept",
    # canon-side specifier macros (f3_decomp spells __forceinline /
    # __cdecl through these): left in a signature head they are read
    # as a type name and the member parse dies with "name confusion",
    # taking the whole enclosing struct down as unresolved
    # (measured: NiRefObject in nitimecontroller.h).
    "FNV_FORCEINLINE", "FNV_CDECL",
}
CALLCONV = {"__cdecl", "__thiscall", "__fastcall", "__stdcall", "FNV_CDECL"}


def strip_preproc(src):
    return "\n".join(l for l in src.split("\n") if not l.lstrip().startswith("#"))


def strip_declspec(toks):
    """Remove __declspec ( ... ) groups from a token list."""
    out = []
    i = 0
    while i < len(toks):
        if toks[i].text == "__declspec" and i + 1 < len(toks) and toks[i + 1].text == "(":
            depth = 0
            i += 1
            while i < len(toks):
                if toks[i].text == "(":
                    depth += 1
                elif toks[i].text == ")":
                    depth -= 1
                    if depth == 0:
                        i += 1
                        break
                i += 1
            continue
        out.append(toks[i])
        i += 1
    return out


def strip_pragma(toks):
    """Remove __pragma ( ... ) directive groups from a token list.
    The directive carries no model semantics, and left in place it
    fuses with the following definition in split_top (no ';' or body
    of its own), which then registers as a bogus function named
    __pragma and swallows the real definition (the
    NiGlobalStringTable::AddString(const char*) case)."""
    out = []
    i = 0
    while i < len(toks):
        if toks[i].text == "__pragma" and i + 1 < len(toks) \
                and toks[i + 1].text == "(":
            depth = 0
            i += 1
            while i < len(toks):
                if toks[i].text == "(":
                    depth += 1
                elif toks[i].text == ")":
                    depth -= 1
                    if depth == 0:
                        i += 1
                        break
                i += 1
            continue
        out.append(toks[i])
        i += 1
    return out


def split_top(toks):
    """Split token list into top-level items: each item is a token list ending
    with ';' or a balanced '{...}' group (plus trailing ';')."""
    items = []
    cur = []
    depth_par = 0
    i = 0
    while i < len(toks):
        t = toks[i]
        if t.text == "(":
            depth_par += 1
            cur.append(t)
            i += 1
        elif t.text == ")":
            depth_par -= 1
            cur.append(t)
            i += 1
        elif t.text == "{" and depth_par == 0:
            # consume balanced block
            depth = 0
            while i < len(toks):
                cur.append(toks[i])
                if toks[i].text == "{":
                    depth += 1
                elif toks[i].text == "}":
                    depth -= 1
                    if depth == 0:
                        i += 1
                        break
                i += 1
            # trailing ';' belongs to the item
            if i < len(toks) and toks[i].text == ";":
                cur.append(toks[i])
                i += 1
            items.append(cur)
            cur = []
        elif t.text == ";" and depth_par == 0:
            cur.append(t)
            items.append(cur)
            cur = []
            i += 1
        else:
            cur.append(t)
            i += 1
    if cur:
        items.append(cur)
    return items


def _match_paren(toks, lp):
    """Index of the ')' matching the '(' at index lp."""
    depth = 0
    for i in range(lp, len(toks)):
        if toks[i].text == "(":
            depth += 1
        elif toks[i].text == ")":
            depth -= 1
            if depth == 0:
                return i
    raise ParseError("unbalanced parens")


def _parse_init_list(tail_toks):
    """Parse the signature tail after the parameter list. Returns a list of
    (name, args) for a ctor member-initializer list, where args is None for
    a bare/copy form, [] for `name()`, or a list of token lists for
    `name(a, b)`. Returns None when the tail has no init list (only
    const/throw()/etc.)."""
    texts = _texts(tail_toks)
    if ":" not in texts:
        return None
    ci = texts.index(":")
    rest = tail_toks[ci + 1:]
    if not rest:
        return []
    # split by top-level commas
    parts = []
    cur = []
    depth = 0
    for t in rest:
        if t.text in ("(", "{", "["):
            depth += 1
        elif t.text in (")", "}", "]"):
            depth -= 1
        if t.text == "," and depth == 0:
            parts.append(cur)
            cur = []
        else:
            cur.append(t)
    if cur:
        parts.append(cur)
    out = []
    for part in parts:
        if not part:
            continue
        nm = part[0].text
        if part[0].kind != "id":
            raise ParseError("init list item name")
        if len(part) == 1:
            out.append((nm, None))
            continue
        if part[1].text == "(":
            rp = _match_paren(part, 1)
            inner = part[2:rp]
            args = []
            cur = []
            depth = 0
            for t in inner:
                if t.text in ("(", "{", "["):
                    depth += 1
                elif t.text in (")", "}", "]"):
                    depth -= 1
                if t.text == "," and depth == 0:
                    args.append(cur)
                    cur = []
                else:
                    cur.append(t)
            if cur or inner:
                args.append(cur)
            out.append((nm, args))
        elif part[1].text == "=":
            out.append((nm, [part[2:]]))
        else:
            raise ParseError("init list item form: %s" % " ".join(_texts(part[:4])))
    return out


def prim_size(name):
    return {
        "bool": 1, "char": 1, "signed char": 1, "unsigned char": 1,
        "wchar_t": 2, "short": 2, "short int": 2, "unsigned short": 2,
        "unsigned short int": 2, "int": 4, "unsigned": 4, "unsigned int": 4,
        "long": 4, "long int": 4, "unsigned long": 4, "unsigned long int": 4,
        "float": 4, "long long": 8, "unsigned long long": 8, "double": 8,
        "long double": 8, "size_t": 4, "intptr_t": 4, "uintptr_t": 4,
    }[name]


def type_size_align(t, structs):
    """(size, align) under MSVC x86 default packing (Zp8)."""
    k = t[0]
    if k == "prim":
        s = prim_size(t[1])
        return s, min(s, 8)
    if k in ("ptr", "ref"):
        return 4, 4
    if k == "array":
        es, ea = type_size_align(t[1], structs)
        return es * (t[2] or 0), ea
    if k == "struct":
        st = structs.get(t[1])
        if st is None:
            raise ParseError("unresolved struct %s" % t[1])
        return st["size"], st["align"]
    raise ParseError("size of %r" % (t,))


def layout_struct(name, fields, structs, bases=(), own_virtual=False):
    """fields: [(fname, type)] -> dict with offsets/size/align.

    Base classes (non-virtual inheritance, MSVC approximation): a base
    with a vtable is the primary base and is placed first; other bases
    follow in declaration order; own fields come last. A struct with
    virtual functions but no vtable-bearing base gets a vptr slot.
    'extent' is the byte count occupied as a base subobject (0 for an
    empty class, i.e. empty-base optimization); 'size' is the standalone
    object size (>= 1)."""
    base_infos = []
    for b in bases:
        bst = structs.get(b)
        if bst is None or bst.get("unresolved"):
            raise ParseError("unresolved base %s of %s" % (b, name))
        base_infos.append(bst)
    base_infos.sort(key=lambda s: 0 if s["has_vtable"] else 1)
    off = 0
    maxal = 1
    offsets = {}
    merged_fields = {}
    base_offsets = {}
    vptr_done = False
    for bst in base_infos:
        a = bst["align"]
        maxal = max(maxal, a)
        if off % a:
            off += a - (off % a)
        base_offsets[bst["name"]] = off
        for fn_, fo in bst["offsets"].items():
            offsets.setdefault(fn_, off + fo)
        for fn_, fty in bst["fields"].items():
            merged_fields.setdefault(fn_, fty)
        off += bst.get("extent", bst["size"])
        if bst["has_vtable"]:
            vptr_done = True
    if own_virtual and not vptr_done:
        if off % 4:
            off += 4 - (off % 4)
        maxal = max(maxal, 4)
        off += 4
        vptr_done = True
    for fname, ftype in fields:
        s, a = type_size_align(ftype, structs)
        maxal = max(maxal, a)
        if off % a:
            off += a - (off % a)
        offsets[fname] = off
        merged_fields[fname] = ftype
        off += s
    extent = off
    if off % maxal:
        off += maxal - (off % maxal)
    size = off if off > 0 else 1
    return {"name": name, "fields": merged_fields, "offsets": offsets,
            "size": size, "extent": extent, "align": maxal, "methods": {},
            "ctors": [], "has_bitfield": False, "has_vtable": vptr_done,
            "bases": list(bases), "base_offsets": base_offsets,
            "own_fields": [f for f, _ in fields]}


class BlockInfo:
    def __init__(self):
        self.structs = {}    # name -> layout dict (+methods)
        self.globals = {}    # name -> (type, const, tls, defined)
        self.functions = {}  # name -> {ret, params, body(list of toks)|None, cc}
        self.methods = {}    # (struct, name) -> same as functions entry
        self.typedefs = {}


def _texts(toks):
    return [t.text for t in toks]


def _find(toks, text, start=0):
    for i in range(start, len(toks)):
        if toks[i].text == text:
            return i
    return -1


def parse_params(toks, structs):
    """toks = tokens between '(' and ')'. Returns [(type, name|None)]."""
    if not toks or (len(toks) == 1 and toks[0].text == "void"):
        return []
    # split by top-level commas
    parts = []
    cur = []
    depth = 0
    for t in toks:
        if t.text == "(":
            depth += 1
        elif t.text == ")":
            depth -= 1
        if t.text == "," and depth == 0:
            parts.append(cur)
            cur = []
        else:
            cur.append(t)
    if cur:
        parts.append(cur)
    params = []
    for part in parts:
        if len(part) == 1 and part[0].text == "...":
            params.append((("vaargs",), None))
            continue
        p = Parser(part + [type("T", (), {"kind": "eof", "text": ""})()])
        # strip calling-convention / spec words inside param
        p.toks = [t for t in part if t.text not in CALLCONV] + p.toks[-1:]
        p.i = 0
        ty, nm = p.parse_type(structs)
        params.append((ty, nm))
    return params


def parse_struct_body(name, body_toks, info, bases=()):
    items = split_top(body_toks)
    fields = []
    methods = {}
    ctors = []
    has_bitfield = False
    has_vtable = False
    for item in items:
        texts = _texts(item)
        if not texts or texts == [";"]:
            continue
        if texts[0] in ("public", "private", "protected") and len(texts) <= 2:
            continue
        # An access label fuses with the member that follows it in the
        # split ('public: int x;' arrives as one item): strip any
        # leading run of label prefixes so the member itself parses.
        # Without this the fused item dies in type parsing ('unknown
        # type at public') and the whole struct stays unresolved, which
        # then fails every bare member name in its method bodies.
        while len(item) >= 2 and item[0].kind == "id" \
                and item[0].text in ("public", "private", "protected") \
                and item[1].text == ":":
            item = item[2:]
            texts = _texts(item)
        if not texts or texts == [";"]:
            continue
        brace = _find(item, "{")
        if "virtual" in texts:
            has_vtable = True
        if brace != -1:
            # method definition inside struct
            sig = item[:brace]
            body = item[brace:]
            mname, ret, params, kind, extra = _parse_method_sig(sig, name, info.structs)
            entry = {"ret": ret, "params": params, "body_toks": body,
                     "cc": extra["cc"], "virtual": extra["virtual"],
                     "static": extra["static"], "init": extra["init"]}
            if kind == "ctor":
                ctors.append(entry)
            else:
                methods[mname] = entry
            continue
        # field or method declaration, ends with ';'
        if ":" in texts and texts.index(":") > 0 and not texts[0].startswith("?"):
            # bitfield if pattern TYPE NAME : NUM ;
            ci = texts.index(":")
            if ci >= 2 and item[ci + 1].kind == "num":
                has_bitfield = True
                p = Parser(item[:-1])
                p._structs = info.structs
                ty, nm = p.parse_type(info.structs)
                fields.append((nm, ty))
                continue
        if _find(item, "(") != -1:
            # method declaration
            sig = item[:-1] if texts[-1] == ";" else item
            mname, ret, params, kind, extra = _parse_method_sig(sig, name, info.structs)
            entry = {"ret": ret, "params": params, "body_toks": None,
                     "cc": extra["cc"], "virtual": extra["virtual"],
                     "static": extra["static"], "init": extra["init"]}
            if kind == "ctor":
                ctors.append(entry)
            else:
                methods[mname] = entry
            continue
        if texts[0] == "static":
            # static data member: not an instance field -- it is a
            # global cell shared by all instances.  Register it with
            # the unit's globals (the emitter binds those as env
            # globals, including for extern callees via _merged_info)
            # and keep it out of the layout.  Previously ANY static
            # data member made parse_type raise and the whole struct
            # stayed unresolved.  A member that still does not parse
            # is skipped rather than sinking the struct; uses of it
            # then fail as unknown identifier, as before.
            try:
                toks = [t for t in item if t.text != ";"]
                for i0, t in enumerate(toks):
                    if t.kind == "id" and t.text == "static":
                        toks = toks[:i0] + toks[i0 + 1:]
                        break
                depth = 0
                cut = len(toks)
                for i0, t in enumerate(toks):
                    if t.text in ("(", "[", "{"):
                        depth += 1
                    elif t.text in (")", "]", "}"):
                        depth -= 1
                    elif t.text == "=" and depth == 0:
                        cut = i0
                        break
                p = Parser(toks[:cut])
                p._structs = info.structs
                ty, nm = p.parse_type(info.structs)
                if nm is not None:
                    info.globals[nm] = (ty, "const" in texts,
                                        False, False)
                    while p.i < len(p.toks) - 1:
                        if p.eat(","):
                            ty2, nm2 = p.parse_type_tail(ty)
                            if nm2 is not None:
                                info.globals[nm2] = (
                                    ty2, "const" in texts, False, False)
                        else:
                            break
            except Exception:  # noqa: BLE001 - skip the member only
                pass
            continue
        # plain field(s)
        p = Parser(item[:-1] if texts[-1] == ";" else item)
        p._structs = info.structs
        ty, nm = p.parse_type(info.structs)
        if nm is None:
            raise ParseError("struct field without name in %s" % name)
        fields.append((nm, ty))
        while p.i < len(p.toks) - 1:
            if p.eat(","):
                ty2, nm2 = p.parse_type_tail(ty)
                fields.append((nm2, ty2))
            else:
                break
    st = layout_struct(name, fields, info.structs, bases=bases,
                       own_virtual=has_vtable)
    st["methods"] = methods
    st["ctors"] = ctors
    st["has_bitfield"] = has_bitfield
    return st


def _parse_method_sig(sig_toks, struct_name, structs):
    """Parse a method signature token list (without body / trailing ';').
    Returns (key_name, ret_type|None, params, kind, extra) where kind is
    'method' | 'ctor' | 'dtor' (key_name for a dtor is '~'+struct_name) and
    extra carries virtual/static/cc/init-list facts from the raw tokens."""
    texts = _texts(sig_toks)
    extra = {"virtual": "virtual" in texts, "static": "static" in texts,
             "cc": next((t for t in texts if t in CALLCONV), None),
             "init": None}
    lp = _find(sig_toks, "(")
    if lp == -1:
        raise ParseError("method sig without parens")
    rp = _match_paren(sig_toks, lp)
    params = parse_params(sig_toks[lp + 1:rp], structs)
    extra["init"] = _parse_init_list(sig_toks[rp + 1:])
    head = [t for t in sig_toks[:lp] if t.text not in SPEC_WORDS and t.text != "declspec"]
    # remove __declspec(...) group remnants
    head = [t for t in head if t.text not in ("(", ")")]
    if not head:
        raise ParseError("empty method sig")
    # operator members: 'operator' plus everything after it is the
    # method name (operator new / operator delete / operator= /
    # operator[] / conversion operators).  Without this the trailing
    # 'new' is taken as the method name and 'operator' lands in the
    # return type, which kills the whole enclosing struct -- and
    # in-class operator new/delete are everywhere in this corpus.
    op_idx = next((i for i, t in enumerate(head) if t.text == "operator"),
                  None)
    if op_idx is not None:
        tail = head[op_idx + 1:]
        if not tail:
            raise ParseError("bare operator in method sig")
        opname = "operator " + "".join(t.text for t in tail)
        ret_toks = head[:op_idx]
        if not ret_toks:
            # conversion operator: the tail itself is the return type
            p = Parser(tail + [type("T", (), {"kind": "eof", "text": ""})()])
            p._structs = structs
            ret, nm = p.parse_type(structs)
            return opname, ret, params, "method", extra
        p = Parser(ret_toks + [type("T", (), {"kind": "eof", "text": ""})()])
        p._structs = structs
        ret, nm = p.parse_type(structs)
        if nm is not None:
            raise ParseError("method sig name confusion")
        return opname, ret, params, "method", extra
    name_tok = head[-1]
    is_dtor = len(head) >= 2 and head[-2].text == "~"
    name = name_tok.text
    ret_toks = head[:-2] if is_dtor else head[:-1]
    if is_dtor:
        return "~" + struct_name, None, params, "dtor", extra
    if name == struct_name:
        return name, None, params, "ctor", extra
    if not ret_toks:
        raise ParseError("method %s without return type" % name)
    p = Parser(ret_toks + [type("T", (), {"kind": "eof", "text": ""})()])
    p._structs = structs
    ret, nm = p.parse_type(structs)
    if nm is not None:
        raise ParseError("method sig name confusion")
    return name, ret, params, "method", extra


def parse_block(src, seed_structs=None):
    """Parse a canon block (or whole unit) into BlockInfo.

    seed_structs: optional {name: layout} of already-resolved structs
    used as layout context for definitions in src that depend on them
    (a definition inside src still wins over a seed of the same name)."""
    src = strip_preproc(src)
    toks = strip_pragma(strip_declspec(
        [t for t in lex(src) if t.kind != "eof"]))
    info = BlockInfo()
    # pass 0: struct names registry (for type parsing)
    for i, t in enumerate(toks):
        if t.text in ("struct", "class") and i + 1 < len(toks) and toks[i + 1].kind == "id":
            info.structs.setdefault(toks[i + 1].text, None)
    _seed_builtin_structs(info)
    if seed_structs:
        for k, v in seed_structs.items():
            if info.structs.get(k) is None:
                info.structs[k] = v
    items = split_top(toks)
    pending_structs = []
    info.errors = []
    for item in items:
        texts = _texts(item)
        if not texts:
            continue
        try:
            _parse_item(item, info, pending_structs)
        except ParseError as e:
            info.errors.append(str(e))
    # layout structs in dependency order (retry until fixpoint)
    for _ in range(10):
        progressed = False
        for name, raw, bases in list(pending_structs):
            try:
                st = parse_struct_body(name, raw, info, bases)
                cur = info.structs.get(name)
                if isinstance(cur, dict) and not cur.get("unresolved"):
                    st = _merge_struct_layouts(cur, st, info.structs)
                info.structs[name] = st
                pending_structs.remove((name, raw, bases))
                progressed = True
            except (ParseError, KeyError):
                pass
        if not pending_structs:
            break
        if not progressed:
            break
    for name, raw, bases in pending_structs:
        # leave a stub layout so users fail with a clear reason later,
        # unless a resolved layout for the name already exists
        cur = info.structs.get(name)
        if isinstance(cur, dict) and not cur.get("unresolved"):
            continue
        info.structs[name] = {"name": name, "fields": {}, "offsets": {},
                              "size": 0, "extent": 0, "align": 1, "methods": {},
                              "ctors": [], "has_bitfield": False,
                              "has_vtable": False, "bases": list(bases),
                              "base_offsets": {}, "own_fields": [],
                              "unresolved": True}
    info.structs = {k: v for k, v in info.structs.items() if v is not None}
    _seed_builtin_structs(info)
    return info


_SSE_BUILTINS = (("__m128", 16, 16), ("__m128i", 16, 16),
                 ("__m128d", 16, 16), ("__m64", 8, 8))


def _seed_builtin_structs(info):
    """Seed the compiler's SSE vector types when a unit uses but
    does not define them (the real headers define them as unions;
    the canon text usually just names them).  Fieldless 16/8-byte
    layouts: whole-value moves, parameters and returns work; member
    access still fails honestly where a body needs the union view
    and the unit did not provide one."""
    for nm, sz, al in _SSE_BUILTINS:
        cur = info.structs.get(nm)
        if cur is None or (isinstance(cur, dict) and cur.get("unresolved")):
            info.structs[nm] = {
                "name": nm, "fields": {}, "offsets": {}, "size": sz,
                "extent": sz, "align": al, "methods": {}, "ctors": [],
                "has_bitfield": False, "has_vtable": False, "bases": [],
                "base_offsets": {}, "own_fields": [],
                "builtin_seed": True}


def _merge_fn_table(dst, src):
    """Merge a namespace sub-block's function/method table into the
    enclosing one.  Per-function blocks re-declare the externs they
    use, so a plain dict update lets a later declaration-only entry
    erase a bodied definition registered earlier (the FUN_00455190
    case: one bodied definition, eight declarations in sibling
    blocks).  A bodied entry always wins."""
    for k, e in src.items():
        old = dst.get(k)
        if old is not None and old.get("body_toks") is not None \
                and e.get("body_toks") is None:
            continue
        dst[k] = e


def _parse_item(item, info, pending_structs):
    texts = _texts(item)
    # namespace: recurse
    if texts[0] == "namespace":
        brace = _find(item, "{")
        if brace == -1:
            return
        inner = item[brace + 1:-1] if texts[-1] == "}" else item[brace + 1:]
        sub = parse_block_tokens(inner)
        for k, st in sub.structs.items():
            cur = info.structs.get(k)
            if isinstance(cur, dict) and not cur.get("unresolved") \
                    and st.get("unresolved"):
                continue  # keep the resolved layout over a stub
            if isinstance(cur, dict) and not cur.get("unresolved") \
                    and isinstance(st, dict) and not st.get("unresolved"):
                info.structs[k] = _merge_struct_layouts(cur, st,
                                                        info.structs)
                continue
            info.structs[k] = st
        info.globals.update(sub.globals)
        _merge_fn_table(info.functions, sub.functions)
        _merge_fn_table(info.methods, sub.methods)
        return
    if texts[0] == "typedef":
        return  # typedefs ignored (rare in blocks); users fail clearly
    if texts[0] in ("struct", "class"):
        brace = _find(item, "{")
        name = item[1].text
        if brace == -1:
            return  # forward declaration
        body = item[brace + 1:-1] if texts[-1] in ("}", ";") else item[brace + 1:]
        if texts[-1] == ";":
            body = item[brace + 1:-2]
        # base classes: segment between the name and '{', after ':'
        bases = []
        colon = _find(item, ":", 1)
        if colon != -1 and colon < brace:
            seg = item[colon + 1:brace]
            seg_texts = _texts(seg)
            if "<" in seg_texts:
                bases = ["<template>"]
            else:
                group = []
                for t in seg:
                    if t.text == ",":
                        ids = [x.text for x in group if x.kind == "id"
                               and x.text not in ("public", "private",
                                                  "protected", "virtual")]
                        if ids:
                            bases.append(ids[-1])
                        group = []
                    else:
                        group.append(t)
                ids = [x.text for x in group if x.kind == "id"
                       and x.text not in ("public", "private", "protected",
                                          "virtual")]
                if ids:
                    bases.append(ids[-1])
        pending_structs.append((name, body, bases))
        return
    # function definition?
    brace = _find(item, "{")
    lp = _find(item, "(")
    if brace != -1 and lp != -1 and lp < brace:
        sig = item[:brace]
        body = item[brace:]
        _parse_function(sig, body, info)
        return
    if texts[-1] == ";":
        # declaration: function or variable
        if lp != -1:
            # could be function decl or function-pointer var; try function
            try:
                _parse_function(item[:-1], None, info)
                return
            except ParseError:
                pass
        _parse_global(item[:-1], info)
        return
    # variable definition with brace initializer, e.g. Tls x = {0};
    eq = _find(item, "=")
    if eq != -1:
        _parse_global(item[:eq], info)
        return
    raise ParseError("unparsed item: %s" % " ".join(texts[:8]))


def _merge_struct_layouts(a, b, structs_ctx):
    """Merge two resolved layouts of the same struct name (a unit --
    especially a merged f3blk file -- routinely defines the same
    class several times, once per block that uses it, with different
    subsets of its methods).  Fields union under the same rule the
    emitter's _union_layouts uses: a field NAME must keep one offset
    (and one width where its type spelling differs), but
    differently-named fields are independent byte views of the same
    storage and may overlap freely -- the strict no-overlap rule is
    kept only when either side packs bitfields.  Methods union with
    bodied entries winning.  On a genuine contradiction the richer
    layout (more methods, then more fields) is kept whole rather
    than mixing two different types."""
    if a is None or not isinstance(a, dict) or a.get("unresolved"):
        return b
    if b is None or not isinstance(b, dict) or b.get("unresolved"):
        return a

    def fsize(t):
        try:
            return type_size_align(t, structs_ctx)[0]
        except Exception:
            return None

    fields = dict(a["fields"])
    offsets = dict(a["offsets"])
    spans = []
    ok = True
    for f, t in fields.items():
        sz = fsize(t)
        if sz is None and repr(t) != repr(b["fields"].get(f)):
            ok = False
            break
        spans.append((offsets[f], sz, f))
    if ok:
        for f2, t2 in b["fields"].items():
            o2 = b["offsets"][f2]
            if f2 in fields:
                if offsets[f2] != o2 or repr(fields[f2]) != repr(t2):
                    s1, s2 = fsize(fields[f2]), fsize(t2)
                    if s1 is None or s2 is None or s1 != s2 \
                            or offsets[f2] != o2:
                        ok = False
                        break
                continue
            sz2 = fsize(t2)
            if sz2 is None:
                ok = False
                break
            if a.get("has_bitfield") or b.get("has_bitfield"):
                clash = False
                for (o1, s1, _f1) in spans:
                    if s1 is None:
                        continue
                    if o1 == o2:
                        if s1 != sz2:
                            clash = True
                            break
                    elif o1 < o2 + sz2 and o2 < o1 + s1:
                        clash = True
                        break
                if clash:
                    ok = False
                    break
            fields[f2] = t2
            offsets[f2] = o2
            spans.append((o2, sz2, f2))
    if not ok:
        ka = len(a.get("methods", {})) + len(a.get("ctors", []))
        kb = len(b.get("methods", {})) + len(b.get("ctors", []))
        if kb > ka:
            return b
        if ka > kb:
            return a
        return a if len(a["fields"]) >= len(b["fields"]) else b
    methods = dict(b.get("methods", {}))
    for mn, e in a.get("methods", {}).items():
        old = methods.get(mn)
        if old is not None and old.get("body_toks") is not None \
                and e.get("body_toks") is None:
            continue
        methods[mn] = e
    ctors = list(a.get("ctors", []))
    seen = {(tuple(p[0] for p in c["params"]),) for c in ctors}
    for c in b.get("ctors", []):
        k = (tuple(p[0] for p in c["params"]),)
        if k not in seen:
            ctors.append(c)
            seen.add(k)
    out = dict(a)
    out["fields"] = fields
    out["offsets"] = offsets
    out["methods"] = methods
    out["ctors"] = ctors
    out["size"] = max(a["size"], b["size"])
    out["extent"] = max(a.get("extent", 0), b.get("extent", 0))
    out["align"] = max(a["align"], b["align"])
    out["has_bitfield"] = a.get("has_bitfield") or b.get("has_bitfield")
    out["has_vtable"] = a.get("has_vtable") or b.get("has_vtable")
    bases = list(a.get("bases", []))
    for bb in b.get("bases", []):
        if bb not in bases:
            bases.append(bb)
    out["bases"] = bases
    boff = dict(b.get("base_offsets", {}))
    boff.update(a.get("base_offsets", {}))
    out["base_offsets"] = boff
    own = list(a.get("own_fields", []))
    for f in b.get("own_fields", []):
        if f not in own:
            own.append(f)
    out["own_fields"] = own
    return out


def parse_block_tokens(toks):
    src_toks = strip_pragma(strip_declspec(toks))
    info = BlockInfo()
    for i, t in enumerate(src_toks):
        if t.text in ("struct", "class") and i + 1 < len(src_toks) and src_toks[i + 1].kind == "id":
            info.structs.setdefault(src_toks[i + 1].text, None)
    _seed_builtin_structs(info)
    items = split_top(src_toks)
    pending = []
    info.errors = []
    for item in items:
        if not _texts(item):
            continue
        try:
            _parse_item(item, info, pending)
        except ParseError as e:
            info.errors.append(str(e))
    for _ in range(10):
        progressed = False
        for name, raw, bases in list(pending):
            try:
                st = parse_struct_body(name, raw, info, bases)
                cur = info.structs.get(name)
                if isinstance(cur, dict) and not cur.get("unresolved"):
                    st = _merge_struct_layouts(cur, st, info.structs)
                info.structs[name] = st
                pending.remove((name, raw, bases))
                progressed = True
            except (ParseError, KeyError):
                pass
        if not pending or not progressed:
            break
    for name, raw, bases in pending:
        cur = info.structs.get(name)
        if isinstance(cur, dict) and not cur.get("unresolved"):
            continue  # a resolved layout exists; never stub over it
        info.structs[name] = {"name": name, "fields": {}, "offsets": {},
                              "size": 0, "extent": 0, "align": 1, "methods": {},
                              "ctors": [], "has_bitfield": False,
                              "has_vtable": False, "bases": list(bases),
                              "base_offsets": {}, "own_fields": [],
                              "unresolved": True}
    info.structs = {k: v for k, v in info.structs.items() if v is not None}
    _seed_builtin_structs(info)
    return info


def _parse_function(sig_toks, body_toks, info):
    texts = _texts(sig_toks)
    lp = _find(sig_toks, "(")
    if lp == -1:
        raise ParseError("function sig without parens")
    rp = _match_paren(sig_toks, lp)
    params = parse_params(sig_toks[lp + 1:rp], info.structs)
    init = _parse_init_list(sig_toks[rp + 1:])
    head = sig_toks[:lp]
    # qualified name: last id (possibly Class::Name or ns::Name)
    ids = [i for i, t in enumerate(head) if t.kind == "id"]
    if not ids:
        raise ParseError("function without name")
    name_i = ids[-1]
    name = head[name_i].text
    owner = None
    is_dtor = False
    if name_i >= 3 and head[name_i - 1].text == "~" and head[name_i - 2].text == "::":
        owner = head[name_i - 3].text
        is_dtor = True
        name = "~" + name
        ret_end = name_i - 3
    elif name_i >= 2 and head[name_i - 1].text == "::":
        owner = head[name_i - 2].text
        ret_end = name_i - 2
    else:
        ret_end = name_i
    ret_toks = [t for t in head[:ret_end]
                if t.text not in SPEC_WORDS]
    # strip __declspec(thread) style groups from ret toks
    clean = []
    skip = 0
    for t in ret_toks:
        if skip:
            if t.text == "(":
                skip += 1
            elif t.text == ")":
                skip -= 1
            continue
        if t.text == "__declspec":
            skip = 1
            continue
        clean.append(t)
    entry = {"ret": None, "params": params, "body_toks": body_toks,
             "cc": next((t for t in texts if t in CALLCONV), None),
             "static": "static" in texts, "init": init}

    def put(table, key):
        # A bodied definition wins over a declaration-only entry for
        # the same key regardless of order: units assembled from blocks
        # routinely declare a function again after (or before) its
        # definition, and last-write-wins left defined functions
        # looking declaration-only to the extern resolver.
        old = table.get(key)
        if old is not None and old.get("body_toks") is not None \
                and entry["body_toks"] is None:
            return
        table[key] = entry

    if is_dtor:
        if owner is None:
            raise ParseError("destructor without owner")
        put(info.methods, (owner, name))
        return
    if owner is None and name in info.structs:
        entry["ret"] = None  # constructor at namespace scope
        put(info.methods, (name, name))
        return
    if not clean:
        if owner:
            entry["ret"] = None
            put(info.methods, (owner, name))
            return
        raise ParseError("function %s without return type" % name)
    p = Parser(clean + [type("T", (), {"kind": "eof", "text": ""})()])
    p._structs = info.structs
    ret, nm = p.parse_type(info.structs)
    if nm is not None:
        raise ParseError("function sig name confusion for %s" % name)
    entry["ret"] = ret
    if owner:
        put(info.methods, (owner, name))
    else:
        put(info.functions, name)


def _parse_global(decl_toks, info):
    texts = _texts(decl_toks)
    tls = "__declspec" in texts  # approx: thread declspec nearby
    is_extern = "extern" in texts
    clean = []
    skip = 0
    for t in decl_toks:
        if skip:
            if t.text == "(":
                skip += 1
            elif t.text == ")":
                skip -= 1
            continue
        if t.text == "__declspec":
            skip = 1
            continue
        if t.text in ("extern", "static"):
            continue
        clean.append(t)
    if not clean:
        return
    # extern "C" int ... -> leading string token
    clean = [t for t in clean if t.kind != "str"]
    p = Parser(clean + [type("T", (), {"kind": "eof", "text": ""})()])
    p._structs = info.structs
    ty, nm = p.parse_type(info.structs)
    if nm is None:
        raise ParseError("global without name: %s" % " ".join(texts[:8]))
    const = "const" in texts
    info.globals[nm] = (ty, const, tls, not is_extern)
    # additional declarators in the same statement: TYPE a, b;
    while p.i < len(p.toks) - 1:
        if p.eat(","):
            ty2, nm2 = p.parse_type_tail(ty)
            if nm2:
                info.globals[nm2] = (ty2, const, tls, not is_extern)
        else:
            break
