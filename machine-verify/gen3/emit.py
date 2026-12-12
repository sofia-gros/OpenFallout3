#!/usr/bin/env python3
"""Trace-preserving C++ -> Rust emitter for the modeled subset.

Model:
- All globals live in Env cells (byte vectors), loaded from harness SET data.
- All struct objects live in a byte fixture addressed by u32 offsets (Ptr);
  u32::MAX is the null pointer. Struct locals are bump-allocated in the
  fixture's reserved region.
- The diagnostic print sink (FUN_006195d0) is modeled by Env::print with the
  real format string (per adjudication, diagnostic strings are trace data).
- Any construct outside the model raises GenFail with a classified reason.
"""
import os
import re

from cpp import (ParseError, parse_body, is_int, is_float, is_scalar,
                 common_type, INT_RANK, FLOATS)
from decl import type_size_align

RUST_TYPE = {
    "bool": "bool", "char": "i8", "signed char": "i8", "unsigned char": "u8",
    "wchar_t": "u16", "short": "i16", "short int": "i16",
    "unsigned short": "u16", "unsigned short int": "u16",
    "int": "i32", "unsigned": "u32", "unsigned int": "u32",
    "long": "i32", "long int": "i32", "unsigned long": "u32",
    "unsigned long int": "u32", "long long": "i64",
    "unsigned long long": "u64", "float": "f32", "double": "f64",
    "long double": "f64", "size_t": "u32", "intptr_t": "i32",
    "uintptr_t": "u32", "void": "()",
}
PTR = ("ptr", None)  # pseudo-type for fixture pointers


class GenFail(Exception):
    def __init__(self, reason):
        super().__init__(reason)
        self.reason = reason


def rust_type(t):
    if t[0] == "x87f":
        # single-precision value in x87 register form (f64 carrier)
        return "f64"
    if t[0] == "prim":
        return RUST_TYPE[t[1]]
    if t[0] in ("ptr", "ref"):
        return "u32"
    if t[0] == "struct":
        return "u32"
    if t[0] == "array":
        return "u32"
    raise GenFail("no rust type for %r" % (t,))


def type_size(t, structs):
    if t[0] == "prim":
        return {"bool": 1, "char": 1, "signed char": 1, "unsigned char": 1,
                "wchar_t": 2, "short": 2, "short int": 2, "unsigned short": 2,
                "unsigned short int": 2, "int": 4, "unsigned": 4,
                "unsigned int": 4, "long": 4, "long int": 4, "unsigned long": 4,
                "unsigned long int": 4, "float": 4, "long long": 8,
                "unsigned long long": 8, "double": 8, "long double": 8,
                "size_t": 4, "intptr_t": 4, "uintptr_t": 4}[t[1]]
    if t[0] in ("ptr", "ref"):
        return 4
    s, _a = type_size_align(t, structs)
    return s


def _field_type_size(t, structs):
    try:
        return type_size(t, structs)
    except Exception:
        return 4 if t[0] in ("ptr", "ref", "func") else -1


def _field_type_compat(t1, t2, structs):
    """Two field types are merge-compatible when reads/writes through
    either view have identical fixture semantics: same size, and for
    primitives the same floatness / signedness."""
    if t1 == t2:
        return True
    if _field_type_size(t1, structs) != _field_type_size(t2, structs) \
            or _field_type_size(t1, structs) < 0:
        return False
    if t1[0] == "prim" and t2[0] == "prim":
        f1 = t1[1] in FLOATS
        f2 = t2[1] in FLOATS
        if f1 or f2:
            return f1 and f2
        r1 = INT_RANK.get(t1[1])
        r2 = INT_RANK.get(t2[1])
        if r1 is None or r2 is None:
            return False
        return r1[1] == r2[1]
    if t1[0] in ("ptr", "ref", "func") and t2[0] in ("ptr", "ref", "func"):
        return True
    if t1[0] == "array" and t2[0] == "array":
        return t1[2] == t2[2] and _field_type_compat(t1[1], t2[1], structs)
    if t1[0] == "struct" and t2[0] == "struct":
        return t1[1] == t2[1]
    return False


def _union_layout(cur, st2, structs):
    """Merge two resolved layouts of the same struct name into a union
    view, or return None when they genuinely contradict. Two blocks
    often describe the same object with different field *names* (one
    block's _pad is another's named pointers, unnamed slots get
    different synthetic names). The union is accepted only when the
    size and alignment agree, every same-named field agrees on offset
    and compatible type, every same-offset field pair agrees on size
    (filler _pad fields exempt), and at least one anchor (a shared
    name, or a compatible field at a shared offset) ties the two views
    to the same object. Anything else stays a conflict."""
    if cur["size"] != st2["size"] or cur["align"] != st2["align"]:
        return None
    if cur.get("bases") and st2.get("bases") \
            and cur["bases"] != st2["bases"]:
        return None
    anchor = False
    for f, t1 in cur["fields"].items():
        if f in st2["fields"]:
            if cur["offsets"][f] != st2["offsets"][f]:
                return None
            if not _field_type_compat(t1, st2["fields"][f], structs):
                return None
            anchor = True
    rev2 = {}
    for f, o in st2["offsets"].items():
        rev2.setdefault(o, []).append(f)
    for f, o in cur["offsets"].items():
        for g in rev2.get(o, []):
            if g == f or f.startswith("_pad") or g.startswith("_pad"):
                continue
            if _field_type_size(cur["fields"][f], structs) \
                    != _field_type_size(st2["fields"][g], structs):
                return None
            if _field_type_compat(cur["fields"][f], st2["fields"][g],
                                  structs):
                anchor = True
    if not anchor:
        return None
    merged = dict(cur)
    fields = dict(cur["fields"])
    offsets = dict(cur["offsets"])
    for f, t in st2["fields"].items():
        if f not in fields:
            fields[f] = t
            offsets[f] = st2["offsets"][f]
    merged["fields"] = fields
    merged["offsets"] = offsets
    own = list(cur.get("own_fields", []))
    merged["own_fields"] = own + [f for f in st2.get("own_fields", [])
                                  if f not in own]
    methods = dict(st2.get("methods", {}))
    methods.update(cur.get("methods", {}))
    merged["methods"] = methods
    if not merged.get("ctors") and st2.get("ctors"):
        merged["ctors"] = st2["ctors"]
    merged["has_vtable"] = bool(cur.get("has_vtable")
                                or st2.get("has_vtable"))
    return merged


def slug_from_string(s):
    words = re.findall(r"[A-Za-z]+", s)
    words = [w for w in words if w.upper() not in ("UNIMPLEMENTED",)]
    if not words:
        return None
    slug = "_".join(w.lower() for w in words[:3])
    return slug + "_format"


class GlobalBind:
    def __init__(self, idx, canon_name, ty, const, rust_name, kind):
        self.idx = idx
        self.canon_name = canon_name
        self.ty = ty
        self.const = const
        self.rust_name = rust_name
        self.kind = kind  # scalar|string|array|struct|ptr


