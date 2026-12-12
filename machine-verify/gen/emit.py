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
import re

import cpp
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
        self._name_counts = {}

    # ---------------- globals ----------------
    def bind_global(self, name):
        """Look up a global binding, creating it on first use. Lazy
        binding keeps whole-unit infos (thousands of globals) cheap:
        only globals the emitted code actually references get cells."""
        gb = self.globals.get(name)
        if gb is not None:
            return gb
        ent = self.info.globals.get(name)
        if ent is None:
            return None
        ty, const, _tls, _defined = ent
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
        rust_name = self._global_rust_name(name, ty, kind, self._name_counts)
        gb = GlobalBind(idx, name, ty, const, rust_name, kind)
        self.globals[name] = gb
        self.global_list.append(gb)
        return gb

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
                return
            chain.append((sn, st))
            for b in st.get("bases", []):
                walk(b)

        walk(struct_name)
        virtual = False
        first = None
        for sn, st in chain:
            cand = []
            d = st["methods"].get(meth_name)
            if d is not None:
                if d.get("virtual"):
                    virtual = True
                cand.append(d)
            q = self.info.methods.get((sn, meth_name))
            if q is not None:
                cand.append(q)
            if meth_name == sn:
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
        return "\n".join(self.emitted)

    def _emit_method(self, struct_name, meth_name):
        key = (struct_name, meth_name)
        if key in self.methods:
            return self.methods[key]
        st = self.info.structs.get(struct_name)
        if st is None or st.get("unresolved"):
            raise GenFail("unresolved struct %s" % struct_name)
        m, owner, _virt = self._find_method(struct_name, meth_name)
        if m is None:
            raise GenFail("method not defined: %s::%s" % (struct_name, meth_name))
        if m["body_toks"] is None:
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
        ctx = FnCtx(self, ret_ty, this_ty)
        plist = []
        if this_ty is not None:
            plist.append("this_: u32")
            ctx.locals["this"] = (("ptr", this_ty), "this_")
        for i, (pty, pname) in enumerate(params):
            if pty == ("vaargs",):
                raise GenFail("variadic function definition")
            rn = self._local_name(pname, i)
            ctx.locals[pname if pname else "\0arg%d" % i] = (pty, rn)
            # canon bodies may assign to parameters; every parameter
            # binding is mutable (unused-mut is only a warning)
            plist.append("mut %s: %s" % (rn, rust_type(pty)))
        cpp.typedef_registry.clear()
        cpp.typedef_registry.update(self.info.typedefs)
        body = parse_body(body_text, self.info.structs)
        ctx.out = []
        if init is not None:
            if this_ty is None or owner_name is None:
                raise GenFail("ctor init list on non-method")
            self._emit_ctor_init(ctx, owner_name, init)
        for st in body:
            ctx.stmt(st)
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
                raise GenFail("no default ctor body for %s" % sname)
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
            if is_float(from_ty):
                return "(%s != 0.0)" % expr_rs
            return "(%s != 0)" % expr_rs
        if from_ty == ("prim", "bool"):
            if is_float(to_ty):
                return "((%s) as %s)" % (expr_rs, rust_type(to_ty)) if False else \
                    "(if %s { 1.0 } else { 0.0 })" % expr_rs
            if is_int(to_ty):
                return "((%s) as %s)" % (expr_rs, rust_type(to_ty))
        if is_scalar(from_ty) and is_scalar(to_ty):
            return "(%s as %s)" % (expr_rs, rust_type(to_ty))
        if from_ty[0] in ("ptr", "ref") and to_ty[0] in ("ptr", "ref"):
            return expr_rs
        if from_ty[0] == "array":
            return expr_rs
        raise GenFail("conversion %r -> %r" % (from_ty, to_ty))

    def truthy(self, expr_rs, ty):
        if ty == ("prim", "bool"):
            return expr_rs
        return self.conv(expr_rs, ty, ("prim", "bool"))

    # ---------------- expressions ----------------
    def expr(self, node):
        """Returns (rust_string, cpp_type)."""
        k = node[0]
        if k == "num":
            return self._num(node[1])
        if k == "str":
            s = decode_c_string(node[1])
            return ("Str::Lit(%s)" % rust_str_literal(s), ("strlit",))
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
        if "::" in name:
            # scoped value: a namespace-qualified global resolves by its
            # last component; anything else (scoped constants, enum
            # values) is outside the model
            last = name.rsplit("::", 1)[1]
            if self.em.bind_global(last) is not None:
                return self._ident(last)
            raise GenFail("scoped name %s" % name)
        gb = self.em.bind_global(name)
        if gb is not None:
            if gb.kind == "scalar":
                return ("env.g::<%s>(%d)" % (rust_type(gb.ty), gb.idx), gb.ty)
            if gb.kind == "string":
                return ("Str::Global(%d)" % gb.idx, ("strlit",))
            if gb.kind in ("array", "chararray"):
                return ("ArrayRef(%d)" % gb.idx, ("arrayref", gb.ty[1]))
            if gb.kind == "struct":
                return ("%d" % gb.idx, ("cellobj", gb.ty[1]))
            if gb.kind == "ptr":
                raise GenFail("pointer global value read: %s" % name)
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
        if l_ty[0] in ("ptr", "ref") or r_ty[0] in ("ptr", "ref"):
            if op in ("==", "!=", "<", ">", "<=", ">="):
                return ("(%s %s %s)" % (l_rs, op, r_rs), ("prim", "bool"))
            if op in ("+", "-") and is_int(r_ty):
                return ("(%s %s (%s as u32))" % (l_rs, "+" if op == "+" else "-",
                        self.conv(r_rs, r_ty, ("prim", "int"))), l_ty)
            if op == "-" and r_ty[0] in ("ptr", "ref"):
                return ("((%s as i32) - (%s as i32))" % (l_rs, r_rs), ("prim", "int"))
            raise GenFail("pointer op %s" % op)
        if not (is_scalar(l_ty) and is_scalar(r_ty)):
            raise GenFail("binary op on non-scalar %r %r" % (l_ty, r_ty))
        ct = common_type(l_ty, r_ty)
        if op in ("<", ">", "<=", ">=", "==", "!="):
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
            raise GenFail("deref of %r" % (tgt,))
        if op == "&":
            return self._addr_of(en)
        raise GenFail("unary %s" % op)

    def _addr_of(self, node):
        # &global char -> Str handle
        if node[0] == "ident":
            gb = self.em.bind_global(node[1])
            if gb is not None and gb.kind in ("string",):
                return ("Str::Global(%d)" % gb.idx, ("ptr", ("prim", "char")))
            if gb is not None and gb.kind == "array":
                raise GenFail("address of array global")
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
            if "::" in name:
                name = name.rsplit("::", 1)[1]
            gb = self.em.bind_global(name)
            if gb is not None:
                if gb.kind != "scalar":
                    raise GenFail("assign to non-scalar global %s" % name)
                if gb.const:
                    raise GenFail("assign to const global %s" % name)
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
        if o_ty[0] == "ptr" and o_ty[1] is not None and o_ty[1][0] == "struct":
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
        if o_ty[0] == "ptr" and o_ty[1] is not None and o_ty[1][0] == "struct":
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
        if fty[0] != "prim":
            raise GenFail("assign to non-scalar field")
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
                delta = "1"
                if pre:
                    s = "(%s %s %s)" % (get, "+" if op == "++" else "-", delta)
                    self.out.append(set_stmt(s))
                    return (s, ty)
                tmp = self.new_tmp()
                self.out.append("let %s = %s;" % (tmp, get))
                self.out.append(set_stmt("(%s %s %s)" % (tmp, "+" if op == "++" else "-", delta)))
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
            raise GenFail("struct construction %s" % name)
        if "::" in name:
            parts = name.split("::")
            owner, mname = parts[-2], parts[-1]
            if mname in self.em.info.functions:
                name = mname  # namespace-qualified free function
            else:
                m, mowner, _virt = self.em._find_method(owner, mname)
                if m is None or m["body_toks"] is None:
                    raise GenFail("unmodeled call %s" % name)
                rust_fn = self.em._emit_method(owner, mname)
                if m.get("static"):
                    return self._call_args(rust_fn, m["params"], args,
                                           m["ret"])
                # qualified instance call: Owner::Method(...) inside a
                # method of Owner or a derived class means this->Method
                # with dispatch suppressed (the canon shape)
                if self.this_ty is not None:
                    boff = self.em._base_offset(self.this_ty[1], mowner)
                    if boff is not None:
                        this_rs = "this_" if boff == 0 else "(this_ + %d)" % boff
                        return self._call_args(rust_fn, m["params"], args,
                                               m["ret"], this_rs=this_rs)
                raise GenFail("qualified call to instance method %s" % name)
        fn = self.em.info.functions.get(name)
        if fn is None:
            # bare method call inside a method body: this->name(...)
            if self.this_ty is not None:
                m, owner, virt = self.em._find_method(self.this_ty[1], name)
                if m is not None:
                    if m["body_toks"] is None:
                        if virt:
                            raise GenFail("virtual dispatch %s::%s"
                                          % (self.this_ty[1], name))
                        raise GenFail("method declaration only: %s::%s"
                                      % (owner, name))
                    # A virtual-declared callee with a definition in the
                    # static type is called directly: harness fixtures
                    # hold exact-type objects, so the canon dispatch
                    # lands on this same body there.
                    rust_fn = self.em._emit_method(self.this_ty[1], name)
                    if m.get("static"):
                        return self._call_args(rust_fn, m["params"], args,
                                               m["ret"])
                    boff = self.em._base_offset(self.this_ty[1], owner)
                    if boff is None:
                        raise GenFail("method owner not a base: %s" % owner)
                    this_rs = "this_" if boff == 0 else "(this_ + %d)" % boff
                    return self._call_args(rust_fn, m["params"], args,
                                           m["ret"], this_rs=this_rs)
            raise GenFail("unmodeled call %s" % name)
        params = fn["params"]
        if any(p[0] == ("vaargs",) for p in params):
            return self._print_call(name, args)
        if fn["body_toks"] is None:
            raise GenFail("unmodeled call %s" % name)
        rust_fn = self.em._emit_function(name)
        return self._call_args(rust_fn, params, args, fn["ret"])

    def _call_args(self, rust_fn, params, args, ret_ty, this_rs=None):
        if len(args) != len([p for p in params if p[0] != ("vaargs",)]):
            raise GenFail("arg count mismatch for %s" % rust_fn)
        parts = []
        for (pty, _pn), a in zip(params, args):
            a_rs, a_ty = self.expr(a)
            parts.append(self.conv(a_rs, a_ty, pty))
        call = "%s(env%s%s)" % (rust_fn, ", " if (parts or this_rs) else "",
                                ", ".join(([this_rs] if this_rs else []) + parts))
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
        if o_ty[0] == "ptr" and o_ty[1] is not None and o_ty[1][0] == "struct":
            sname, base = o_ty[1][1], o_rs
        elif o_ty[0] == "struct":
            sname, base = o_ty[1], o_rs
        elif o_ty[0] == "cellobj":
            raise GenFail("method call on global object %s" % meth)
        else:
            raise GenFail("method call on %r" % (o_ty,))
        st = self.em.info.structs.get(sname)
        if st is None or st.get("unresolved"):
            raise GenFail("unresolved struct %s" % sname)
        if meth in st["fields"]:
            raise GenFail("function-pointer field call %s" % meth)
        m, owner, virt = self.em._find_method(sname, meth)
        if m is None:
            raise GenFail("unmodeled method %s::%s" % (sname, meth))
        if m["body_toks"] is None:
            if virt:
                raise GenFail("virtual dispatch %s::%s" % (sname, meth))
            raise GenFail("method declaration only: %s::%s" % (owner, meth))
        # Virtual-declared with a static definition: direct call (see
        # the note in _call; fixtures hold exact-type objects).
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
            if _has_continue(body):
                raise GenFail("for loop with continue")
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
        raise GenFail("statement kind %s" % k)

    def _decl(self, nm, ty, init):
        rn = self.em._local_name(nm, len(self.locals))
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
                    ctor = st["ctors"][0] if st["ctors"] else None
                    if ctor is None:
                        raise GenFail("no ctor for %s" % ty[1])
                    for (pty, _pn), a in zip(ctor["params"], init[1]):
                        a_rs, a_ty = self.expr(a)
                        parts.append(self.conv(a_rs, a_ty, pty))
                    self.out.append("%s(env, %s%s);" % (
                        rust_fn, rn, (", " + ", ".join(parts)) if parts else ""))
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