class Emitter:
    def __init__(self, info, img=None):
        self.info = info
        self.img = img
        self.name_prefix = "g"
        self.globals = {}       # canon name -> GlobalBind
        self.global_list = []
        self.functions = {}     # canon fn name -> emitted rust fn name
        self.methods = {}       # (struct, method) -> rust fn name
        self.emitted = []       # rust code chunks
        self.counter = 0
        self.extern_resolver = None   # name -> (info, entry) for FUN_ callees
        self.method_resolver = None   # (owner, name, params) -> (info, entry, owner)
        self.home_info = None         # whole-file info of the target's unit
        self._sig_cache = {}
        self.fallback_globals = {}   # name -> (ty, const) bound on demand
        self._gcounts = {}
        self._extern_depth = 0
        self.fn_tokens = {}     # canon fn name -> small integer token
        self.dispatchers = {}   # repr(sig) -> (rust name, sig)
        self._extern_meta = {}  # (struct, method) -> (owner, static, params, ret)
        self.used = set()       # mechanism flags for coverage caching
        self._bind_globals()

    def _mark(self, flag):
        u = getattr(self, "used", None)
        if u is None:
            u = self.used = set()
        u.add(flag)

    # ---------------- globals ----------------
    def _bind_one(self, name, ty, const):
        if name in self.globals:
            return self.globals[name]
        idx = len(self.global_list)
        kind = "scalar"
        if ty[0] == "array":
            if ty[1] == ("prim", "char"):
                kind = "chararray"
            else:
                kind = "array"
        elif ty[0] == "ptr" and ty[1] == ("prim", "char"):
            kind = "string"
        elif ty[0] == "struct":
            kind = "struct"
        elif ty[0] == "ptr":
            kind = "ptr"
        rust_name = self._global_rust_name(name, ty, kind, self._gcounts)
        gb = GlobalBind(idx, name, ty, const, rust_name, kind)
        self.globals[name] = gb
        self.global_list.append(gb)
        return gb

    def _bind_globals(self):
        for name, (ty, const, _tls, _defined) in self.info.globals.items():
            self._bind_one(name, ty, const)

    def fn_token(self, name):
        if name not in self.fn_tokens:
            self.fn_tokens[name] = len(self.fn_tokens) + 1
        return self.fn_tokens[name]

    def _struct_sig(self, st):
        key = id(st)
        sig = self._sig_cache.get(key)
        if sig is None:
            sig = (st["size"], st["align"], sorted(
                (f, repr(st["fields"][f]), st["offsets"][f])
                for f in st["fields"]))
            self._sig_cache[key] = sig
        return sig

    # ---------------- cross-unit recursive generation ----------------
    def _merged_info(self, info2, primary_fn=None):
        """Merge another unit's BlockInfo into a view over the current
        one: the current block's structs win (a resolved struct whose
        layout differs between the blocks aborts the row), its globals
        are bound into this emitter, and its function/method tables are
        unioned in (the primary definition, if named, wins over a
        caller-side declaration)."""
        import decl as _decl
        merged = _decl.BlockInfo()
        merged.typedefs = dict(self.info.typedefs)
        merged.errors = []
        merged.structs = dict(self.info.structs)
        for sname, st2 in info2.structs.items():
            cur = merged.structs.get(sname)
            if cur is None:
                merged.structs[sname] = st2
            elif cur is st2:
                pass  # same layout object (shared parse): no conflict
            elif not cur.get("unresolved") and not st2.get("unresolved"):
                if self._struct_sig(cur) != self._struct_sig(st2):
                    ctx = dict(info2.structs)
                    ctx.update(self.info.structs)
                    uni = _union_layout(cur, st2, ctx)
                    if uni is None:
                        raise GenFail("extern struct conflict %s" % sname)
                    merged.structs[sname] = uni
            elif cur.get("unresolved") and not st2.get("unresolved"):
                merged.structs[sname] = st2
        merged.globals = dict(self.info.globals)
        for gname, g in info2.globals.items():
            if gname not in merged.globals:
                merged.globals[gname] = g
                self._bind_one(gname, g[0], g[1])
        merged.functions = dict(info2.functions)
        merged.functions.update(self.info.functions)
        if primary_fn is not None:
            merged.functions[primary_fn] = info2.functions[primary_fn]
        merged.methods = dict(info2.methods)
        merged.methods.update(self.info.methods)
        return merged

    def _emit_extern(self, name):
        """Emit a free-function callee whose definition lives in another
        canon unit, generated with a merged view of both blocks."""
        self._mark("extern")
        if name in self.functions:
            return self.functions[name]
        if self.extern_resolver is None:
            raise GenFail("unmodeled call %s" % name)
        if self._extern_depth >= 6:
            raise GenFail("unmodeled call %s (extern depth)" % name)
        info2, _entry = self.extern_resolver(name)
        merged = self._merged_info(info2, primary_fn=name)
        saved = self.info
        self.info = merged
        self._extern_depth += 1
        try:
            return self._emit_function(name)
        finally:
            self._extern_depth -= 1
            self.info = saved

    def _emit_method_extern(self, struct_name, meth_name, params_hint):
        """Emit a method/ctor/dtor whose definition lives in another
        canon unit (located and verified by the method resolver: the
        candidate's parameter types must equal the declaration's)."""
        self._mark("extern")
        key = (struct_name, meth_name)
        if key in self.methods:
            return self.methods[key]
        if self.method_resolver is None:
            raise GenFail("method declaration only: %s::%s"
                          % (struct_name, meth_name))
        if self._extern_depth >= 6:
            raise GenFail("method declaration only: %s::%s (extern depth)"
                          % (struct_name, meth_name))
        info2, entry2, owner2 = self.method_resolver(
            struct_name, meth_name, params_hint)
        return self._emit_method_resolved(struct_name, meth_name,
                                          info2, entry2, owner2)

    def _emit_method_resolved(self, struct_name, meth_name,
                              info2, entry2, owner2):
        key = (struct_name, meth_name)
        if key in self.methods:
            return self.methods[key]
        rust_name = "%s_m_%s_%d" % (
            self.name_prefix, re.sub(r"\W", "_", meth_name), self.counter)
        self.counter += 1
        self.methods[key] = rust_name
        self._extern_meta[key] = (owner2, bool(entry2.get("static")),
                                  entry2["params"], entry2["ret"])
        merged = self._merged_info(info2)
        saved = self.info
        self.info = merged
        self._extern_depth += 1
        try:
            body_text = " ".join(t.text for t in entry2["body_toks"])
            this_ty = None if entry2.get("static") else ("struct", owner2)
            self._emit_fn_body(rust_name, entry2["ret"], entry2["params"],
                               body_text, this_ty=this_ty,
                               init=entry2.get("init"), owner_name=owner2)
        finally:
            self._extern_depth -= 1
            self.info = saved
        return rust_name

    def _emit_home_function(self, name):
        """Emit a free-function callee defined in another block of the
        same unit file (its whole-file info is the emitter's home)."""
        if name in self.functions:
            return self.functions[name]
        if self._extern_depth >= 6:
            raise GenFail("unmodeled call %s (extern depth)" % name)
        merged = self._merged_info(self.home_info, primary_fn=name)
        saved = self.info
        self.info = merged
        self._extern_depth += 1
        try:
            return self._emit_function(name)
        finally:
            self._extern_depth -= 1
            self.info = saved

    def _probe_home_method(self, struct_name, meth_name):
        """(entry, owner) of a bodied method in the home (whole-file)
        info, or (None, None)."""
        if self.home_info is None:
            return None, None
        probe = Emitter.__new__(Emitter)
        probe.info = self.home_info
        e, owner, _v = probe._find_method(struct_name, meth_name)
        if e is not None and e["body_toks"] is not None:
            return e, owner
        return None, None

    def _try_home_method(self, struct_name, meth_name):
        e, owner = self._probe_home_method(struct_name, meth_name)
        if e is None:
            return None
        return self._emit_method_resolved(struct_name, meth_name,
                                          self.home_info, e, owner)

    # ---------------- indirect-call dispatch ----------------
    def dispatch_for(self, sig):
        """Rust name of the token-dispatch function for a function
        pointer signature ("func", ret, params). The dispatcher is
        emitted at module finalization from the module's token table."""
        key = repr(sig)
        if key not in self.dispatchers:
            name = "%s_disp_%d" % (self.name_prefix, self.counter)
            self.counter += 1
            self.dispatchers[key] = (name, sig)
        return self.dispatchers[key][0]

    def _finalize_dispatchers(self):
        """Emit token dispatchers for indirect calls. Targets are the
        canon functions this module uses as values (fn_tokens) whose
        signature matches; unresolved targets are emitted on demand
        (including cross-unit ones). An unknown token at runtime yields
        the zero return: such a value cannot come from this module's
        own code, only from case-supplied memory, and a canon call
        through it would diverge observably in the harness diff."""
        done = set()
        for _round in range(8):
            pending = [k for k in self.dispatchers if k not in done]
            if not pending:
                return
            for key in pending:
                done.add(key)
                name, sig = self.dispatchers[key]
                _f, ret, params = sig
                arms = []
                for canon_name, token in sorted(
                        self.fn_tokens.items(), key=lambda kv: kv[1]):
                    entry = self.info.functions.get(canon_name)
                    rust_fn = self.functions.get(canon_name)
                    if rust_fn is None and entry is not None \
                            and entry["body_toks"] is not None:
                        rust_fn = self._emit_function(canon_name)
                    if rust_fn is None and entry is None \
                            and re.fullmatch(r"FUN_[0-9a-fA-F]{8}",
                                             canon_name or "") \
                            and self.extern_resolver is not None:
                        try:
                            rust_fn = self._emit_extern(canon_name)
                            entry = self.extern_resolver(canon_name)[1]
                        except GenFail:
                            rust_fn = None
                    if rust_fn is None or entry is None:
                        continue
                    if [p[0] for p in entry["params"]] != list(params) \
                            or entry["ret"] != ret:
                        continue
                    argnames = ", ".join("a%d" % i for i in range(len(params)))
                    arms.append("        %d => %s(env%s)," % (
                        token, rust_fn, (", " + argnames) if argnames else ""))
                plist = ", ".join(
                    "a%d: %s" % (i, rust_type(p[0]))
                    for i, p in enumerate(params))
                ret_rs = "()" if ret is None else rust_type(ret)
                if ret is None or ret == ("prim", "void"):
                    zero = "()"
                elif ret[0] in ("ptr", "ref", "struct", "array"):
                    zero = "PTR_NULL"
                else:
                    zero = _zero(ret_rs)
                body = "\n".join(arms) if arms else ""
                self.emitted.append(
                    "pub fn %s(env: &mut Env, tok: u32%s) -> %s {\n"
                    "    match tok {\n%s\n        _ => %s,\n    }\n}\n"
                    % (name, (", " + plist) if plist else "", ret_rs,
                       body, zero))

    def _global_rust_name(self, name, ty, kind, counts):
        if kind in ("string", "chararray") and self.img is not None:
            m = re.search(r"([0-9a-fA-F]{8})$", name)
            if m:
                try:
                    s = self.img.cstr(int(m.group(1), 16))
                    slug = slug_from_string(s)
                    if slug:
                        return slug
                except Exception:
                    pass
            return "format_text"
        if kind == "scalar" and ty == ("prim", "bool"):
            base = "flag"
        elif kind == "scalar" and ty[0] == "prim":
            base = "value_" + RUST_TYPE[ty[1]]
        elif kind == "string":
            base = "format_text"
        elif kind == "array":
            base = "table"
        elif kind == "struct":
            base = "object"
        else:
            base = "pointer_value"
        n = counts.get(base, 0)
        counts[base] = n + 1
        return "%s_%d" % (base, n) if n else base

    # ---------------- top level ----------------
    def emit_target(self, target_name):
        """Emit the target function (and any in-block callees). Returns the
        full Rust module text."""
        self._emit_function(target_name)
        self._finalize_dispatchers()
        return "\n".join(self.emitted)

    def _emit_function(self, name):
        if name in self.functions:
            return self.functions[name]
        fn = self.info.functions.get(name)
        if fn is None:
            raise GenFail("callee not defined in block: %s" % name)
        if fn["body_toks"] is None:
            raise GenFail("callee declaration only: %s" % name)
        rust_name = "%s_fn_%d" % (self.name_prefix, self.counter)
        self.counter += 1
        self.functions[name] = rust_name
        body_text = " ".join(t.text for t in fn["body_toks"])
        self._emit_fn_body(rust_name, fn["ret"], fn["params"], body_text, this_ty=None)
        return rust_name

    def _find_method(self, struct_name, meth_name):
        """Locate a method across the declaration (struct body), the
        qualified-definition table, and base classes, in that order.
        Returns (entry, owner_struct, virtual_declared) or (None, None,
        False). An entry with a body is preferred over a declaration."""
        chain = []

        def walk(sn):
            st = self.info.structs.get(sn)
            if st is None or st.get("unresolved"):
                # The qualified-definition table is independent of the
                # struct layout: keep the name in the chain so a bodied
                # out-of-line definition is still found.
                chain.append((sn, None))
                return
            chain.append((sn, st))
            for b in st.get("bases", []):
                walk(b)

        walk(struct_name)
        virtual = False
        first = None
        for sn, st in chain:
            cand = []
            d = st["methods"].get(meth_name) if st is not None else None
            if d is not None:
                if d.get("virtual"):
                    virtual = True
                cand.append(d)
            q = self.info.methods.get((sn, meth_name))
            if q is not None:
                cand.append(q)
            if meth_name == sn:
                if st is not None:
                    cand.extend(st["ctors"])
                qc = self.info.methods.get((sn, sn))
                if qc is not None:
                    cand.append(qc)
            for c in cand:
                if first is None:
                    first = (c, sn)
                if c["body_toks"] is not None:
                    return c, sn, virtual
        if first is not None:
            return first[0], first[1], virtual
        return None, None, virtual

    def _base_offset(self, struct_name, target_base):
        """Byte offset of the target_base subobject inside struct_name,
        or None if target_base is not a base of it."""
        if struct_name == target_base:
            return 0
        st = self.info.structs.get(struct_name)
        if st is None or st.get("unresolved"):
            return None
        for b in st.get("bases", []):
            sub = self._base_offset(b, target_base)
            if sub is not None:
                return st.get("base_offsets", {}).get(b, 0) + sub
        return None

    def emit_method_target(self, struct_name, meth_name):
        """Emit a method/ctor/dtor as the generation target. Returns the
        full Rust module text."""
        self._emit_method(struct_name, meth_name)
        self._finalize_dispatchers()
        return "\n".join(self.emitted)

    def _emit_method(self, struct_name, meth_name):
        key = (struct_name, meth_name)
        if key in self.methods:
            return self.methods[key]
        st = self.info.structs.get(struct_name)
        if st is None or st.get("unresolved"):
            r = self._try_home_method(struct_name, meth_name)
            if r is not None:
                return r
            if self.method_resolver is not None:
                return self._emit_method_extern(struct_name, meth_name, None)
            raise GenFail("unresolved struct %s" % struct_name)
        m, owner, _virt = self._find_method(struct_name, meth_name)
        if m is None:
            r = self._try_home_method(struct_name, meth_name)
            if r is not None:
                return r
            if self.method_resolver is not None:
                return self._emit_method_extern(struct_name, meth_name, None)
            raise GenFail("method not defined: %s::%s" % (struct_name, meth_name))
        if m["body_toks"] is None:
            r = self._try_home_method(struct_name, meth_name)
            if r is not None:
                return r
            if self.method_resolver is not None:
                return self._emit_method_extern(
                    struct_name, meth_name,
                    [p[0] for p in m["params"]])
            raise GenFail("method declaration only: %s::%s"
                          % (struct_name, meth_name))
        rust_name = "%s_m_%s_%d" % (self.name_prefix, re.sub(r"\W", "_", meth_name), self.counter)
        self.counter += 1
        self.methods[key] = rust_name
        body_text = " ".join(t.text for t in m["body_toks"])
        this_ty = None if m.get("static") else ("struct", owner)
        self._emit_fn_body(rust_name, m["ret"], m["params"], body_text,
                           this_ty=this_ty, init=m.get("init"),
                           owner_name=owner)
        return rust_name

    def _emit_fn_body(self, rust_name, ret_ty, params, body_text, this_ty,
                      init=None, owner_name=None):
        body = parse_body(body_text, self.info.structs)
        assigned = _assigned_idents(body)

        def make_ctx():
            c = FnCtx(self, ret_ty, this_ty)
            pl = []
            if this_ty is not None:
                pl.append("this_: u32")
                c.locals["this"] = (("ptr", this_ty), "this_")
            for i, (pty, pname) in enumerate(params):
                if pty == ("vaargs",):
                    raise GenFail("variadic function definition")
                rn = self._local_name(pname, i)
                c.locals[pname if pname else "\0arg%d" % i] = (pty, rn)
                # a parameter the body assigns to needs a mutable
                # binding in Rust (canon parameters are ordinary
                # mutable locals)
                pl.append("%s%s: %s" % (
                    "mut " if pname in assigned else "", rn,
                    rust_type(pty)))
            return c, pl

        ctx, plist = make_ctx()
        ctx.out = []
        try:
            if os.environ.get("GEN2_FORCE_CFG") == "1":
                # evaluation only: force the CFG lowering for every
                # body so its output can be diffed against the
                # structured emitter's on identical harness cases
                raise GenFail("unsupported statement switch")
            if init is not None:
                if this_ty is None or owner_name is None:
                    raise GenFail("ctor init list on non-method")
                self._emit_ctor_init(ctx, owner_name, init)
            for st in body:
                ctx.stmt(st)
        except GenFail as e:
            if e.reason not in ("unsupported statement switch",
                                "unsupported statement goto",
                                "unsupported statement seh_finally"):
                raise
            # general fallback: control-flow-graph lowering (cfg.py)
            # re-emits the whole body; callee functions already emitted
            # during the failed structured attempt stay valid.
            self._mark("cfg")
            import cfg as cfgmod
            ctx, _pl = make_ctx()
            ctx.out = cfgmod.emit_function(self, ctx, body,
                                           init=init, owner_name=owner_name)
        ret_rs = "()" if ret_ty is None else rust_type(ret_ty)
        if ret_ty is not None and ret_ty != ("prim", "void"):
            if ret_ty[0] in ("ptr", "ref", "struct", "array"):
                ctx.out.append("return PTR_NULL;")
            else:
                ctx.out.append("return %s;" % _zero(ret_rs))
        code = "pub fn %s(env: &mut Env%s) -> %s {\n%s\n}\n" % (
            rust_name,
            (", " + ", ".join(plist)) if plist else "",
            ret_rs,
            "\n".join("    " + l for l in ctx.out))
        self.emitted.append(code)

    def _emit_ctor_init(self, ctx, owner_name, init):
        """Emit ctor member-initializer effects in declaration order
        (bases in declaration order, then own fields in declaration
        order), which is the order the canon binary performs them,
        regardless of the order written in the init list."""
        st = self.info.structs.get(owner_name)
        if st is None or st.get("unresolved"):
            raise GenFail("unresolved struct %s" % owner_name)
        init_map = {}
        for nm, args in init:
            if nm in init_map:
                raise GenFail("duplicate init for %s" % nm)
            init_map[nm] = args
        used = set()
        for b in st.get("bases", []):
            boff = st.get("base_offsets", {}).get(b, 0)
            this_rs = "this_" if boff == 0 else "(this_ + %d)" % boff
            if b in init_map:
                used.add(b)
                self._call_ctor(ctx, b, init_map[b], this_rs, "base %s" % b)
            else:
                self._default_ctor(ctx, b, this_rs)
        for fname in st.get("own_fields", []):
            fty = st["fields"][fname]
            off = st["offsets"][fname]
            this_rs = "this_" if off == 0 else "(this_ + %d)" % off
            if fname in init_map:
                used.add(fname)
                args = init_map[fname]
                if fty[0] == "struct":
                    self._call_ctor(ctx, fty[1], args, this_rs,
                                    "field %s" % fname)
                elif fty[0] == "array":
                    if args:
                        raise GenFail("array member init %s" % fname)
                elif fty[0] in ("ptr", "ref"):
                    if args is None:
                        pass
                    elif len(args) == 0:
                        ctx.out.append("env.set_fix::<u32>(%s, 0);" % this_rs)
                    else:
                        raise GenFail("pointer field init %s" % fname)
                else:  # prim
                    node = ("member", ("ident", "this"), fname, True)
                    _r, setter, _t = ctx._member_lvalue(node)
                    if args is None:
                        pass  # default-init: fixture content as-is
                    elif len(args) == 0:
                        ctx.out.append(setter(_zero(rust_type(fty))))
                    elif len(args) == 1:
                        nodes = _exprs_from_toklists(args, self.info.structs)
                        a_rs, a_ty = ctx.expr(nodes[0])
                        ctx.out.append(setter(ctx.conv(a_rs, a_ty, fty)))
                    else:
                        raise GenFail("scalar init with %d args: %s"
                                      % (len(args), fname))
            else:
                if fty[0] == "struct":
                    self._default_ctor(ctx, fty[1], this_rs)
        extra = set(init_map) - used
        if extra:
            raise GenFail("init list names unknown member %s"
                          % sorted(extra)[0])

    def _call_ctor(self, ctx, sname, args, this_rs, what):
        entry, owner, _v = self._find_method(sname, sname)
        if entry is None:
            if args:
                raise GenFail("init of %s: no ctor defined" % what)
            self._default_ctor(ctx, sname, this_rs)
            return
        if entry["body_toks"] is None:
            raise GenFail("init of %s: ctor declaration only" % what)
        arg_nodes = _exprs_from_toklists(args, self.info.structs) if args else []
        if len(arg_nodes) != len(entry["params"]):
            raise GenFail("init of %s: ctor arg count" % what)
        rust_fn = self._emit_method(owner, sname)
        call, _ = ctx._call_args(rust_fn, entry["params"], arg_nodes, None,
                                 this_rs=this_rs)
        ctx.out.append(call + ";")

    def _default_ctor(self, ctx, sname, this_rs):
        """Emit default construction of a subobject: the user default
        ctor when one is defined, otherwise recursion into bases and
        struct fields (the implicit default ctor's modeled effect)."""
        st = self.info.structs.get(sname)
        if st is None or st.get("unresolved"):
            raise GenFail("unresolved struct %s" % sname)
        has_user = bool(st["ctors"]) or (sname, sname) in self.info.methods
        if has_user:
            entry, owner, _v = self._find_method(sname, sname)
            if entry is None or entry["body_toks"] is None:
                if self.method_resolver is None and self.home_info is None:
                    raise GenFail("no default ctor body for %s" % sname)
                rust_fn = self._emit_method(sname, sname)
                _o2, _s2, params2, _r2 = self._extern_meta[(sname, sname)]
                if params2:
                    raise GenFail("no default ctor for %s" % sname)
                call, _ = ctx._call_args(rust_fn, params2, [], None,
                                         this_rs=this_rs)
                ctx.out.append(call + ";")
                return
            if entry["params"]:
                raise GenFail("no default ctor for %s" % sname)
            rust_fn = self._emit_method(owner, sname)
            call, _ = ctx._call_args(rust_fn, entry["params"], [], None,
                                     this_rs=this_rs)
            ctx.out.append(call + ";")
            return
        for b in st.get("bases", []):
            boff = st.get("base_offsets", {}).get(b, 0)
            sub = this_rs if boff == 0 else "(%s + %d)" % (
                this_rs[1:-1] if this_rs.startswith("(") else this_rs, boff)
            self._default_ctor(ctx, b, sub)
        for fname in st.get("own_fields", []):
            fty = st["fields"][fname]
            if fty[0] == "struct":
                off = st["offsets"][fname]
                sub = this_rs if off == 0 else "(%s + %d)" % (
                    this_rs[1:-1] if this_rs.startswith("(") else this_rs, off)
                self._default_ctor(ctx, fty[1], sub)

    def _local_name(self, pname, i):
        if not pname:
            return "arg%d" % i
        n = re.sub(r"\W", "_", pname)
        if n in ("type", "ref", "move", "loop", "match", "box", "crate", "self",
                  "Self", "fn", "let", "mut", "in", "for", "while", "if",
                  "else", "return", "break", "continue", "where", "use",
                  "pub", "mod", "struct", "enum", "impl", "trait", "const",
                  "static", "async", "await", "dyn", "gen", "env"):
            n = n + "_"
        return n


class FnCtx:
    def __init__(self, em, ret_ty, this_ty):
        self.em = em
        self.ret_ty = ret_ty
        self.this_ty = this_ty
        self.locals = {}   # canon name -> (type, rust name)
        self.out = []
        self.tmp = 0
        self.pending_default_return = False
        self.strlit_rs = {}   # rust Str::Lit(...) string -> decoded text

    def flush_default_return(self, ret_ty):
        pass

    def new_tmp(self):
        self.tmp += 1
        return "__t%d" % self.tmp

    # ---------------- type helpers ----------------
    def conv(self, expr_rs, from_ty, to_ty):
        """Emit expr_rs converted from from_ty to to_ty (C++ conversion)."""
        if from_ty == to_ty:
            return expr_rs
        if to_ty == ("prim", "bool"):
            if from_ty[0] in ("ptr", "ref"):
                return "(%s != PTR_NULL)" % expr_rs
            if is_float(from_ty) or from_ty[0] == "x87f":
                return "(%s != 0.0)" % expr_rs
            return "(%s != 0)" % expr_rs
        if from_ty == ("prim", "bool"):
            if is_float(to_ty):
                return "((%s) as %s)" % (expr_rs, rust_type(to_ty)) if False else \
                    "(if %s { 1.0 } else { 0.0 })" % expr_rs
            if is_int(to_ty):
                return "((%s) as %s)" % (expr_rs, rust_type(to_ty))
        if from_ty[0] == "x87f":
            # leaving x87 register form
            if to_ty == ("prim", "float"):
                return "(%s as f32)" % expr_rs
            if to_ty == ("prim", "double"):
                return expr_rs
            if is_int(to_ty):
                if to_ty == ("prim", "long long"):
                    return "env.x87_to_i64(%s)" % expr_rs
                return "(env.x87_to_i64(%s) as %s)" % (
                    expr_rs, rust_type(to_ty))
            raise GenFail("conversion %r -> %r" % (from_ty, to_ty))
        if to_ty[0] == "x87f":
            # entering x87 register form (single-precision value)
            if from_ty == ("prim", "float"):
                return "(%s as f64)" % expr_rs
            if from_ty == ("prim", "double"):
                return "((%s as f32) as f64)" % expr_rs
            if is_int(from_ty):
                return "env.r24((%s) as f64)" % expr_rs
            if from_ty == ("prim", "bool"):
                return "(if %s { 1.0 } else { 0.0 })" % expr_rs
            raise GenFail("conversion %r -> %r" % (from_ty, to_ty))
        if is_float(from_ty) and is_int(to_ty):
            # (int) casts of float/double values follow the canon
            # _ftol behavior: truncation toward zero and the integer
            # indefinite value on NaN/overflow (Rust `as` saturates
            # and maps NaN to 0 instead)
            v = "(%s as f64)" % expr_rs if from_ty == ("prim", "float") \
                else expr_rs
            if to_ty == ("prim", "long long"):
                return "env.x87_to_i64(%s)" % v
            return "(env.x87_to_i64(%s) as %s)" % (v, rust_type(to_ty))
        if is_scalar(from_ty) and is_scalar(to_ty):
            return "(%s as %s)" % (expr_rs, rust_type(to_ty))
        if from_ty[0] in ("ptr", "ref") and to_ty[0] in ("ptr", "ref"):
            return expr_rs
        if from_ty[0] == "array":
            return expr_rs
        if from_ty == ("strlit",) and to_ty == ("ptr", ("prim", "char")):
            m = re.fullmatch(r"Str::Global\((\d+)\)", expr_rs)
            if m:
                # a string global used as a char* value: its address in
                # the fixture (materialized object), not the Str handle
                gb = self.em.global_list[int(m.group(1))]
                sz = type_size(gb.ty, self.em.info.structs)
                return "env.obj_base(%d, %d)" % (gb.idx, sz)
            s = self.strlit_rs.get(expr_rs)
            if s is None:
                raise GenFail("conversion %r -> %r" % (from_ty, to_ty))
            raw = s.encode("latin-1", "replace") if all(
                ord(c) < 256 for c in s) else s.encode("utf-8")
            return "env.lit_str(&[%s])" % ", ".join(str(b) for b in raw)
        if from_ty[0] == "ref" and from_ty[1][0] == "prim" \
                and to_ty == from_ty[1]:
            # reading through a reference to a scalar
            return "(env.fix::<%s>(%s))" % (rust_type(to_ty), expr_rs)
        if to_ty[0] == "ref" and from_ty == to_ty[1]:
            return expr_rs
        if from_ty[0] == "struct" and to_ty == ("ptr", from_ty):
            return expr_rs
        if from_ty[0] == "funcname" and to_ty[0] in ("ptr", "ref"):
            # function designator used as a value: a stable per-module
            # token (never the original address; correspondence is the
            # harness layer's business)
            return "%d" % self.em.fn_token(from_ty[1])
        raise GenFail("conversion %r -> %r" % (from_ty, to_ty))

    def truthy(self, expr_rs, ty):
        if ty == ("prim", "bool"):
            return expr_rs
        return self.conv(expr_rs, ty, ("prim", "bool"))

    # ---------------- type-only inference (no emission) ----------------
    def typeof_expr(self, node):
        """Conservative type inference for pure expression forms; used
        for sizeof(expr), auto declarations and lvalue dispatch. Raises
        GenFail when the form is outside the pure subset."""
        k = node[0]
        if k == "num":
            return self._num(node[1])[1]
        if k == "str":
            return ("strlit",)
        if k == "chr":
            return ("prim", "int")
        if k == "bool":
            return ("prim", "bool")
        if k == "null":
            return ("ptr", ("prim", "void"))
        if k == "this":
            if self.this_ty is None:
                raise GenFail("typeof this")
            return ("ptr", self.this_ty)
        if k == "ident":
            name = node[1]
            if name in self.locals:
                return self.locals[name][0]
            if self.this_ty is not None:
                st = self.em.info.structs.get(self.this_ty[1])
                if st is not None and not st.get("unresolved") \
                        and name in st["fields"]:
                    return st["fields"][name]
            gb = self.em.globals.get(name)
            if gb is None and name in self.em.fallback_globals:
                gb = self.em.fallback_globals[name]
                return gb[0]
            if gb is not None:
                return gb.ty
            if name in self.em.info.functions:
                return ("funcname", name)
            raise GenFail("typeof unknown identifier %s" % name)
        if k == "cast":
            return node[1]
        if k == "member":
            o_ty = self.typeof_expr(node[1])
            if o_ty[0] in ("ptr", "ref") and o_ty[1] is not None \
                    and o_ty[1][0] == "struct":
                sname = o_ty[1][1]
            elif o_ty[0] == "struct":
                sname = o_ty[1]
            else:
                raise GenFail("typeof member on %r" % (o_ty,))
            st = self.em.info.structs.get(sname)
            if st is None or st.get("unresolved"):
                raise GenFail("unresolved struct %s" % sname)
            if node[2] not in st["fields"]:
                raise GenFail("no field %s in %s" % (node[2], sname))
            return st["fields"][node[2]]
        if k == "index":
            b_ty = self.typeof_expr(node[1])
            if b_ty[0] in ("ptr", "ref", "arrayref"):
                return b_ty[1]
            if b_ty[0] == "array":
                return b_ty[1]
            raise GenFail("typeof index on %r" % (b_ty,))
        if k == "un":
            op = node[1]
            e_ty = self.typeof_expr(node[2])
            if op == "*":
                if e_ty[0] in ("ptr", "ref"):
                    return e_ty[1]
                raise GenFail("typeof deref %r" % (e_ty,))
            if op == "&":
                return ("ptr", e_ty)
            if op == "!":
                return ("prim", "bool")
            return e_ty
        if k == "bin":
            op = node[1]
            if op in ("&&", "||", "<", ">", "<=", ">=", "==", "!="):
                return ("prim", "bool")
            l_ty = self.typeof_expr(node[2])
            r_ty = self.typeof_expr(node[3])
            if l_ty[0] in ("ptr", "ref"):
                return l_ty
            if is_scalar(l_ty) and is_scalar(r_ty):
                return common_type(l_ty, r_ty)
            raise GenFail("typeof bin %r %r" % (l_ty, r_ty))
        if k == "ternary":
            a_ty = self.typeof_expr(node[2])
            b_ty = self.typeof_expr(node[3])
            if is_scalar(a_ty) and is_scalar(b_ty):
                return common_type(a_ty, b_ty)
            return a_ty
        if k in ("sizeof_ty", "sizeof_expr"):
            return ("prim", "unsigned int")
        if k == "comma":
            return self.typeof_expr(node[1][-1])
        if k in ("pre", "post"):
            return self.typeof_expr(node[2] if k == "pre" else node[1])
        raise GenFail("typeof %s" % k)

    def typeof_lvalue(self, node):
        k = node[0]
        if k in ("ident", "member", "index"):
            return self.typeof_expr(node)
        if k == "un" and node[1] == "*":
            t = self.typeof_expr(node[2])
            if t[0] in ("ptr", "ref"):
                return t[1]
            raise GenFail("typeof deref lvalue")
        raise GenFail("typeof lvalue %s" % k)

    def addr_of_lvalue(self, node):
        """Fixture offset of an aggregate lvalue's storage."""
        k = node[0]
        if k == "ident":
            if node[1] in self.locals:
                ty, rn = self.locals[node[1]]
                if ty[0] in ("struct", "array"):
                    return rn
                raise GenFail("address of scalar local %s" % node[1])
            rs, _ty = self.expr(node)
            return rs
        if k == "member":
            rs, _ty = self._member(node, want_addr=True)
            return rs
        if k == "index":
            b_rs, b_ty = self.expr(node[1])
            i_rs, _i_ty = self.expr(node[2])
            if b_ty[0] in ("ptr", "ref"):
                elem = b_ty[1]
                sz = type_size(elem, self.em.info.structs)
                return "(%s + ((%s as u32) * %d))" % (b_rs, i_rs, sz)
            raise GenFail("address of index on %r" % (b_ty,))
        if k == "un" and node[1] == "*":
            rs, _ty = self.expr(node[2])
            return rs
        raise GenFail("address of lvalue %s" % k)

    def _pure(self, node):
        """Side-effect-free expression check (reads only)."""
        k = node[0]
        if k in ("num", "str", "chr", "bool", "null", "this", "ident",
                 "sizeof_ty", "sizeof_expr"):
            return True
        if k in ("cast", "un"):
            return self._pure(node[2])
        if k == "bin":
            return self._pure(node[2]) and self._pure(node[3])
        if k == "ternary":
            return all(self._pure(x) for x in node[1:4])
        if k == "member":
            return self._pure(node[1])
        if k == "index":
            return self._pure(node[1]) and self._pure(node[2])
        if k == "comma":
            return all(self._pure(x) for x in node[1])
        return False

    # ---------------- new / ctors ----------------
    def _ctor_call_on(self, sname, arg_nodes, this_rs):
        """Call the ctor of sname whose arity matches arg_nodes on the
        object at this_rs. Ambiguous overload sets abort the row."""
        entry, owner, _v = self.em._find_method(sname, sname)
        if entry is None:
            if arg_nodes:
                raise GenFail("no ctor defined for %s" % sname)
            self.em._default_ctor(self, sname, this_rs)
            return
        if entry["body_toks"] is None:
            if self.em.method_resolver is None \
                    and self.em.home_info is None:
                raise GenFail("ctor declaration only: %s" % sname)
            rust_fn = self.em._emit_method(sname, sname)
            _o2, _s2, params2, _r2 = self.em._extern_meta[(sname, sname)]
            if len(params2) != len(arg_nodes):
                raise GenFail("ctor overload mismatch for %s" % sname)
            call, _ = self._call_args(rust_fn, params2, arg_nodes, None,
                                      this_rs=this_rs)
            self.out.append(call + ";")
            return
        if len(entry["params"]) != len(arg_nodes):
            raise GenFail("ctor overload mismatch for %s" % sname)
        rust_fn = self.em._emit_method(owner, sname)
        call, _ = self._call_args(rust_fn, entry["params"], arg_nodes, None,
                                  this_rs=this_rs)
        self.out.append(call + ";")

    def _converting_ctor(self, a_rs, a_ty, sname, this_rs=None):
        """Materialize a struct value from a scalar via a one-argument
        ctor (C++ converting constructor). Returns the object offset."""
        entry, owner, _v = self.em._find_method(sname, sname)
        if entry is None or entry["body_toks"] is None \
                or len(entry["params"]) != 1:
            raise GenFail("conversion %r -> %r" % (a_ty, ("struct", sname)))
        st = self.em.info.structs.get(sname)
        if this_rs is None:
            this_rs = self.new_tmp()
            self.out.append("let %s: u32 = env.alloc(%d);"
                            % (this_rs, st["size"]))
        rust_fn = self.em._emit_method(owner, sname)
        pty = entry["params"][0][0]
        self.out.append("%s(env, %s, %s);" % (
            rust_fn, this_rs, self.conv(a_rs, a_ty, pty)))
        return this_rs

    def _new(self, node):
        _k, ty, placement, args, count = node
        structs = self.em.info.structs
        if placement is not None:
            if len(placement) != 1:
                raise GenFail("placement new with %d args" % len(placement))
            p_rs, p_ty = self.expr(placement[0])
            if ty[0] == "struct":
                if args is not None:
                    self._ctor_call_on(ty[1], args, p_rs)
                else:
                    self.em._default_ctor(self, ty[1], p_rs)
                return (p_rs, ("ptr", ty))
            return (self.conv(p_rs, p_ty, ("ptr", ty)), ("ptr", ty))
        if count is not None:
            c_rs, _c_ty = self.expr(count)
            esz = type_size(ty, structs)
            tmp = self.new_tmp()
            self.out.append("let %s: u32 = env.alloc((%s as usize) * %d);"
                            % (tmp, c_rs, esz))
            if ty[0] == "struct":
                self.out.append("for __i in 0..(%s as u32) {" % c_rs)
                self.em._default_ctor(
                    self, ty[1], "(%s + (__i * %d))" % (tmp, esz))
                self.out.append("}")
            return (tmp, ("ptr", ty))
        sz = type_size(ty, structs)
        tmp = self.new_tmp()
        self.out.append("let %s: u32 = env.alloc(%d);" % (tmp, sz))
        if ty[0] == "struct":
            if args is not None:
                self._ctor_call_on(ty[1], args, tmp)
            else:
                self.em._default_ctor(self, ty[1], tmp)
        elif args is not None:
            if len(args) == 1:
                a_rs, a_ty = self.expr(args[0])
                self.out.append("env.set_fix::<%s>(%s, %s);" % (
                    rust_type(ty), tmp, self.conv(a_rs, a_ty, ty)))
            elif len(args) == 0:
                self.out.append("env.set_fix::<%s>(%s, %s);" % (
                    rust_type(ty), tmp, _zero(rust_type(ty))))
            else:
                raise GenFail("new scalar with %d args" % len(args))
        return (tmp, ("ptr", ty))

    # ---------------- expressions ----------------
    def expr(self, node):
        """Returns (rust_string, cpp_type)."""
        k = node[0]
        if k == "num":
            return self._num(node[1])
        if k == "str":
            s = decode_c_string(node[1])
            rs = "Str::Lit(%s)" % rust_str_literal(s)
            self.strlit_rs[rs] = s
            return (rs, ("strlit",))
        if k == "comma":
            for e in node[1][:-1]:
                if e[0] in ("assign", "pre", "post", "call"):
                    self.expr(e)
                else:
                    rs, _t = self.expr(e)
                    self.out.append("let _ = %s;" % rs)
            return self.expr(node[1][-1])
        if k == "sizeof_ty":
            return ("%d" % type_size(node[1], self.em.info.structs),
                    ("prim", "unsigned int"))
        if k == "sizeof_expr":
            ty = self.typeof_expr(node[1])
            return ("%d" % type_size(ty, self.em.info.structs),
                    ("prim", "unsigned int"))
        if k == "new":
            return self._new(node)
        if k == "chr":
            v = decode_c_char(node[1])
            return ("%d" % v, ("prim", "int"))
        if k == "bool":
            return ("true" if node[1] else "false", ("prim", "bool"))
        if k == "null":
            return ("PTR_NULL", ("ptr", ("prim", "void")))
        if k == "this":
            if self.this_ty is None:
                raise GenFail("this outside method")
            return ("this_", ("ptr", self.this_ty))
        if k == "ident":
            return self._ident(node[1])
        if k == "cast":
            e_rs, e_ty = self.expr(node[2])
            return (self.conv(e_rs, e_ty, node[1]), node[1])
        if k == "bin":
            return self._bin(node)
        if k == "un":
            return self._un(node)
        if k == "pre":
            return self._incdec(node[2], node[1], pre=True)
        if k == "post":
            return self._incdec(node[1], node[2], pre=False)
        if k == "assign":
            return self._assign(node)
        if k == "ternary":
            c_rs, c_ty = self.expr(node[1])
            a_rs, a_ty = self.expr(node[2])
            b_rs, b_ty = self.expr(node[3])
            ct = common_type(a_ty, b_ty) if is_scalar(a_ty) and is_scalar(b_ty) else a_ty
            return ("(if %s { %s } else { %s })" % (
                self.truthy(c_rs, c_ty), self.conv(a_rs, a_ty, ct),
                self.conv(b_rs, b_ty, ct)), ct)
        if k == "call":
            return self._call(node)
        if k == "member":
            return self._member(node, want_addr=False)
        if k == "index":
            return self._index(node)
        raise GenFail("expression kind %s" % k)

    def _num(self, text):
        t = text
        suf = ""
        while t and t[-1] in "uUlLfF":
            suf = t[-1] + suf
            t = t[:-1]
        if t.lower().startswith("0x"):
            v = int(t, 16)
            if "u" in suf.lower():
                return ("%d as u32" % v if v < 2**31 else "%d" % v, ("prim", "unsigned int"))
            if v < 2**31:
                return ("%d" % v, ("prim", "int"))
            return ("%d" % v, ("prim", "long long"))
        if any(c in t for c in ".eE") and not t.lower().startswith("0x"):
            if "f" in suf.lower():
                return ("%sf32" % t, ("prim", "float"))
            return ("%sf64" % t, ("prim", "double"))
        v = int(t)
        if "u" in suf.lower():
            return ("%d" % v, ("prim", "unsigned int"))
        if "l" in suf.lower():
            return ("%d" % v, ("prim", "long long") if v >= 2**31 else ("prim", "long"))
        return ("%d" % v, ("prim", "int"))

    def _ident(self, name):
        if name in self.locals:
            ty, rn = self.locals[name]
            if ty[0] == "array":
                return (rn, ("ptr", ty[1]))  # fixture offset, decays to ptr
            return (rn, ty)
        if self.this_ty is not None:
            # implicit this: a bare member name denotes this->name
            st = self.em.info.structs.get(self.this_ty[1])
            if st is not None and not st.get("unresolved") \
                    and name in st["fields"]:
                return self._member_on("this_", ("ptr", self.this_ty),
                                       name, False)
        gb = self.em.globals.get(name)
        if gb is None and name in self.em.fallback_globals:
            ty, const = self.em.fallback_globals[name]
            gb = self.em._bind_one(name, ty, const)
        if gb is not None:
            if gb.kind == "scalar":
                return ("env.g::<%s>(%d)" % (rust_type(gb.ty), gb.idx), gb.ty)
            if gb.kind == "string":
                return ("Str::Global(%d)" % gb.idx, ("strlit",))
            if gb.kind in ("array", "chararray"):
                if gb.ty[1][0] == "struct":
                    # global array of structs: materialized in the fixture
                    sz = type_size(gb.ty, self.em.info.structs)
                    return ("env.obj_base(%d, %d)" % (gb.idx, sz),
                            ("ptr", gb.ty[1]))
                return ("ArrayRef(%d)" % gb.idx, ("arrayref", gb.ty[1]))
            if gb.kind == "struct":
                # struct globals are materialized into the fixture so
                # member access / method calls share the pointer model;
                # Env keeps cell reads coherent with the materialized copy.
                sz = type_size(gb.ty, self.em.info.structs)
                return ("env.obj_base(%d, %d)" % (gb.idx, sz), ("ptr", gb.ty))
            if gb.kind == "ptr":
                # pointer-valued global: the cell holds the pointer value
                # (supplied by the case / exe image); canon 0 maps to the
                # model null.
                return ("env.gptr(%d)" % gb.idx, gb.ty)
        if name in self.em.info.functions or name in self.em.info.structs:
            return (name, ("funcname", name))
        raise GenFail("unknown identifier %s" % name)

    def _bin(self, node):
        _k, op, ln, rn = node
        if op in ("&&", "||"):
            l_rs, l_ty = self.expr(ln)
            r_rs, r_ty = self.expr(rn)
            return ("(%s %s %s)" % (self.truthy(l_rs, l_ty), op,
                                    self.truthy(r_rs, r_ty)), ("prim", "bool"))
        l_rs, l_ty = self.expr(ln)
        r_rs, r_ty = self.expr(rn)
        if (l_ty[0] == "funcname" or r_ty[0] == "funcname") \
                and op in ("==", "!="):
            if l_ty[0] == "funcname":
                l_rs = "%d" % self.em.fn_token(l_ty[1])
            if r_ty[0] == "funcname":
                r_rs = "%d" % self.em.fn_token(r_ty[1])
            return ("(%s %s %s)" % (l_rs, op, r_rs), ("prim", "bool"))
        if l_ty[0] in ("ptr", "ref") or r_ty[0] in ("ptr", "ref"):
            if op in ("==", "!="):
                return ("(%s %s %s)" % (l_rs, op, r_rs), ("prim", "bool"))
            if op in ("<", ">", "<=", ">="):
                # ordering: the model's null must sort as canon's 0
                return ("(env.ptr_key(%s) %s env.ptr_key(%s))"
                        % (l_rs, op, r_rs), ("prim", "bool"))
            if op in ("+", "-") and is_int(r_ty) and l_ty[0] in ("ptr", "ref"):
                # pointer arithmetic scales by the pointee size and
                # treats the model's null as canon's 0 (env.ptr_add)
                pointee = l_ty[1]
                sz = 1 if pointee == ("prim", "void") \
                    or pointee[0] == "func" else \
                    type_size(pointee, self.em.info.structs)
                off = self.conv(r_rs, r_ty, ("prim", "long long"))
                if sz != 1:
                    off = "((%s) * %d)" % (off, sz)
                if op == "-":
                    off = "(-(%s))" % off
                return ("env.ptr_add(%s, %s)" % (l_rs, off), l_ty)
            if op == "+" and is_int(l_ty) and r_ty[0] in ("ptr", "ref"):
                pointee = r_ty[1]
                sz = 1 if pointee == ("prim", "void") \
                    or pointee[0] == "func" else \
                    type_size(pointee, self.em.info.structs)
                off = self.conv(l_rs, l_ty, ("prim", "long long"))
                if sz != 1:
                    off = "((%s) * %d)" % (off, sz)
                return ("env.ptr_add(%s, %s)" % (r_rs, off), r_ty)
            if op == "-" and l_ty[0] in ("ptr", "ref") \
                    and r_ty[0] in ("ptr", "ref"):
                pointee = l_ty[1]
                sz = 1 if pointee == ("prim", "void") \
                    or pointee[0] == "func" else \
                    type_size(pointee, self.em.info.structs)
                return ("(((env.ptr_key(%s) - env.ptr_key(%s)) / %d) as i32)"
                        % (l_rs, r_rs, sz), ("prim", "int"))
            raise GenFail("pointer op %s" % op)
        if not ((is_scalar(l_ty) or l_ty[0] == "x87f")
                and (is_scalar(r_ty) or r_ty[0] == "x87f")):
            raise GenFail("binary op on non-scalar %r %r" % (l_ty, r_ty))
        ct = common_type(
            ("prim", "float") if l_ty[0] == "x87f" else l_ty,
            ("prim", "float") if r_ty[0] == "x87f" else r_ty)
        if ct == ("prim", "float") and op in ("+", "-", "*", "/"):
            # single-precision arithmetic is evaluated in x87
            # register form (24-bit mantissa, full exponent range,
            # x87 NaN propagation) -- see Env::x87_*
            l_rs = self.conv(l_rs, l_ty, ("x87f",))
            r_rs = self.conv(r_rs, r_ty, ("x87f",))
            fn = {"+" : "x87_add", "-": "x87_sub",
                  "*": "x87_mul", "/": "x87_div"}[op]
            return ("env.%s(%s, %s)" % (fn, l_rs, r_rs), ("x87f",))
        if op in ("<", ">", "<=", ">=", "==", "!="):
            if ct == ("prim", "float"):
                l_rs = self.conv(l_rs, l_ty, ("x87f",))
                r_rs = self.conv(r_rs, r_ty, ("x87f",))
                return ("(%s %s %s)" % (l_rs, op, r_rs), ("prim", "bool"))
            return ("((%s as %s) %s (%s as %s))" % (
                l_rs, rust_type(ct), op, r_rs, rust_type(ct)), ("prim", "bool"))
        if op in ("<<", ">>"):
            pt = ct if is_int(l_ty) else ("prim", "int")
            if l_ty == ("prim", "bool"):
                pt = ("prim", "int")
            return ("((%s as %s) %s ((%s) as u32))" % (
                l_rs, rust_type(pt), op, r_rs), pt)
        if op in ("&", "|", "^", "%"):
            if not (is_int(ct)):
                raise GenFail("bitwise/mod on non-int")
            return ("((%s as %s) %s (%s as %s))" % (
                l_rs, rust_type(ct), op, r_rs, rust_type(ct)), ct)
        # arithmetic + - * /
        return ("((%s as %s) %s (%s as %s))" % (
            l_rs, rust_type(ct), op, r_rs, rust_type(ct)), ct)

    def _un(self, node):
        _k, op, en = node
        e_rs, e_ty = self.expr(en)
        if op == "-":
            if e_ty == ("prim", "bool"):
                e_rs, e_ty = self.conv(e_rs, e_ty, ("prim", "int")), ("prim", "int")
            if e_ty == ("prim", "float"):
                # negation in x87 register form (sign flip, as FCHS)
                return ("(-%s)" % self.conv(e_rs, e_ty, ("x87f",)),
                        ("x87f",))
            if is_int(e_ty) and INT_RANK[e_ty[1]][1] is False:
                return ("0%s.wrapping_sub(%s)" % (rust_type(e_ty), e_rs), e_ty)
            return ("(-%s)" % e_rs, e_ty)
        if op == "+":
            return (e_rs, e_ty)
        if op == "!":
            return ("(!%s)" % self.truthy(e_rs, e_ty), ("prim", "bool"))
        if op == "~":
            if not is_int(e_ty):
                raise GenFail("~ on non-int")
            return ("(!%s)" % e_rs, e_ty)
        if op == "*":
            if e_ty[0] not in ("ptr", "ref"):
                raise GenFail("deref of non-pointer %r" % (e_ty,))
            tgt = e_ty[1]
            if tgt[0] == "prim":
                return ("env.fix::<%s>(%s)" % (rust_type(tgt), e_rs), tgt)
            if tgt[0] == "struct":
                return (e_rs, ("ptr", tgt))
            if tgt[0] == "array":
                return (e_rs, ("ptr", tgt[1]))
            if tgt[0] in ("ptr", "ref", "func"):
                # pointer value stored in memory: a u32 in the fixture
                return ("env.fix::<u32>(%s)" % e_rs, tgt)
            raise GenFail("deref of %r" % (tgt,))
        if op == "&":
            return self._addr_of(en)
        raise GenFail("unary %s" % op)

    def _addr_of(self, node):
        # &global char -> Str handle
        if node[0] == "ident":
            if node[1] in self.locals:
                ty, rn = self.locals[node[1]]
                if ty[0] in ("struct", "array"):
                    return (rn, ("ptr", ty[1] if ty[0] == "array" else ty))
                raise GenFail("address of scalar local %s" % node[1])
            gb = self.em.globals.get(node[1])
            if gb is None and node[1] in self.em.fallback_globals:
                ty, const = self.em.fallback_globals[node[1]]
                gb = self.em._bind_one(node[1], ty, const)
            if gb is not None and gb.kind in ("string",):
                # &string-global: the materialized fixture address
                sz = type_size(gb.ty, self.em.info.structs)
                return ("env.obj_base(%d, %d)" % (gb.idx, sz),
                        ("ptr", ("prim", "char")))
            if gb is not None:
                # address of any other global: the object is materialized
                # in the fixture (Env keeps cell access coherent with it)
                sz = type_size(gb.ty, self.em.info.structs)
                elem = gb.ty[1] if gb.ty[0] == "array" else gb.ty
                return ("env.obj_base(%d, %d)" % (gb.idx, sz), ("ptr", elem))
            if self.this_ty is not None:
                st = self.em.info.structs.get(self.this_ty[1])
                if st is not None and not st.get("unresolved") \
                        and node[1] in st["fields"]:
                    rs, ty = self._member(
                        ("member", ("ident", "this"), node[1], True),
                        want_addr=True)
                    return (rs, ("ptr", ty))
            raise GenFail("address of global %s" % node[1])
        if node[0] == "member":
            rs, ty = self._member(node, want_addr=True)
            return (rs, ("ptr", ty))
        if node[0] == "un" and node[1] == "*":
            return self.expr(node[2])
        if node[0] == "index":
            # &arr[i] / &p[i]
            b_rs, b_ty = self.expr(node[1])
            i_rs, i_ty = self.expr(node[2])
            elem = None
            if b_ty[0] == "array":
                elem = b_ty[1]
            elif b_ty[0] in ("ptr", "ref"):
                elem = b_ty[1]
            if elem is None:
                raise GenFail("address of index on %r" % (b_ty,))
            sz = type_size(elem, self.em.info.structs)
            return ("(%s + ((%s as u32) * %d))" % (b_rs, i_rs, sz), ("ptr", elem))
        raise GenFail("address-of unsupported form")

    # ---- lvalues ----
    def lvalue(self, node):
        """Returns (getter_rs, setter_prefix_fn, type) where setter is a
        callable taking value_rs -> statement string."""
        k = node[0]
        if k == "ident":
            name = node[1]
            if name in self.locals:
                ty, rn = self.locals[name]
                if ty[0] in ("struct", "array"):
                    raise GenFail("assign to whole aggregate %s" % name)
                return (rn, lambda v: "%s = %s;" % (rn, v), ty)
            if self.this_ty is not None:
                st = self.em.info.structs.get(self.this_ty[1])
                if st is not None and not st.get("unresolved") \
                        and name in st["fields"]:
                    return self._member_lvalue(
                        ("member", ("ident", "this"), name, True))
            gb = self.em.globals.get(name)
            if gb is None and name in self.em.fallback_globals:
                ty, const = self.em.fallback_globals[name]
                gb = self.em._bind_one(name, ty, const)
            if gb is not None:
                if gb.const:
                    raise GenFail("assign to const global %s" % name)
                if gb.kind == "ptr":
                    return ("env.gptr(%d)" % gb.idx,
                            lambda v: "env.set_gptr(%d, %s);" % (gb.idx, v),
                            gb.ty)
                if gb.kind != "scalar":
                    raise GenFail("assign to non-scalar global %s" % name)
                rt = rust_type(gb.ty)
                return ("env.g::<%s>(%d)" % (rt, gb.idx),
                        lambda v: "env.set_g::<%s>(%d, %s);" % (rt, gb.idx, v),
                        gb.ty)
            raise GenFail("unknown lvalue %s" % name)
        if k == "un" and node[1] == "*":
            p_rs, p_ty = self.expr(node[2])
            if p_ty[0] not in ("ptr", "ref"):
                raise GenFail("deref assign non-pointer")
            tgt = p_ty[1]
            if tgt[0] in ("ptr", "ref", "func"):
                # pointer stored in memory: a u32 in the fixture
                return ("env.fix::<u32>(%s)" % p_rs,
                        lambda v: "env.set_fix::<u32>(%s, %s);" % (p_rs, v),
                        tgt)
            if tgt[0] != "prim":
                raise GenFail("deref assign non-scalar")
            rt = rust_type(tgt)
            return ("env.fix::<%s>(%s)" % (rt, p_rs),
                    lambda v: "env.set_fix::<%s>(%s, %s);" % (rt, p_rs, v), tgt)
        if k == "member":
            return self._member_lvalue(node)
        if k == "index":
            return self._index_lvalue(node)
        raise GenFail("not an lvalue: %s" % k)

    def _member(self, node, want_addr):
        _k, obj, field, arrow = node
        o_rs, o_ty = self.expr(obj)
        return self._member_on(o_rs, o_ty, field, want_addr)

    def _member_on(self, o_rs, o_ty, field, want_addr):
        # object base -> (base_kind, base_rs, struct_name)
        if o_ty[0] in ("ptr", "ref") and o_ty[1] is not None \
                and o_ty[1][0] == "struct":
            base_kind, base_rs, sname = "fix", o_rs, o_ty[1][1]
        elif o_ty[0] == "struct":
            # local struct value: o_rs is fixture offset variable
            base_kind, base_rs, sname = "fix", o_rs, o_ty[1]
        elif o_ty[0] == "cellobj":
            base_kind, base_rs, sname = "cell", o_rs, o_ty[1]
        else:
            raise GenFail("member access on %r" % (o_ty,))
        st = self.em.info.structs.get(sname)
        if st is None or st.get("unresolved"):
            raise GenFail("unresolved struct %s" % sname)
        if field not in st["fields"]:
            raise GenFail("no field %s in %s" % (field, sname))
        fty = st["fields"][field]
        off = st["offsets"][field]
        if want_addr:
            if base_kind == "fix":
                return ("(%s + %d)" % (base_rs, off), fty)
            raise GenFail("address of cell field")
        if fty[0] == "prim":
            rt = rust_type(fty)
            if base_kind == "fix":
                return ("env.fix::<%s>(%s + %d)" % (rt, base_rs, off), fty)
            return ("env.cell::<%s>(%s, %d)" % (rt, base_rs, off), fty)
        if fty[0] == "struct":
            if base_kind == "fix":
                return ("(%s + %d)" % (base_rs, off), ("ptr", fty))
            raise GenFail("sub-struct in cell object")
        if fty[0] == "array":
            if base_kind == "fix":
                return ("(%s + %d)" % (base_rs, off), ("ptr", fty[1]))
            raise GenFail("array field in cell object")
        if fty[0] in ("ptr", "ref"):
            if base_kind == "fix":
                return ("env.fix::<u32>(%s + %d)" % (base_rs, off), fty)
            return ("env.cell::<u32>(%s, %d)" % (base_rs, off), fty)
        raise GenFail("field type %r" % (fty,))

    def _member_lvalue(self, node):
        _k, obj, field, arrow = node
        o_rs, o_ty = self.expr(obj)
        if o_ty[0] in ("ptr", "ref") and o_ty[1] is not None \
                and o_ty[1][0] == "struct":
            base_kind, base_rs, sname = "fix", o_rs, o_ty[1][1]
        elif o_ty[0] == "struct":
            base_kind, base_rs, sname = "fix", o_rs, o_ty[1]
        elif o_ty[0] == "cellobj":
            base_kind, base_rs, sname = "cell", o_rs, o_ty[1]
        else:
            raise GenFail("member assign on %r" % (o_ty,))
        st = self.em.info.structs.get(sname)
        if st is None or st.get("unresolved"):
            raise GenFail("unresolved struct %s" % sname)
        if field not in st["fields"]:
            raise GenFail("no field %s in %s" % (field, sname))
        fty = st["fields"][field]
        if fty[0] not in ("prim", "ptr", "ref", "func"):
            raise GenFail("assign to non-scalar field")
        if fty[0] != "prim":
            # pointer/reference/function-pointer fields are stored as
            # a u32 in the fixture, exactly as on the read path
            off = st["offsets"][field]
            if base_kind == "fix":
                return ("env.fix::<u32>(%s + %d)" % (base_rs, off),
                        lambda v: "env.set_fix::<u32>(%s + %d, %s);"
                        % (base_rs, off, v), fty)
            return ("env.cell::<u32>(%s, %d)" % (base_rs, off),
                    lambda v: "env.set_cell::<u32>(%s, %d, %s);"
                    % (base_rs, off, v), fty)
        off = st["offsets"][field]
        rt = rust_type(fty)
        if base_kind == "fix":
            return ("env.fix::<%s>(%s + %d)" % (rt, base_rs, off),
                    lambda v: "env.set_fix::<%s>(%s + %d, %s);" % (rt, base_rs, off, v),
                    fty)
        return ("env.cell::<%s>(%s, %d)" % (rt, base_rs, off),
                lambda v: "env.set_cell::<%s>(%s, %d, %s);" % (rt, base_rs, off, v),
                fty)

    def _index(self, node):
        _k, base, idx = node
        b_rs, b_ty = self.expr(base)
        i_rs, i_ty = self.expr(idx)
        if b_ty[0] == "arrayref":
            gb_idx = int(re.match(r"ArrayRef\((\d+)\)", b_rs).group(1))
            elem = b_ty[1]
            if elem[0] != "prim":
                raise GenFail("array elem non-scalar")
            rt = rust_type(elem)
            sz = type_size(elem, self.em.info.structs)
            return ("env.cell::<%s>(%d, ((%s as u32) * %d) as usize)" % (
                rt, gb_idx, i_rs, sz), elem)
        if b_ty[0] in ("ptr", "ref"):
            elem = b_ty[1]
            if elem[0] == "prim":
                rt = rust_type(elem)
                sz = type_size(elem, self.em.info.structs)
                return ("env.fix::<%s>(%s + ((%s as u32) * %d))" % (
                    rt, b_rs, i_rs, sz), elem)
            if elem[0] == "struct":
                sz = type_size(elem, self.em.info.structs)
                return ("(%s + ((%s as u32) * %d))" % (b_rs, i_rs, sz),
                        ("ptr", elem))
            if elem[0] in ("ptr", "ref", "func"):
                sz = type_size(elem, self.em.info.structs)
                return ("env.fix::<u32>(%s + ((%s as u32) * %d))" % (
                    b_rs, i_rs, sz), elem)
            if elem[0] == "array":
                sz = type_size(elem, self.em.info.structs)
                return ("(%s + ((%s as u32) * %d))" % (b_rs, i_rs, sz),
                        ("ptr", elem[1]))
            raise GenFail("index elem %r" % (elem,))
        raise GenFail("index on %r" % (b_ty,))

    def _index_lvalue(self, node):
        _k, base, idx = node
        b_rs, b_ty = self.expr(base)
        i_rs, i_ty = self.expr(idx)
        if b_ty[0] == "arrayref":
            gb_idx = int(re.match(r"ArrayRef\((\d+)\)", b_rs).group(1))
            elem = b_ty[1]
            if elem[0] != "prim":
                raise GenFail("array elem non-scalar")
            rt = rust_type(elem)
            sz = type_size(elem, self.em.info.structs)
            off = "((%s as u32) * %d) as usize" % (i_rs, sz)
            return ("env.cell::<%s>(%d, %s)" % (rt, gb_idx, off),
                    lambda v: "env.set_cell::<%s>(%d, %s, %s);" % (rt, gb_idx, off, v),
                    elem)
        if b_ty[0] in ("ptr", "ref"):
            elem = b_ty[1]
            if elem[0] in ("ptr", "ref", "func"):
                sz = type_size(elem, self.em.info.structs)
                addr = "(%s + ((%s as u32) * %d))" % (b_rs, i_rs, sz)
                return ("env.fix::<u32>(%s)" % addr,
                        lambda v: "env.set_fix::<u32>(%s, %s);" % (addr, v),
                        elem)
            if elem[0] != "prim":
                raise GenFail("index assign elem %r" % (elem,))
            rt = rust_type(elem)
            sz = type_size(elem, self.em.info.structs)
            addr = "(%s + ((%s as u32) * %d))" % (b_rs, i_rs, sz)
            return ("env.fix::<%s>(%s)" % (rt, addr),
                    lambda v: "env.set_fix::<%s>(%s, %s);" % (rt, addr, v), elem)
        raise GenFail("index assign on %r" % (b_ty,))

    def _incdec(self, target, op, pre):
        get, set_stmt, ty = self.lvalue(target)
        if not is_scalar(ty) or ty[0] in ("ptr", "ref"):
            if ty[0] in ("ptr", "ref"):
                pointee = ty[1]
                sz = 1 if pointee == ("prim", "void") \
                    or pointee[0] == "func" else \
                    type_size(pointee, self.em.info.structs)
                delta = sz if op == "++" else -sz
                if pre:
                    s = "env.ptr_add(%s, %d)" % (get, delta)
                    self.out.append(set_stmt(s))
                    return (s, ty)
                tmp = self.new_tmp()
                self.out.append("let %s = %s;" % (tmp, get))
                self.out.append(set_stmt("env.ptr_add(%s, %d)" % (tmp, delta)))
                return (tmp, ty)
            raise GenFail("incdec on %r" % (ty,))
        one = "1.0" if is_float(ty) else "1"
        opch = "+" if op == "++" else "-"
        if pre:
            newv = "((%s) %s %s)" % (get, opch, one)
            self.out.append(set_stmt(newv))
            return (newv, ty)
        tmp = self.new_tmp()
        self.out.append("let %s = %s;" % (tmp, get))
        self.out.append(set_stmt("((%s) %s %s)" % (tmp, opch, one)))
        return (tmp, ty)

    def _assign(self, node):
        _k, op, lhs, rhs = node
        if op == "=":
            try:
                lt = self.typeof_lvalue(lhs)
            except GenFail:
                lt = None
            if lt is not None and lt[0] == "struct":
                # whole-struct assignment: a byte copy of the object
                # image, exactly the canon semantics
                dst = self.addr_of_lvalue(lhs)
                r_rs, r_ty = self.expr(rhs)
                if r_ty == lt or (r_ty[0] in ("ptr", "ref")
                                  and r_ty[1] == lt):
                    sz = type_size(lt, self.em.info.structs)
                    self.out.append("env.copy_bytes(%s, %s, %d);"
                                    % (dst, r_rs, sz))
                    return (dst, lt)
                if is_scalar(r_ty):
                    self._converting_ctor(r_rs, r_ty, lt[1], this_rs=dst)
                    return (dst, lt)
                raise GenFail("conversion %r -> %r" % (r_ty, lt))
        get, set_stmt, l_ty = self.lvalue(lhs)
        r_rs, r_ty = self.expr(rhs)
        if op == "=":
            v = self.conv(r_rs, r_ty, l_ty)
            tmp = self.new_tmp()
            self.out.append("let %s = %s;" % (tmp, v))
            self.out.append(set_stmt(tmp))
            return (tmp, l_ty)
        # compound: l = l <op> r computed in common type, converted back
        bop = op[:-1]
        fake = ("bin", bop, ("__raw", get, l_ty), ("__raw", r_rs, r_ty))
        val_rs, val_ty = self._bin_raw(fake)
        v = self.conv(val_rs, val_ty, l_ty)
        tmp = self.new_tmp()
        self.out.append("let %s = %s;" % (tmp, v))
        self.out.append(set_stmt(tmp))
        return (tmp, l_ty)

    def _bin_raw(self, node):
        _k, op, (__, l_rs, l_ty), (__, r_rs, r_ty) = node
        if not (is_scalar(l_ty) and is_scalar(r_ty)):
            raise GenFail("compound assign non-scalar")
        ct = common_type(l_ty, r_ty)
        if op in ("<<", ">>"):
            return ("((%s as %s) %s ((%s) as u32))" % (
                l_rs, rust_type(ct), op, r_rs), ct)
        return ("((%s as %s) %s (%s as %s))" % (
            l_rs, rust_type(ct), op, r_rs, rust_type(ct)), ct)

    # ---------------- calls ----------------
    def _call(self, node):
        _k, fexpr, args, _va = node
        # indirect call through a function pointer: the pointer value is
        # a token (for module-known functions) dispatched by a generated
        # per-signature dispatcher
        sig = None
        tok_rs = None
        if fexpr[0] == "un" and fexpr[1] == "*":
            try:
                t = self.typeof_expr(fexpr[2])
            except GenFail:
                t = None
            if t is not None and t[0] in ("ptr", "ref") \
                    and t[1][0] == "func":
                sig = t[1]
                tok_rs, _tt = self.expr(fexpr[2])
        elif fexpr[0] == "member":
            try:
                t = self.typeof_expr(fexpr)
            except GenFail:
                t = None
            if t is not None and t[0] == "ptr" and t[1][0] == "func":
                sig = t[1]
                tok_rs, _tt = self._member(fexpr, want_addr=False)
        elif fexpr[0] == "ident":
            try:
                t = self.typeof_expr(fexpr)
            except GenFail:
                t = None
            if t is not None and t[0] == "ptr" and t[1][0] == "func":
                sig = t[1]
                tok_rs, _tt = self.expr(fexpr)
        if sig is not None:
            disp = self.em.dispatch_for(sig)
            pairs = [(pty, None) for pty in sig[2]]
            return self._call_args(disp, pairs, args, sig[1],
                                   this_rs=tok_rs)
        # method call: fexpr is member
        if fexpr[0] == "member":
            return self._method_call(fexpr, args)
        if fexpr[0] != "ident":
            raise GenFail("call of non-function expression")
        name = fexpr[1]
        # functional cast: Type(args)
        if name in RUST_TYPE.values() or name in (
                "bool", "char", "short", "int", "long", "float", "double",
                "unsigned", "size_t"):
            raise GenFail("functional cast %s" % name)
        if name in self.em.info.structs:
            # functional construction Type(args): build a temporary
            # object in the fixture (the same representation as a
            # struct local) and run the matching ctor on it. Only the
            # case with a bodied ctor of matching arity is modeled;
            # anything else stays an explicit failure.
            st = self.em.info.structs[name]
            if st.get("unresolved"):
                raise GenFail("unresolved struct %s" % name)
            entry, owner, _v = self.em._find_method(name, name)
            if entry is not None and entry["body_toks"] is not None \
                    and len(entry["params"]) == len(args):
                rust_fn = self.em._emit_method(owner, name)
                params = entry["params"]
            else:
                try:
                    rust_fn = self.em._emit_method(name, name)
                except GenFail:
                    raise GenFail("struct construction %s" % name)
                meta = self.em._extern_meta.get((name, name))
                if meta is None or len(meta[2]) != len(args):
                    raise GenFail("struct construction %s" % name)
                params = meta[2]
            tmp = "__ctor_tmp_%d" % self.em.counter
            self.em.counter += 1
            call, _ = self._call_args(rust_fn, params, args, None,
                                      this_rs=tmp)
            rs = ("{ let %s: u32 = env.alloc(%d); %s; %s }"
                  % (tmp, st["size"], call, tmp))
            return (rs, ("struct", name))
        if name == "operator new":
            if len(args) != 1:
                raise GenFail("operator new with %d args" % len(args))
            a_rs, a_ty = self.expr(args[0])
            return ("env.alloc(%s as usize)" % self.conv(
                a_rs, a_ty, ("prim", "unsigned int")), ("ptr", ("prim", "void")))
        if name == "operator delete":
            if args:
                self.expr(args[0])
            return ("()", ("prim", "void"))
        fn = self.em.info.functions.get(name)
        if fn is None:
            # bare method call inside a method body: this->name(...)
            if self.this_ty is not None:
                m, owner, virt = self.em._find_method(self.this_ty[1], name)
                if m is not None:
                    if virt:
                        raise GenFail("virtual dispatch %s::%s"
                                      % (self.this_ty[1], name))
                    if m["body_toks"] is None \
                            and self.em.method_resolver is None \
                            and self.em.home_info is None:
                        raise GenFail("method declaration only: %s::%s"
                                      % (owner, name))
                    rust_fn = self.em._emit_method(self.this_ty[1], name)
                    if m["body_toks"] is None:
                        _o2, static2, _p, _r = self.em._extern_meta[
                            (self.this_ty[1], name)]
                        if static2:
                            return self._call_args(rust_fn, _p, args, _r)
                        boff = self.em._base_offset(self.this_ty[1], owner)
                        if boff is None:
                            raise GenFail("method owner not a base: %s" % owner)
                        this_rs = "this_" if boff == 0 else "(this_ + %d)" % boff
                        return self._call_args(rust_fn, _p, args, _r,
                                               this_rs=this_rs)
                    if m.get("static"):
                        return self._call_args(rust_fn, m["params"], args,
                                               m["ret"])
                    boff = self.em._base_offset(self.this_ty[1], owner)
                    if boff is None:
                        raise GenFail("method owner not a base: %s" % owner)
                    this_rs = "this_" if boff == 0 else "(this_ + %d)" % boff
                    return self._call_args(rust_fn, m["params"], args,
                                           m["ret"], this_rs=this_rs)
            r = self._intrinsic(name, args)
            if r is not None:
                return r
            if self.em.home_info is not None:
                hf = self.em.home_info.functions.get(name)
                if hf is not None and hf["body_toks"] is not None:
                    rust_fn = self.em._emit_home_function(name)
                    return self._call_args(rust_fn, hf["params"], args,
                                           hf["ret"])
            if re.fullmatch(r"FUN_[0-9a-fA-F]{8}", name or ""):
                entry = self.em.extern_resolver(name)[1] \
                    if self.em.extern_resolver else None
                if entry is not None:
                    rust_fn = self.em._emit_extern(name)
                    return self._call_args(rust_fn, entry["params"], args,
                                           entry["ret"])
            raise GenFail("unmodeled call %s" % name)
        params = fn["params"]
        if any(p[0] == ("vaargs",) for p in params):
            return self._print_call(name, args)
        if fn["body_toks"] is None:
            r = self._intrinsic(name, args)
            if r is not None:
                return r
            if self.em.home_info is not None:
                hf = self.em.home_info.functions.get(name)
                if hf is not None and hf["body_toks"] is not None:
                    rust_fn = self.em._emit_home_function(name)
                    return self._call_args(rust_fn, hf["params"], args,
                                           hf["ret"])
            if re.fullmatch(r"FUN_[0-9a-fA-F]{8}", name or "") \
                    and self.em.extern_resolver is not None:
                entry = self.em.extern_resolver(name)[1]
                rust_fn = self.em._emit_extern(name)
                return self._call_args(rust_fn, entry["params"], args,
                                       entry["ret"])
            raise GenFail("unmodeled call %s" % name)
        rust_fn = self.em._emit_function(name)
        return self._call_args(rust_fn, params, args, fn["ret"])

    def _intrinsic(self, name, args):
        """Exact models for a small set of CRT functions whose semantics
        are fully determined (no hidden state). Returns (rs, ty) or
        None when the name is not one of them."""
        if name in ("fabs", "fabsf"):
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            a_rs, a_ty = self.expr(args[0])
            if is_float(a_ty):
                return ("(%s).abs()" % a_rs, a_ty)
            if is_int(a_ty):
                v = self.conv(a_rs, a_ty, ("prim", "double"))
                return ("(%s).abs()" % v, ("prim", "double"))
            raise GenFail("unmodeled call %s" % name)
        if name == "strlen":
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            a_rs, a_ty = self.expr(args[0])
            if a_ty == ("strlit",):
                if a_rs in self.strlit_rs:
                    s = self.strlit_rs[a_rs]
                    raw = s.encode("latin-1", "replace") if all(
                        ord(c) < 256 for c in s) else s.encode("utf-8")
                    return ("%d" % len(raw), ("prim", "size_t"))
                m = re.fullmatch(r"Str::Global\((\d+)\)", a_rs)
                if m:
                    return ("env.cstr_len(%s)" % m.group(1), ("prim", "size_t"))
            if a_ty[0] == "arrayref" and a_ty[1] == ("prim", "char"):
                m = re.fullmatch(r"ArrayRef\((\d+)\)", a_rs)
                if m:
                    return ("env.cstr_len(%s)" % m.group(1), ("prim", "size_t"))
            if a_ty[0] in ("ptr", "ref") and a_ty[1] == ("prim", "char"):
                return ("env.fix_strlen(%s)" % a_rs, ("prim", "size_t"))
            raise GenFail("unmodeled call %s" % name)
        if name == "memset":
            if len(args) != 3:
                raise GenFail("unmodeled call %s" % name)
            d_rs, d_ty = self.expr(args[0])
            v_rs, _v_ty = self.expr(args[1])
            n_rs, _n_ty = self.expr(args[2])
            if d_ty[0] in ("ptr", "ref"):
                return ("env.fix_memset(%s, (%s as u8), %s as u32)"
                        % (d_rs, v_rs, n_rs), d_ty)
            if d_ty[0] == "arrayref":
                m = re.fullmatch(r"ArrayRef\((\d+)\)", d_rs)
                if m:
                    self.out.append("env.cell_memset(%s, (%s as u8), %s as u32);"
                                    % (m.group(1), v_rs, n_rs))
                    return (d_rs, d_ty)
            raise GenFail("unmodeled call %s" % name)
        if name in ("memcpy", "memmove"):
            if len(args) != 3:
                raise GenFail("unmodeled call %s" % name)
            d_rs, d_ty = self.expr(args[0])
            s_rs, s_ty = self.expr(args[1])
            n_rs, _n_ty = self.expr(args[2])
            if s_ty == ("strlit",):
                s_rs = self.conv(s_rs, s_ty, ("ptr", ("prim", "char")))
                s_ty = ("ptr", ("prim", "char"))
            if d_ty[0] in ("ptr", "ref") and s_ty[0] in ("ptr", "ref"):
                return ("env.fix_memcpy(%s, %s, %s as u32)"
                        % (d_rs, s_rs, n_rs), d_ty)
            raise GenFail("unmodeled call %s" % name)
        return None

    def _call_args(self, rust_fn, params, args, ret_ty, this_rs=None):
        if len(args) != len([p for p in params if p[0] != ("vaargs",)]):
            raise GenFail("arg count mismatch for %s" % rust_fn)
        parts = []
        pre = []    # statements executed before the call (block-expr wrap)
        post = []   # statements executed after the call (ditto)
        for (pty, _pn), a in zip(params, args):
            if pty[0] == "ref" and pty[1][0] == "prim":
                # implicit reference binding of a scalar argument
                try:
                    lt = self.typeof_lvalue(a)
                except GenFail:
                    lt = None
                if lt is not None and is_scalar(lt):
                    if a[0] == "ident" and a[1] in self.locals:
                        # scalar local: materialize in the fixture for
                        # the duration of the call, then copy back
                        _lty, rn = self.locals[a[1]]
                        tmp = self.new_tmp()
                        rt = rust_type(pty[1])
                        pre.append("let %s: u32 = env.alloc(%d);" % (
                            tmp, type_size(pty[1], self.em.info.structs)))
                        pre.append("env.set_fix::<%s>(%s, %s);" % (
                            rt, tmp, self.conv(rn, lt, pty[1])))
                        post.append("%s = env.fix::<%s>(%s);" % (rn, rt, tmp))
                        parts.append(tmp)
                        continue
                    a_rs, _t = self._addr_of(a)
                    parts.append(a_rs)
                    continue
                if not self._pure(a):
                    raise GenFail("ref binding of effectful temporary")
                a_rs, a_ty = self.expr(a)
                tmp = self.new_tmp()
                self.out.append("let %s: u32 = env.alloc(%d);" % (
                    tmp, type_size(pty[1], self.em.info.structs)))
                self.out.append("env.set_fix::<%s>(%s, %s);" % (
                    rust_type(pty[1]), tmp,
                    self.conv(a_rs, a_ty, pty[1])))
                parts.append(tmp)
                continue
            if pty[0] == "struct":
                a_rs, a_ty = self.expr(a)
                if a_ty == pty or (a_ty[0] in ("ptr", "ref")
                                   and a_ty[1] == pty):
                    parts.append(a_rs)
                    continue
                if is_scalar(a_ty):
                    parts.append(self._converting_ctor(a_rs, a_ty, pty[1]))
                    continue
                raise GenFail("conversion %r -> %r" % (a_ty, pty))
            a_rs, a_ty = self.expr(a)
            parts.append(self.conv(a_rs, a_ty, pty))
        call = "%s(env%s%s)" % (rust_fn, ", " if (parts or this_rs) else "",
                                ", ".join(([this_rs] if this_rs else []) + parts))
        if pre or post:
            call = "({ %s let __cr = %s; %s __cr })" % (
                " ".join(pre), call, " ".join(post))
        return (call, ret_ty if ret_ty is not None else ("prim", "void"))

    def _print_call(self, name, args):
        if name.upper() != "FUN_006195D0":
            raise GenFail("unmodeled variadic call %s" % name)
        if len(args) < 1:
            raise GenFail("print without format")
        f_rs, f_ty = self.expr(args[0])
        m = re.match(r"ArrayRef\((\d+)\)", f_rs)
        if m:
            f_rs = "Str::Global(%s)" % m.group(1)
            f_ty = ("strlit",)
        if f_ty != ("strlit",) and not (f_ty[0] == "ptr" and f_ty[1] == ("prim", "char")):
            raise GenFail("print format not a string")
        if len(args) < 2:
            raise GenFail("print without value argument")
        v_rs, v_ty = self.expr(args[1])
        if not (is_float(v_ty) or is_int(v_ty)):
            raise GenFail("print value arg type %r" % (v_ty,))
        v64 = self.conv(v_rs, v_ty, ("prim", "double"))
        self.out.append("env.print(%s, %s);" % (f_rs, v64))
        return ("()", ("prim", "void"))

    def _method_call(self, fexpr, args):
        _k, obj, meth, _arrow = fexpr
        o_rs, o_ty = self.expr(obj)
        # resolve object struct name + base kind
        if o_ty[0] in ("ptr", "ref") and o_ty[1] is not None \
                and o_ty[1][0] == "struct":
            sname, base = o_ty[1][1], o_rs
        elif o_ty[0] == "struct":
            sname, base = o_ty[1], o_rs
        elif o_ty[0] == "cellobj":
            raise GenFail("method call on global object %s" % meth)
        else:
            raise GenFail("method call on %r" % (o_ty,))
        st = self.em.info.structs.get(sname)
        if st is None or st.get("unresolved"):
            if self.em.method_resolver is None \
                    and self.em.home_info is None:
                raise GenFail("unresolved struct %s" % sname)
            rust_fn = self.em._emit_method(sname, meth)
            owner2, static2, _p, _r = self.em._extern_meta[(sname, meth)]
            if static2:
                return self._call_args(rust_fn, _p, args, _r)
            boff = self.em._base_offset(sname, owner2)
            if boff is None:
                raise GenFail("method owner not a base: %s" % owner2)
            this_rs = base if boff == 0 else "(%s + %d)" % (base, boff)
            return self._call_args(rust_fn, _p, args, _r, this_rs=this_rs)
        if meth in st["fields"]:
            raise GenFail("function-pointer field call %s" % meth)
        m, owner, virt = self.em._find_method(sname, meth)
        if m is None:
            if self.em.method_resolver is None \
                    and self.em.home_info is None:
                raise GenFail("unmodeled method %s::%s" % (sname, meth))
            rust_fn = self.em._emit_method(sname, meth)
            owner2, static2, _p, _r = self.em._extern_meta[(sname, meth)]
            if static2:
                return self._call_args(rust_fn, _p, args, _r)
            boff = self.em._base_offset(sname, owner2)
            if boff is None:
                raise GenFail("method owner not a base: %s" % owner2)
            this_rs = base if boff == 0 else "(%s + %d)" % (base, boff)
            return self._call_args(rust_fn, _p, args, _r, this_rs=this_rs)
        if virt:
            raise GenFail("virtual dispatch %s::%s" % (sname, meth))
        if m["body_toks"] is None:
            if self.em.method_resolver is None \
                    and self.em.home_info is None:
                raise GenFail("method declaration only: %s::%s" % (owner, meth))
            rust_fn = self.em._emit_method(sname, meth)
            _o2, static2, _p, _r = self.em._extern_meta[(sname, meth)]
            if static2:
                return self._call_args(rust_fn, _p, args, _r)
            boff = self.em._base_offset(sname, owner)
            if boff is None:
                raise GenFail("method owner not a base: %s" % owner)
            this_rs = base if boff == 0 else "(%s + %d)" % (base, boff)
            return self._call_args(rust_fn, _p, args, _r, this_rs=this_rs)
        rust_fn = self.em._emit_method(sname, meth)
        if m.get("static"):
            return self._call_args(rust_fn, m["params"], args, m["ret"])
        boff = self.em._base_offset(sname, owner)
        if boff is None:
            raise GenFail("method owner not a base: %s" % owner)
        this_rs = base if boff == 0 else "(%s + %d)" % (base, boff)
        return self._call_args(rust_fn, m["params"], args, m["ret"],
                               this_rs=this_rs)

    # ---------------- statements ----------------
    def stmt(self, node):
        k = node[0]
        if k == "block":
            self.out.append("{")
            for s in node[1]:
                self.stmt(s)
            self.out.append("}")
            return
        if k == "expr":
            e = node[1]
            if e[0] in ("assign", "pre", "post", "call"):
                self.expr(e)
            else:
                rs, _ty = self.expr(e)
                self.out.append("let _ = %s;" % rs)
            return
        if k == "decl":
            for (nm, ty, init) in node[1]:
                self._decl(nm, ty, init)
            return
        if k == "return":
            if node[1] is None:
                self.out.append("return;")
                return
            e_rs, e_ty = self.expr(node[1])
            if self.ret_ty is None:
                self.out.append("let _ = %s;" % e_rs)
                self.out.append("return;")
                return
            self.out.append("return %s;" % self.conv(e_rs, e_ty, self.ret_ty))
            return
        if k == "if":
            c_rs, c_ty = self.expr(node[1])
            self.out.append("if %s {" % self.truthy(c_rs, c_ty))
            self.stmt(node[2])
            if node[3] is not None:
                self.out.append("} else {")
                self.stmt(node[3])
            self.out.append("}")
            return
        if k == "while":
            c_rs, c_ty = self.expr(node[1])
            self.out.append("while %s {" % self.truthy(c_rs, c_ty))
            self.stmt(node[2])
            self.out.append("}")
            return
        if k == "dowhile":
            self.out.append("loop {")
            self.stmt(node[1])
            c_rs, c_ty = self.expr(node[2])
            self.out.append("if !(%s) { break; }" % self.truthy(c_rs, c_ty))
            self.out.append("}")
            return
        if k == "for":
            _k, init, cond, inc, body = node
            if inc is not None and _has_continue(body):
                # a C continue in a for body runs the increment before
                # re-testing; the while lowering would skip it, so
                # rewrite this loop's continues into (inc; continue).
                # With no increment, plain continue is already exact.
                body = _rewrite_continue(body, inc)
            self.out.append("{")
            if init is not None:
                self.stmt(init)
            c_rs = "true"
            if cond is not None:
                c_rs, c_ty = self.expr(cond)
                c_rs = self.truthy(c_rs, c_ty)
            self.out.append("while %s {" % c_rs)
            self.stmt(body)
            if inc is not None:
                if inc[0] in ("assign", "pre", "post", "call"):
                    self.expr(inc)
                else:
                    rs, _t = self.expr(inc)
                    self.out.append("let _ = %s;" % rs)
            self.out.append("}")
            self.out.append("}")
            return
        if k == "break":
            self.out.append("break;")
            return
        if k == "continue":
            self.out.append("continue;")
            return
        if k in ("switch", "goto", "try", "label", "case", "default",
                 "seh_finally", "seh_except"):
            raise GenFail("unsupported statement %s" % k)
        raise GenFail("statement kind %s" % k)

    def _decl(self, nm, ty, init):
        rn = self.em._local_name(nm, len(self.locals))
        if ty == ("auto",):
            # type inferred from the initializer (evaluated before the
            # local is registered, as the initializer cannot see it)
            if init is None or init[0] == "ctorinit":
                raise GenFail("auto declaration form")
            a_rs, a_ty = self.expr(init)
            if is_scalar(a_ty) or a_ty[0] in ("ptr", "ref"):
                self.locals[nm] = (a_ty, rn)
                rt = rust_type(a_ty)
                self.out.append("let mut %s: %s = %s;"
                                % (rn, rt, self.conv(a_rs, a_ty, a_ty)))
                return
            if a_ty[0] == "struct" or (a_ty[0] in ("ptr", "ref")
                                       and a_ty[1][0] == "struct"):
                sty = a_ty if a_ty[0] == "struct" else a_ty[1]
                self.locals[nm] = (sty, rn)
                st = self.em.info.structs.get(sty[1])
                if st is None or st.get("unresolved"):
                    raise GenFail("unresolved struct local %s" % sty[1])
                self.out.append("let %s: u32 = env.alloc(%d);"
                                % (rn, st["size"]))
                self.out.append("env.copy_bytes(%s, %s, %d);"
                                % (rn, a_rs, st["size"]))
                return
            raise GenFail("auto declaration type %r" % (a_ty,))
        self.locals[nm] = (ty, rn)
        if ty[0] == "struct":
            st = self.em.info.structs.get(ty[1])
            if st is None or st.get("unresolved"):
                raise GenFail("unresolved struct local %s" % ty[1])
            self.out.append("let %s: u32 = env.alloc(%d);" % (rn, st["size"]))
            if init is not None:
                if init[0] == "ctorinit":
                    rust_fn = self.em._emit_method(ty[1], ty[1])
                    parts = []
                    if (ty[1], ty[1]) in self.em._extern_meta:
                        params2 = self.em._extern_meta[(ty[1], ty[1])][2]
                        ctor = {"params": params2}
                    else:
                        bodied = [c for c in st["ctors"]
                                  if c["body_toks"] is not None]
                        ctor = None
                        for c in bodied:
                            if len(c["params"]) == len(init[1]):
                                ctor = c
                                break
                        if ctor is None and bodied:
                            ctor = bodied[0]
                        if ctor is None and st["ctors"]:
                            ctor = st["ctors"][0]
                    if ctor is None:
                        raise GenFail("no ctor for %s" % ty[1])
                    for (pty, _pn), a in zip(ctor["params"], init[1]):
                        a_rs, a_ty = self.expr(a)
                        parts.append(self.conv(a_rs, a_ty, pty))
                    self.out.append("%s(env, %s%s);" % (
                        rust_fn, rn, (", " + ", ".join(parts)) if parts else ""))
                else:
                    # copy initialization from another object / value
                    a_rs, a_ty = self.expr(init)
                    if a_ty == ty or (a_ty[0] in ("ptr", "ref")
                                      and a_ty[1] == ty):
                        self.out.append("env.copy_bytes(%s, %s, %d);"
                                        % (rn, a_rs, st["size"]))
                    elif is_scalar(a_ty):
                        self._converting_ctor(a_rs, a_ty, ty[1], this_rs=rn)
                    else:
                        raise GenFail("struct local init form")
            return
        if ty[0] == "array":
            sz = type_size(ty, self.em.info.structs)
            self.out.append("let %s: u32 = env.alloc(%d);" % (rn, sz))
            if init is not None:
                raise GenFail("array local init")
            return
        rt = rust_type(ty)
        if init is None:
            self.out.append("let mut %s: %s = %s;" % (rn, rt, _zero(rt)))
        elif init[0] == "ctorinit":
            if len(init[1]) != 1:
                raise GenFail("scalar ctor init args")
            a_rs, a_ty = self.expr(init[1][0])
            self.out.append("let mut %s: %s = %s;" % (rn, rt, self.conv(a_rs, a_ty, ty)))
        else:
            a_rs, a_ty = self.expr(init)
            self.out.append("let mut %s: %s = %s;" % (rn, rt, self.conv(a_rs, a_ty, ty)))


def _assigned_idents(stmts):
    """Names of plain identifiers assigned anywhere in a statement
    list (assignments and ++/--), for `mut` parameter detection."""
    out = set()

    def visit(n):
        if isinstance(n, tuple):
            if n and n[0] == "assign" and len(n) >= 3:
                t = n[2]
                if isinstance(t, tuple) and t and t[0] == "ident":
                    out.add(t[1])
            if n and n[0] in ("pre", "post") and len(n) > 2:
                t = n[2]
                if isinstance(t, tuple) and t and t[0] == "ident":
                    out.add(t[1])
            for c in n[1:]:
                visit(c)
        elif isinstance(n, list):
            for c in n:
                visit(c)

    for s in stmts:
        visit(s)
    return out


def _exprs_from_toklists(tok_lists, structs):
    """Parse ctor init-list argument token lists into expression ASTs."""
    from cpp import Parser, lex
    nodes = []
    for toks in tok_lists:
        text = " ".join(t.text for t in toks)
        p = Parser(lex(text))
        p._structs = structs
        node = p.parse_expr()
        if p.peek().kind != "eof":
            raise GenFail("init arg trailing tokens: %s" % text[:40])
        nodes.append(node)
    return nodes


def _zero(rt):
    return {"f32": "0.0", "f64": "0.0", "bool": "false"}.get(rt, "0")


def _rewrite_continue(node, inc):
    """Rewrite continue statements that target the enclosing for loop
    into { inc; continue; }. Descends through blocks and ifs only;
    a nested loop's continues are its own and are left alone."""
    if isinstance(node, list):
        return [_rewrite_continue(x, inc) for x in node]
    if not isinstance(node, tuple) or not node:
        return node
    k = node[0]
    if k == "continue":
        return ("block", [("expr", inc), ("continue",)])
    if k == "block":
        return ("block", [_rewrite_continue(s, inc) for s in node[1]])
    if k == "if":
        return ("if", node[1], _rewrite_continue(node[2], inc),
                _rewrite_continue(node[3], inc) if node[3] is not None
                else None)
    return node


def _has_continue(node):
    if isinstance(node, tuple):
        if node and node[0] == "continue":
            return True
        if node and node[0] in ("while", "dowhile", "for"):
            return False  # inner loop's continue is its own
        return any(_has_continue(x) for x in node[1:])
    if isinstance(node, list):
        return any(_has_continue(x) for x in node)
    return False


def decode_c_string(tok_text):
    body = tok_text[1:-1]
    out = []
    i = 0
    while i < len(body):
        c = body[i]
        if c == "\\" and i + 1 < len(body):
            n = body[i + 1]
            mp = {"n": "\n", "t": "\t", "r": "\r", "0": "\0", "\\": "\\",
                  '"': '"', "'": "'", "a": "\a", "b": "\b", "f": "\f", "v": "\v"}
            if n in mp:
                out.append(mp[n])
                i += 2
            elif n == "x":
                j = i + 2
                h = ""
                while j < len(body) and body[j] in "0123456789abcdefABCDEF":
                    h += body[j]
                    j += 1
                out.append(chr(int(h, 16)))
                i = j
            else:
                out.append(n)
                i += 2
        else:
            out.append(c)
            i += 1
    return "".join(out)


def decode_c_char(tok_text):
    s = tok_text
    if s.startswith("L"):
        s = s[1:]
    body = s[1:-1]
    if body.startswith("\\"):
        d = decode_c_string('"' + body + '"')
        return ord(d[0]) if d else 0
    return ord(body[0])


def rust_str_literal(s):
    out = []
    for ch in s:
        if ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif ord(ch) < 0x20 or ord(ch) == 0x7F:
            out.append("\\u{%x}" % ord(ch))
        else:
            out.append(ch)
    return '"%s"' % "".join(out)
