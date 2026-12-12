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
        self.named_resolver = None    # (name, param types) -> (info, entry, owner|None)
        self.method_candidates = None  # (owner, name, params) -> [(info, entry, owner, va|None)]
        self.va_target = None         # va -> (owner, name, kind, unit)|None
        self.td_class = None          # type-descriptor VA -> class name|None
        self.call_edges = {}          # caller VA -> set of callee VAs (binary)
        self.symbol_vas = None        # (owner, name) -> [(va, unit)]
        self.method_index = {}        # (kind, owner, name) -> [(va, unit)]
        self.vtable_va_lookup = None  # class name -> vtable VA (cross-unit)
        self.census = None            # (by_type, by_va) RTTI vtable census
        self.self_va = None           # VA of the function being emitted
        self.vdispatchers = {}        # (struct, method) -> (rust name, entry)
        self.home_info = None         # whole-file info of the target's unit
        self._sig_cache = {}
        self.fallback_globals = {}   # name -> (ty, const) bound on demand
        self._gcounts = {}
        self._extern_depth = 0
        self.fn_tokens = {}     # canon fn name -> small integer token
        self.dispatchers = {}   # repr(sig) -> (rust name, sig)
        self._extern_meta = {}  # (struct, method) -> (owner, static, params, ret)
        self._seen_infos = []   # every BlockInfo merged into this row
        self.used = set()       # mechanism flags for coverage caching
        # gen8: pre-parsed bodies from the clang adapter, keyed by
        # ("free", name) or ("method", owner, name); when present the
        # tuple AST is used instead of re-parsing body_toks text.
        self.ast_bodies = {}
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

    def _union_layouts(self, cur, st2, ctx_structs):
        """Union two resolved layouts of the same struct name from
        different units, or None when they genuinely contradict.
        Decompiled units declare partial views of a type (only the
        fields they touch, under varying unknown-field naming), so a
        name's layouts usually differ without disagreeing about the
        bytes: the union is consistent when every field name keeps
        one offset, fields sharing an offset have equal size, and no
        two fields partially overlap.  The result is a fresh dict;
        neither input (both may be shared cached parses) is mutated."""
        def fsize(t):
            try:
                return type_size(t, ctx_structs)
            except Exception:
                return None

        fields = dict(cur["fields"])
        offsets = dict(cur["offsets"])
        spans = []
        for f, t in fields.items():
            sz = fsize(t)
            if sz is None:
                if repr(t) != repr(st2["fields"].get(f)):
                    return None
                sz = 0  # identical repr on both sides: size cancels
            spans.append((offsets[f], sz, f))
        # Union views: decompiled units routinely declare the same
        # object through different field sets over the same bytes
        # (a whole-vector member in one unit, its scalar components
        # in another; a base view and an extended view).  In the
        # byte-fixture model, differently-named fields may overlap
        # freely -- each name keeps its own offset and type, and all
        # accesses go through bytes, so the views cannot disagree.
        # What stays a contradiction: the SAME name at a different
        # offset, or the same name with a different width (checked
        # above), and any overlap when either side packs bitfields
        # (byte views are not safe there).
        bitfields = cur.get("has_bitfield") or st2.get("has_bitfield")
        for f2, t2 in st2["fields"].items():
            o2 = st2["offsets"][f2]
            sz2 = fsize(t2)
            if f2 in fields:
                if offsets[f2] != o2:
                    return None
                if repr(fields[f2]) != repr(t2):
                    s1 = fsize(fields[f2])
                    if s1 is None or sz2 is None or s1 != sz2:
                        return None
                continue
            if sz2 is None:
                return None
            if bitfields:
                for (o1, s1, _f1) in spans:
                    if o1 == o2:
                        if s1 != sz2:
                            return None
                    elif o1 < o2 + sz2 and o2 < o1 + s1:
                        return None  # partial overlap: contradiction
            fields[f2] = t2
            offsets[f2] = o2
            spans.append((o2, sz2, f2))
        out = dict(cur)
        out["fields"] = fields
        out["offsets"] = offsets
        out["size"] = max(cur["size"], st2["size"])
        out["align"] = max(cur["align"], st2["align"])
        methods = dict(st2.get("methods", {}))
        methods.update(cur.get("methods", {}))
        out["methods"] = methods
        ctors = list(cur.get("ctors", []))
        seen_ctors = {id(c) for c in ctors}
        for c in st2.get("ctors", []):
            if id(c) not in seen_ctors:
                ctors.append(c)
        out["ctors"] = ctors
        return out

    # ---------------- cross-unit recursive generation ----------------
    def _merged_info(self, info2, primary_fn=None):
        """Merge another unit's BlockInfo into a view over the current
        one: the current block's structs win (a resolved struct whose
        layout differs between the blocks aborts the row, unless the
        two layouts union without byte-level contradiction), its
        globals are bound into this emitter, and its function/method
        tables are unioned in (the primary definition, if named, wins
        over a caller-side declaration)."""
        if all(info2 is not s for s in self._seen_infos):
            self._seen_infos.append(info2)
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
                    uni = self._union_layouts(cur, st2, ctx)
                    if uni is None:
                        # Soft conflict: the two units declare
                        # different views of the same bytes (per-unit
                        # decompiler views routinely disagree on the
                        # width of offset-named unknown fields, e.g.
                        # unk06 as ushort vs uchar, and even reuse a
                        # field name for a different member of a
                        # different declared type, e.g. extraList as
                        # ExtraList@76 vs BaseExtraList@64).  A field
                        # name identifies a member only together with
                        # its declared type, so type identity is
                        # judged from the fields both views declare
                        # with the same name AND type: the views are
                        # the same type when those fields concentrate
                        # on one offset delta (0 = identical
                        # placement; a nonzero delta = one view
                        # carries an extra base in front of the same
                        # member sequence, attested only by >= 3
                        # members -- a lone shifted field, e.g. a
                        # list node's "next", is generic-name
                        # coincidence between different types), with
                        # at most a small minority of member-level
                        # placement anomalies (one view misplacing a
                        # member happens in large reconstructions;
                        # tolerating it is sound under home priority
                        # because each body accesses members at its
                        # own unit's offsets, which come from the
                        # binary itself).  Otherwise the incoming
                        # unit's layout wins: the body about to be
                        # emitted is that unit's, so its accesses see
                        # its own view; the other view's extra fields
                        # stay reachable via _field_lookup's
                        # cross-layout fallback.
                        deltas = {}
                        for f in cur["fields"]:
                            if f not in st2["fields"]:
                                continue
                            if repr(cur["fields"][f]) \
                                    != repr(st2["fields"][f]):
                                continue
                            d = cur["offsets"][f] - st2["offsets"][f]
                            deltas[d] = deltas.get(d, 0) + 1
                        if not deltas:
                            soft = True
                        else:
                            d0, c0 = max(deltas.items(),
                                         key=lambda kv: kv[1])
                            anomalies = sum(deltas.values()) - c0
                            soft = (c0 >= 3 if d0 != 0 else c0 >= 1) \
                                and anomalies <= max(1, c0 // 20) \
                                and (anomalies == 0
                                     or sum(deltas.values()) >= 4
                                     and c0 >= 3)
                        if not soft:
                            # typedb arbitration: when the database
                            # determines a unique layout for this name
                            # and exactly one of the two views equals
                            # it, that view is the type; otherwise the
                            # conflict stands (never a guess).
                            import typedb_wire
                            arb = typedb_wire.arbitrate_conflict(
                                sname, cur, st2)
                            try:
                                import oracle_log
                                oracle_log.log("conflict", name=sname,
                                               arb=arb is not None)
                            except Exception:
                                pass
                            if arb is None:
                                raise GenFail(
                                    "extern struct conflict %s" % sname)
                            merged.structs[sname] = arb
                        else:
                            merged.structs[sname] = st2
                    else:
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
        # --- oracle experiment: overlay ground-truth layouts ---
        try:
            import oracle_wire
            if oracle_wire.enabled():
                for _nm, _lay in oracle_wire.all_struct_layouts().items():
                    merged.structs[_nm] = _lay
        except Exception:
            pass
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
        try:
            info2, _entry = self.extern_resolver(name)
        except GenFail as e:
            import oracle_log
            oracle_log.log("free", name=name, ok=False, err=str(e))
            picked = self._oracle_free(name)
            if picked is None:
                raise
            info2, _entry = picked
        merged = self._merged_info(info2, primary_fn=name)
        saved = self.info
        self.info = merged
        self._extern_depth += 1
        try:
            return self._emit_function(name)
        finally:
            self._extern_depth -= 1
            self.info = saved

    def _emit_named_function(self, name, info2):
        """Emit a free-function callee found by name in another canon
        unit (the named resolver verified a unique bodied definition
        whose parameter types match the call)."""
        self._mark("extern")
        if name in self.functions:
            return self.functions[name]
        if self._extern_depth >= 6:
            raise GenFail("unmodeled call %s (extern depth)" % name)
        merged = self._merged_info(info2, primary_fn=name)
        saved = self.info
        self.info = merged
        self._extern_depth += 1
        try:
            return self._emit_function(name)
        finally:
            self._extern_depth -= 1
            self.info = saved

    def dynamic_cast_rs(self, obj_rs, sname, dname):
        """Rust expression for a runtime type check + adjustment:
        the object's dynamic class is read from its vptr word and
        matched against the census vtables of every known class that
        derives from dname; the result is the dname subobject pointer
        or PTR_NULL.  Mirrors __RTDynamicCast / dynamic_cast."""
        arms = []
        universe = list(self.info.structs)
        if self.home_info is not None:
            for cn in self.home_info.structs:
                if cn not in self.info.structs:
                    universe.append(cn)
        for cname in universe:
            soff = self._base_offset(cname, sname)
            doff = self._base_offset(cname, dname)
            if soff is None or doff is None:
                continue
            vtbl_va = self._class_vtable_va(cname, soff)
            if vtbl_va is None:
                continue
            adj = doff - soff
            val = "__p" if adj == 0 else "(__p + %d)" % adj \
                if adj > 0 else "(__p - %d)" % (-adj)
            arms.append("if %s { %s }" % (self._vdisp_arm_keys(vtbl_va),
                                          val))
        if not arms:
            raise GenFail("dynamic cast to %s: no candidate classes"
                          % dname)
        chain = " else ".join(arms) + " else { PTR_NULL }"
        return ("({ let __p = %s; if __p == PTR_NULL { PTR_NULL } "
                "else { let __v = env.fix::<u32>(__p); %s } })"
                % (obj_rs, chain))

    def _oracle_method(self, struct_name, meth_name, params_hint):
        """Oracle experiment fallback: consult the hand-built
        correspondence table for (owner, name).  Returns
        (info2, entry, owner2) or None."""
        try:
            import oracle_wire
            if not oracle_wire.enabled():
                return None
            ans = oracle_wire.method_answer(struct_name, meth_name)
        except Exception:
            return None
        if ans is None:
            return None
        try:
            import gen as _gen
            info2 = _gen._whole_info(ans["unit"])
        except Exception:
            return None
        if ans.get("free"):
            e = info2.functions.get(ans["name"])
            if e is None or e.get("body_toks") is None:
                return None
            return info2, e, ans.get("owner") or struct_name
        probe = Emitter.__new__(Emitter)
        probe.info = info2
        names = [ans["name"]]
        if ans["name"].startswith("operator"):
            names.append("operator " + ans["name"][len("operator"):])
        e = None
        o2 = None
        for nm in names:
            try:
                e, o2, _va = probe._find_method(ans["owner"], nm)
            except Exception:
                e = None
            if e is not None and e.get("body_toks") is not None:
                break
            e = None
        if e is None:
            try:
                import oracle_log
                oracle_log.log("oracle-hook-fail", kind2="method",
                               unit=ans["unit"], owner=ans["owner"],
                               name=ans["name"])
            except Exception:
                pass
            return None
        return info2, e, o2

    def _oracle_free(self, name):
        """Oracle experiment fallback for free-function calls whose
        true definition is a (possibly static) method in another unit.
        Returns (info2, entry) or None."""
        try:
            import oracle_wire
            if not oracle_wire.enabled():
                return None
            ans = oracle_wire.method_answer(name, name)
        except Exception:
            return None
        if ans is None:
            return None
        try:
            import gen as _gen
            info2 = _gen._whole_info(ans["unit"])
        except Exception:
            return None
        if ans.get("owner"):
            probe = Emitter.__new__(Emitter)
            probe.info = info2
            try:
                e, _o2, _va = probe._find_method(ans["owner"],
                                                 ans["name"])
            except Exception:
                return None
            if e is None or e.get("body_toks") is None:
                return None
            info2.functions[ans["name"]] = e
            return info2, e
        e = info2.functions.get(ans["name"])
        if e is None or e.get("body_toks") is None:
            return None
        return info2, e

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
        try:
            info2, entry2, owner2 = self.method_resolver(
                struct_name, meth_name, params_hint)
            import oracle_log
            oracle_log.log("method", owner=struct_name, name=meth_name,
                           params=repr(params_hint), via="resolver",
                           ok=True)
        except GenFail as e:
            picked = None
            via = None
            if str(e).startswith("extern method ambiguous") \
                    and self.method_candidates is not None:
                picked = self._disambiguate_method(
                    struct_name, meth_name, params_hint)
                via = "disambiguate"
            if picked is None:
                picked = self._typedb_callgraph_method(
                    struct_name, meth_name, params_hint)
                via = "callgraph"
            if picked is None:
                picked = self._oracle_method(
                    struct_name, meth_name, params_hint)
                via = "oracle"
            import oracle_log
            if picked is None:
                oracle_log.log("method", owner=struct_name,
                               name=meth_name, params=repr(params_hint),
                               via=None, ok=False, err=str(e))
                raise
            oracle_log.log("method", owner=struct_name, name=meth_name,
                           params=repr(params_hint), via=via, ok=True)
            info2, entry2, owner2 = picked
        return self._emit_method_resolved(struct_name, meth_name,
                                          info2, entry2, owner2)

    def _disambiguate_method(self, struct_name, meth_name, params_hint):
        """Pick the single definition of an ambiguous method name
        using call-site evidence, or None when the evidence does not
        decide it (the ambiguity failure then stands -- never a
        guess).  Evidence, strongest first: (1) the binary call
        graph -- the candidate whose VA is a direct callee of the
        function being emitted; (2) the static type's hierarchy --
        the candidate whose owner is the static type or one of its
        bases in the current declaration view."""
        try:
            cands = self.method_candidates(struct_name, meth_name,
                                           params_hint)
        except Exception:
            return None
        if not cands:
            return None
        pool = cands
        if self.self_va is not None and self.call_edges:
            edges = self.call_edges.get(self.self_va, ())
            hits = [c for c in pool
                    if c[3] is not None and c[3] in edges]
            if len(hits) == 1:
                return hits[0][:3]
            if hits:
                pool = hits
        hier = [c for c in pool
                if c[2] == struct_name
                or self._base_offset(struct_name, c[2]) is not None]
        if len(hier) == 1:
            return hier[0][:3]
        # (3) layout evidence: the same class under a per-unit
        # rename has the same bytes, so the candidate whose owner's
        # layout is byte-compatible with the static type's layout in
        # the caller's view (in either direction) is the match; a
        # different class that merely shares the method name usually
        # contradicts those bytes.
        st = self.info.structs.get(struct_name)
        if st is not None and not st.get("unresolved"):
            compat = []
            for c in pool:
                st2 = c[0].structs.get(c[2])
                if st2 is None or st2.get("unresolved"):
                    continue
                if self._layouts_compatible(st, c[0], st2):
                    compat.append(c)
            if len(compat) == 1:
                return compat[0][:3]
        return None

    def _typedb_callgraph_method(self, struct_name, meth_name,
                                 params_hint):
        """typedb fallback for a method the name-based resolver could
        not place (declaration only / ambiguous): the binary call
        graph identifies the definition VA among this function's
        direct callees by census name -- the decl-side and def-side
        owner spellings systematically differ, so name correspondence
        fails where the graph still decides.  The VA is the identity:
        accept the bodied definition at that VA when its parameter
        count matches the call site (the definition's own signature
        is authoritative, per the resolver's VA second tier)."""
        if self.self_va is None:
            return None
        try:
            import typedb_wire
            va = typedb_wire.resolve_call_va(self.self_va, meth_name)
        except Exception:
            return None
        if va is None:
            return None
        try:
            import gen as _gen
            tgt = _gen.make_va_target()(int(va, 16))
            if tgt is None:
                return None
            owner2, name2, _kind, unit = tgt
            info2 = _gen._whole_info(unit)
        except Exception:
            return None
        probe = Emitter.__new__(Emitter)
        probe.info = info2
        for ow, nm in ((owner2, name2), (owner2, meth_name),
                       (struct_name, name2), (struct_name, meth_name)):
            if ow is None or nm is None:
                continue
            try:
                e, o2, _v = probe._find_method(ow, nm)
            except Exception:
                continue
            if e is None or e["body_toks"] is None:
                continue
            if params_hint is not None \
                    and len(e["params"]) != len(params_hint):
                return None
            return info2, e, o2
        return None

    def _layouts_compatible(self, st, ctx_info, st2):
        """True when two layouts of (putatively) one class do not
        contradict each other on bytes: either may be a partial view
        of the other (gen's byte-compatibility check, both ways)."""
        try:
            import gen as _gen
        except Exception:  # noqa: BLE001
            return False
        seed = {nm: s for nm, s in ctx_info.structs.items()
                if isinstance(s, dict) and not s.get("unresolved")}
        seed2 = {nm: s for nm, s in self.info.structs.items()
                 if isinstance(s, dict) and not s.get("unresolved")}
        try:
            return _gen._layout_byte_compatible(st, st2, seed) \
                or _gen._layout_byte_compatible(st2, st, seed2)
        except Exception:  # noqa: BLE001
            return False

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
                               init=entry2.get("init"), owner_name=owner2,
                               body_ast=self.ast_bodies.get(
                                   ("method", owner2, meth_name)))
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

    # ---------------- virtual dispatch ----------------
    def vdispatch_for(self, sname, meth, entry):
        """Rust name of the virtual dispatcher for (sname, meth).  The
        dispatcher is emitted at finalization: it reads the object's
        vptr word and selects the target by (vtable value, slot) --
        the pair that determines a virtual call in the original.  A
        vptr value the module cannot know (an object whose dynamic
        type has no arm) yields the zero return, the same accepted
        limitation as token dispatch for indirect calls."""
        key = (sname, meth)
        if key in self.vdispatchers:
            return self.vdispatchers[key][0]
        owner = None
        e2, owner, _v = self._find_method(sname, meth)
        if e2 is not None:
            entry = e2
        slot = self._vtable_slot(sname, meth, owner)
        if slot is None:
            raise GenFail("virtual dispatch %s::%s (slot unknown)"
                          % (sname, meth))
        name = "%s_vdisp_%d" % (self.name_prefix, self.counter)
        self.counter += 1
        self.vdispatchers[key] = (name, entry, slot)
        return name

    def _vtable_layout(self, sname, seen=None):
        """Primary-vtable slot order (method names) for sname from the
        source declarations: the primary base's layout, with S's own
        newly introduced virtuals appended in declaration order.
        Overrides keep the base slot.  None when the hierarchy is not
        fully known."""
        if seen is None:
            seen = set()
        if sname in seen:
            return None
        seen.add(sname)
        st = self.info.structs.get(sname)
        if st is None or st.get("unresolved"):
            return None
        names = []
        primary = None
        for b in st.get("bases", []):
            bst = self.info.structs.get(b)
            if bst is not None and not bst.get("unresolved") \
                    and bst.get("has_vtable"):
                primary = b
                break
        if primary is not None:
            sub = self._vtable_layout(primary, seen)
            if sub is None:
                return None
            names = list(sub)
        for mname, e in st.get("methods", {}).items():
            if e.get("virtual") and mname not in names:
                names.append(mname)
        return names

    def _ctor_vtable_va(self, cname):
        """The vtable VA a class's ctor installs, read from the ctor
        body itself: decompiled ctors store '&DAT_<vtable va>' (the
        vftable field or a raw vptr store), and that VA keys the RTTI
        census.  Also accepts a 'vftable_<Class>' global whose name
        matches a census type."""
        if self.census is None:
            return None
        _by_type, by_va = self.census
        bodies = []
        st = self.info.structs.get(cname)
        if st is not None:
            for e in st.get("ctors", []):
                if e.get("body_toks"):
                    bodies.append(e["body_toks"])
            de = st.get("methods", {}).get("~" + cname)
            if de is not None and de.get("body_toks"):
                bodies.append(de["body_toks"])
        for (o, mn), e in self.info.methods.items():
            if o == cname and mn in (cname, "~" + cname) \
                    and e.get("body_toks"):
                bodies.append(e["body_toks"])
        if self.home_info is not None:
            for (o, mn), e in self.home_info.methods.items():
                if o == cname and mn in (cname, "~" + cname) \
                        and e.get("body_toks"):
                    bodies.append(e["body_toks"])
        for toks in bodies:
            for t in toks:
                if t.kind == "id":
                    m = re.fullmatch(r"DAT_([0-9a-fA-F]{8})", t.text)
                    if m and int(m.group(1), 16) in by_va:
                        return int(m.group(1), 16)
        if self.vtable_va_lookup is not None:
            return self.vtable_va_lookup(cname)
        return None

    def _class_vtable_va(self, cname, col):
        """Census VA of the vtable for cname's subobject at offset
        col (0 = the complete object's primary vtable)."""
        if self.census is None:
            return None
        by_type, _by_va = self.census
        for ent in by_type.get(cname, []):
            if ent["col"] == col:
                return ent["va"]
        if col == 0:
            return self._ctor_vtable_va(cname)
        return None

    def _vtable_slot(self, sname, meth, owner):
        """Slot index of meth in sname's primary vtable.  Primary
        route: the RTTI census -- the slot whose target is the VA of
        sname's own final overrider of meth.  Fallback: the source
        declaration order walk."""
        if self.census is not None and self.symbol_vas is not None \
                and owner is not None:
            va = self._class_vtable_va(sname, 0)
            if va is not None:
                ent = self.census[1].get(va)
                if ent is not None:
                    for ova, _unit in self.symbol_vas(owner, meth):
                        try:
                            return ent["slots"].index(int(ova, 16))
                        except ValueError:
                            continue
        layout = self._vtable_layout(sname)
        if layout is not None and meth in layout:
            return layout.index(meth)
        return None

    def _vdisp_arm_keys(self, vtbl_va):
        """Match expressions for a vptr word holding this vtable: the
        census VA itself (objects supplied by harness cases carry the
        original image's vptr) and the materialized identity of the
        vtable global (objects built by generated ctors store
        &DAT_<va>)."""
        keys = ["__v == 0x%08x" % vtbl_va]
        gname = "DAT_%08x" % vtbl_va
        gb = self.globals.get(gname)
        if gb is None and gname in self.fallback_globals:
            ty, const = self.fallback_globals[gname]
            gb = self._bind_one(gname, ty, const)
        if gb is None and gname in self.info.globals:
            g = self.info.globals[gname]
            gb = self._bind_one(gname, g[0], g[1])
        if gb is not None:
            keys.append("__v == env.obj_base_peek(%d)" % gb.idx)
        return " || ".join(keys)

    def _finalize_vdispatchers(self):
        done = set()
        for _round in range(8):
            pending = [k for k in self.vdispatchers if k not in done]
            if not pending:
                return
            for key in pending:
                done.add(key)
                sname, meth = key
                name, entry, slot = self.vdispatchers[key]
                params = entry["params"]
                ret = entry["ret"]
                universe = list(self.info.structs)
                if self.home_info is not None:
                    for cn in self.home_info.structs:
                        if cn not in self.info.structs:
                            universe.append(cn)
                arms = []
                for cname in universe:
                    sub = self._base_offset(cname, sname)
                    if sub is None:
                        continue
                    vtbl_va = self._class_vtable_va(cname, sub)
                    if vtbl_va is None:
                        continue
                    cent = self.census[1].get(vtbl_va)
                    if cent is None or slot >= len(cent["slots"]):
                        continue
                    tva = cent["slots"][slot]
                    if self.va_target is None:
                        continue
                    tgt = self.va_target(tva)
                    if tgt is None:
                        continue
                    towner, tname, tkind, _tunit = tgt
                    if tkind not in ("method", "ctor", "dtor") \
                            or towner is None:
                        continue
                    try:
                        rust_fn = self._emit_method(towner, tname)
                    except GenFail:
                        continue
                    meta = self._extern_meta.get((towner, tname))
                    if meta is not None:
                        o2, static2, _p, _r = meta
                        if static2:
                            continue
                        towner = o2
                    ooff = self._base_offset(cname, towner)
                    if ooff is None:
                        if not self.info.structs.get(cname, {}) \
                                .get("bases"):
                            ooff = 0  # flat decompiler class: object base
                        else:
                            continue
                    adj = ooff - sub
                    this_rs = "obj" if adj == 0 else "(obj + %d)" % adj \
                        if adj > 0 else "(obj - %d)" % (-adj)
                    argnames = ", ".join("a%d" % i
                                         for i in range(len(params)))
                    arms.append("    if %s {\n        return %s(env, %s%s);\n    }"
                                % (self._vdisp_arm_keys(vtbl_va), rust_fn,
                                   this_rs,
                                   (", " + argnames) if argnames else ""))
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
                body = "\n".join(arms)
                self.emitted.append(
                    "pub fn %s(env: &mut Env, obj: u32%s) -> %s {\n"
                    "    let __v = env.fix::<u32>(obj);\n%s\n    %s\n}\n"
                    % (name, (", " + plist) if plist else "", ret_rs,
                       body, zero))

    def _finalize_all(self):
        for _ in range(4):
            n_dis = len(self.dispatchers)
            n_vd = len(self.vdispatchers)
            self._finalize_dispatchers()
            self._finalize_vdispatchers()
            if len(self.dispatchers) == n_dis \
                    and len(self.vdispatchers) == n_vd:
                break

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
        self._finalize_all()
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
        self._emit_fn_body(rust_name, fn["ret"], fn["params"], body_text,
                           this_ty=None,
                           body_ast=self.ast_bodies.get(("free", name)))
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
        self._finalize_all()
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
        body_ast = self.ast_bodies.get(("method", owner, meth_name))
        if body_ast is None:
            body_ast = self.ast_bodies.get(("method", struct_name, meth_name))
        self._emit_fn_body(rust_name, m["ret"], m["params"], body_text,
                           this_ty=this_ty, init=m.get("init"),
                           owner_name=owner, body_ast=body_ast)
        return rust_name

    def _emit_fn_body(self, rust_name, ret_ty, params, body_text, this_ty,
                      init=None, owner_name=None, body_ast=None):
        if body_ast is not None:
            body = body_ast
        else:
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


class _ElemStream:
    """A cursor over one init-list's elements, shared across nested
    fills so brace elision consumes flat elements in source order."""

    def __init__(self, elems):
        self.elems = elems
        self.i = 0

    def has(self):
        return self.i < len(self.elems)

    def peek(self):
        return self.elems[self.i]

    def next(self):
        e = self.elems[self.i]
        self.i += 1
        return e

    def remaining(self):
        return len(self.elems) - self.i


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
        if from_ty[0] == "arrayref" and (to_ty[0] in ("ptr", "ref")
                                         or (to_ty[0] == "prim"
                                             and is_int(to_ty))):
            # a global array value: its fixture base address is the
            # pointer value (array-to-pointer decay), and where the
            # definition side spells the parameter as a dword the
            # address itself is the passed value.
            m = re.fullmatch(r"ArrayRef\((\d+)\)", expr_rs)
            if m:
                gb = self.em.global_list[int(m.group(1))]
                try:
                    sz = type_size(gb.ty, self.em.info.structs)
                except Exception:  # noqa: BLE001
                    raise GenFail("conversion %r -> %r"
                                  % (from_ty, to_ty))
                base = "env.obj_base(%d, %d)" % (gb.idx, sz)
                if to_ty[0] == "prim":
                    return "(%s as %s)" % (base, rust_type(to_ty))
                return base
            raise GenFail("conversion %r -> %r" % (from_ty, to_ty))
        if from_ty[0] in ("ptr", "ref") and to_ty[0] == "prim" \
                and is_int(to_ty):
            # pointer value where the definition side spells the
            # parameter as an integer type: the passed value is the
            # address itself.
            return "(%s as %s)" % (expr_rs, rust_type(to_ty))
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
        if k == "qident":
            return self.typeof_expr(("ident", node[2]))
        if k == "dyncast":
            return node[1]
        if k == "initlist":
            if node[1] is None:
                raise GenFail("initlist without type")
            return node[1]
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
            fl = self._field_lookup(sname, node[2])
            if fl is None:
                raise GenFail("no field %s in %s" % (node[2], sname))
            return fl[0]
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
            return self.typeof_expr(node[2])
        raise GenFail("typeof %s" % k)

    def _field_lookup(self, sname, field):
        """(field type, offset) for sname.field, or None.  The
        emitter's merged layout is the first source; when the field
        is absent there (the merge kept a different unit's view of
        the class), the other layouts of the same name this row has
        merged are consulted -- the access is sound when they agree
        on exactly one (offset, type) for the field."""
        st = self.em.info.structs.get(sname)
        if st is not None and not st.get("unresolved") \
                and field in st["fields"]:
            return (st["fields"][field], st["offsets"][field])
        found = set()
        infos = []
        if self.em.home_info is not None:
            infos.append(self.em.home_info)
        infos.extend(self.em._seen_infos)
        for inf in infos:
            st2 = inf.structs.get(sname)
            if st2 is None or st2.get("unresolved") \
                    or field not in st2["fields"]:
                continue
            found.add((st2["offsets"][field],
                       repr(st2["fields"][field])))
        if len(found) == 1:
            off, fty_repr = next(iter(found))
            import ast as _ast
            return (_ast.literal_eval(fty_repr), off)
        return None

    def typeof_lvalue(self, node):
        k = node[0]
        if k == "call":
            t = self.typeof_expr(node)
            if t[0] == "ref" and t[1] is not None:
                return t[1]
            raise GenFail("typeof lvalue call")
        if k in ("ident", "member", "index"):
            return self.typeof_expr(node)
        if k == "qident":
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
                if ty[0] == "ref":
                    # a reference local stores the address itself
                    return rn
                raise GenFail("address of scalar local %s" % node[1])
            rs, _ty = self.expr(node)
            return rs
        if k == "member":
            rs, _ty = self._member(node, want_addr=True)
            return rs
        if k == "call":
            # a reference-returning call: the value is the address
            rs, _ty = self.expr(node)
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
                 "qident", "sizeof_ty", "sizeof_expr"):
            return True
        if k in ("cast", "un", "dyncast"):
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
        st0 = self.em.info.structs.get(sname)
        if st0 is None or st0.get("unresolved"):
            # The type may live only in the callee's unit (the
            # resolver picked a definition whose parameter is spelled
            # with a wrapper struct this block never defines).  The
            # authoritative layout is the one in an info this row has
            # actually merged -- when exactly one distinct layout
            # appears there.  Failing that, the canon-tree consensus
            # (which itself never guesses between disagreeing
            # layouts).  Install the winner so the callee merge sees
            # the same layout object.
            found = {}
            for inf in self.em._seen_infos:
                s2 = inf.structs.get(sname)
                if s2 is not None and not s2.get("unresolved"):
                    found[repr(self.em._struct_sig(s2))] = s2
            if len(found) == 1:
                self.em.info.structs[sname] = next(iter(found.values()))
            else:
                try:
                    import gen as _gen
                    seed = {nm: s for nm, s
                            in self.em.info.structs.items()
                            if isinstance(s, dict)
                            and not s.get("unresolved")}
                    cst = _gen.struct_consensus(sname, seed)
                except Exception:  # noqa: BLE001 - best-effort
                    cst = None
                if cst is not None:
                    self.em.info.structs[sname] = cst
        entry, owner, _v = self.em._find_method(sname, sname)
        if entry is None or entry["body_toks"] is None \
                or len(entry["params"]) != 1:
            # Aggregate fallback: a struct with exactly one field and
            # no vtable/bases converts from a scalar by direct
            # materialization (the {value} aggregate form).  The
            # decompiler spells one-int wrapper parameters this way
            # in some blocks and as plain int in others; the bytes
            # passed are the same either way.
            st = self.em.info.structs.get(sname)
            if st is not None and not st.get("unresolved") \
                    and not st.get("has_vtable") \
                    and not st.get("bases") \
                    and len(st["fields"]) == 1:
                fname, fty = next(iter(st["fields"].items()))
                if is_scalar(fty):
                    if this_rs is None:
                        this_rs = self.new_tmp()
                        self.out.append(
                            "let %s: u32 = env.alloc(%d);"
                            % (this_rs, st["size"]))
                    self.out.append("env.fix_memset(%s, 0, %d);"
                                    % (this_rs, st["size"]))
                    off = st["offsets"][fname]
                    dst = this_rs if off == 0 \
                        else "(%s + %d)" % (this_rs, off)
                    self.out.append("env.set_fix::<%s>(%s, %s);" % (
                        rust_type(fty), dst,
                        self.conv(a_rs, a_ty, fty)))
                    return this_rs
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

    # ---------------- brace initialization ----------------
    def _initlist_expr(self, node):
        """Materialize an init-list value: allocate a fixture object,
        fill it memberwise, and yield its offset (the model's form of
        a temporary aggregate). A scalar/pointer list unwraps to its
        single element (copy-initialization)."""
        _k, ty, elems = node
        if ty is None:
            raise GenFail("initlist without type")
        if ty[0] == "struct":
            st = self.em.info.structs.get(ty[1])
            if st is None or st.get("unresolved"):
                raise GenFail("unresolved struct %s" % ty[1])
            tmp = self.new_tmp()
            self.out.append("let %s: u32 = env.alloc(%d);"
                            % (tmp, st["size"]))
            self._fill_agg(tmp, ty, elems)
            return (tmp, ty)
        if ty[0] == "array":
            if ty[2] is None:
                raise GenFail("initlist for unsized array")
            tmp = self.new_tmp()
            self.out.append("let %s: u32 = env.alloc(%d);"
                            % (tmp, type_size(ty, self.em.info.structs)))
            self._fill_agg(tmp, ty, elems)
            return (tmp, ("ptr", ty[1]))
        if not elems:
            if ty[0] in ("ptr", "ref"):
                return ("PTR_NULL", ty)
            return (_zero(rust_type(ty)), ty)
        if len(elems) > 1 or elems[0][0] == "desig":
            raise GenFail("scalar initlist with %d elements" % len(elems))
        e = elems[0]
        if e[0] == "initlist":
            return self._initlist_expr(("initlist", ty, e[2]))
        e_rs, e_ty = self.expr(e)
        return (self.conv(e_rs, e_ty, ty), ty)

    def _fill_agg(self, base_rs, ty, elems):
        """Fill the aggregate of type ty at fixture offset base_rs
        from the element list elems (source order), then
        value-initialize whatever the list did not cover."""
        stream = _ElemStream(elems)
        self._fill_from_stream(base_rs, ty, stream)
        if stream.remaining():
            raise GenFail("too many initializers for %r" % (ty,))

    def _fill_from_stream(self, base_rs, ty, stream):
        if ty[0] == "struct":
            self._fill_struct(base_rs, ty, stream)
        elif ty[0] == "array":
            self._fill_array(base_rs, ty, stream)
        else:
            raise GenFail("initlist target %r" % (ty,))

    def _fill_struct(self, base_rs, ty, stream):
        st = self.em.info.structs.get(ty[1])
        if st is None or st.get("unresolved"):
            raise GenFail("unresolved struct %s" % ty[1])
        fields = list(st["fields"].items())
        index_of = {nm: i for i, (nm, _t) in enumerate(fields)}
        filled = set()
        pos = 0
        while stream.has():
            item = stream.peek()
            if item[0] == "desig":
                key = item[1]
                if not isinstance(key, str) or key not in index_of:
                    raise GenFail("init designator %r in %s"
                                  % (key, ty[1]))
                stream.next()
                self._fill_member(base_rs, st, key, item[2], stream)
                filled.add(key)
                pos = index_of[key] + 1
                continue
            if pos >= len(fields):
                return
            nm, _fty = fields[pos]
            self._fill_member_stream(base_rs, st, nm, stream)
            filled.add(nm)
            pos += 1
        for nm, _fty in fields:
            if nm not in filled:
                self._value_init_into(
                    self._slot_rs(base_rs, st["offsets"][nm]),
                    st["fields"][nm])

    def _fill_array(self, base_rs, ty, stream):
        _k, elem_ty, count = ty
        if count is None:
            raise GenFail("initlist for unsized array")
        esz = type_size(elem_ty, self.em.info.structs)
        filled = set()
        pos = 0
        while stream.has():
            item = stream.peek()
            if item[0] == "desig":
                key = item[1]
                if not (isinstance(key, tuple) and key[0] == "num"):
                    raise GenFail("array designator form")
                idx = int(key[1])
                if idx < 0 or idx >= count:
                    raise GenFail("array designator out of range")
                stream.next()
                self._fill_slot(base_rs, elem_ty, idx, esz, item[2],
                                stream)
                filled.add(idx)
                pos = idx + 1
                continue
            if pos >= count:
                return
            self._fill_slot_stream(base_rs, elem_ty, pos, esz, stream)
            filled.add(pos)
            pos += 1
        for i in range(count):
            if i not in filled:
                self._value_init_into(
                    self._slot_rs(base_rs, i * esz), elem_ty)

    def _slot_rs(self, base_rs, off):
        return base_rs if off == 0 else "(%s + %d)" % (base_rs, off)

    def _whole_value(self, item, ty):
        """True when the stream item is a single value of the
        aggregate type ty itself (copy-initialization of the whole
        subobject), as opposed to a flat run of its members' values
        (brace elision). Decided by the item's inferred type; when
        the type cannot be inferred the item is treated as a flat
        run."""
        try:
            ity = self.typeof_expr(item)
        except GenFail:
            return False
        return ity == ty or (ity[0] in ("ptr", "ref") and ity[1] == ty)

    def _fill_member_stream(self, base_rs, st, nm, stream):
        """Fill field nm from the shared stream (brace elision: an
        aggregate field consumes flat elements directly)."""
        fty = st["fields"][nm]
        slot = self._slot_rs(base_rs, st["offsets"][nm])
        item = stream.peek()
        if fty[0] in ("struct", "array") and item[0] != "initlist" \
                and not (fty[0] == "array" and item[0] == "str") \
                and not self._whole_value(item, fty):
            self._fill_from_stream(slot, fty, stream)
            return
        stream.next()
        self._fill_value(slot, fty, item, stream)

    def _fill_member(self, base_rs, st, nm, item, stream):
        """Fill field nm from one designated element item."""
        fty = st["fields"][nm]
        slot = self._slot_rs(base_rs, st["offsets"][nm])
        self._fill_value(slot, fty, item, stream)

    def _fill_slot_stream(self, base_rs, elem_ty, idx, esz, stream):
        slot = self._slot_rs(base_rs, idx * esz)
        item = stream.peek()
        if elem_ty[0] in ("struct", "array") and item[0] != "initlist" \
                and not (elem_ty[0] == "array" and item[0] == "str") \
                and not self._whole_value(item, elem_ty):
            self._fill_from_stream(slot, elem_ty, stream)
            return
        stream.next()
        self._fill_value(slot, elem_ty, item, stream)

    def _fill_slot(self, base_rs, elem_ty, idx, esz, item, stream):
        slot = self._slot_rs(base_rs, idx * esz)
        self._fill_value(slot, elem_ty, item, stream)

    def _fill_value(self, slot_rs, ty, item, stream):
        """Store one initializer item into the slot of type ty.
        item is an expression node (already removed from the stream),
        or an ("initlist", ...) node for a braced sub-aggregate."""
        if item[0] == "desig":
            raise GenFail("nested designator")
        if ty[0] in ("struct", "array"):
            if item[0] == "initlist":
                sub = _ElemStream(item[2])
                self._fill_from_stream(slot_rs, ty, sub)
                if sub.remaining():
                    raise GenFail("too many initializers for %r" % (ty,))
                return
            if ty[0] == "array" and item[0] == "str" \
                    and ty[1][0] == "prim" \
                    and ty[1][1] in ("char", "signed char",
                                     "unsigned char"):
                self._fill_char_array(slot_rs, ty, item)
                return
            if ty[0] == "struct":
                # copy-initialization of the field from a value
                v_rs, v_ty = self.expr(item)
                if v_ty == ty or (v_ty[0] in ("ptr", "ref")
                                  and v_ty[1] == ty):
                    sz = type_size(ty, self.em.info.structs)
                    self.out.append("env.copy_bytes(%s, %s, %d);"
                                    % (slot_rs, v_rs, sz))
                    return
                if is_scalar(v_ty):
                    self._converting_ctor(v_rs, v_ty, ty[1],
                                          this_rs=slot_rs)
                    return
            raise GenFail("initlist element form for %r" % (ty,))
        # scalar / pointer slot
        if item[0] == "initlist":
            if len(item[2]) != 1:
                raise GenFail("scalar initlist with %d elements"
                              % len(item[2]))
            item = item[2][0]
            if item[0] == "initlist":
                raise GenFail("nested scalar initlist")
        v_rs, v_ty = self.expr(item)
        v = self.conv(v_rs, v_ty, ty)
        rt = rust_type(ty) if ty[0] == "prim" else "u32"
        self.out.append("env.set_fix::<%s>(%s, %s);" % (rt, slot_rs, v))

    def _fill_char_array(self, slot_rs, ty, item):
        """char name[N] = "literal": the string bytes followed by
        zero fill to the array bound (the terminating NUL is part of
        the literal's bytes)."""
        _k, _elem, count = ty
        if count is None:
            raise GenFail("char array unsized")
        s = decode_c_string(item[1])
        raw = s.encode("latin-1", "replace") if all(
            ord(c) < 256 for c in s) else s.encode("utf-8")
        raw = raw + b"\x00"
        if len(raw) > count:
            raise GenFail("string literal too long for char array")
        for i, b in enumerate(raw):
            self.out.append("env.set_fix::<u8>(%s, %d);"
                            % (self._slot_rs(slot_rs, i), b))
        if len(raw) < count:
            self.out.append("env.fix_memset(%s, 0, %d);"
                            % (self._slot_rs(slot_rs, len(raw)),
                               count - len(raw)))

    def _value_init_into(self, slot_rs, ty):
        """Value-initialize the slot of type ty in place: scalars
        and pointers are zeroed; an array is zeroed elementwise (one
        memset for scalar elements); a struct is zero-filled and
        then given its implicit default-construction effects, or,
        when it has a user default ctor, constructed by that ctor
        alone (the C++ value-initialization rules)."""
        if ty[0] == "prim":
            self.out.append("env.set_fix::<%s>(%s, %s);"
                            % (rust_type(ty), slot_rs,
                               _zero(rust_type(ty))))
            return
        if ty[0] in ("ptr", "ref"):
            self.out.append("env.set_fix::<u32>(%s, 0);" % slot_rs)
            return
        if ty[0] == "array":
            if ty[2] is None:
                raise GenFail("value init of unsized array")
            if ty[1][0] == "prim":
                self.out.append("env.fix_memset(%s, 0, %d);"
                                % (slot_rs, type_size(
                                    ty, self.em.info.structs)))
                return
            esz = type_size(ty[1], self.em.info.structs)
            for i in range(ty[2]):
                self._value_init_into(self._slot_rs(slot_rs, i * esz),
                                      ty[1])
            return
        if ty[0] == "struct":
            st = self.em.info.structs.get(ty[1])
            if st is None or st.get("unresolved"):
                raise GenFail("unresolved struct %s" % ty[1])
            has_user = bool(st["ctors"]) or \
                (ty[1], ty[1]) in self.em.info.methods
            if has_user:
                self.em._default_ctor(self, ty[1], slot_rs)
                return
            self.out.append("env.fix_memset(%s, 0, %d);"
                            % (slot_rs, st["size"]))
            self.em._default_ctor(self, ty[1], slot_rs)
            return
        raise GenFail("value init of %r" % (ty,))

    def _delete(self, node):
        """C++ delete / delete[].

        The operand is evaluated once; a null pointer makes the
        whole expression a no-op.  For a class pointee with a known
        destructor the destructor runs -- virtually when declared
        virtual (the vtable deleting-destructor slot performs
        exactly this call before freeing).  Deallocation itself is
        unobservable in the env model: the bump allocator never
        reuses memory, and the `operator delete` call model already
        evaluates-and-discards, so nothing is emitted for the free.
        delete[] on a destructor-bearing class needs the element
        count, which the env array-new model does not store (no
        cookie); it stays a distinct failure instead of a guess.
        """
        _k, operand, is_array = node
        p_rs, p_ty = self.expr(operand)
        if p_ty[0] == "ref":
            # a reference-to-pointer operand undergoes the usual
            # lvalue-to-rvalue conversion: the referenced pointer
            # value is what gets deleted (e.g. `T*& p = ...;
            # delete p;`, frequent in the decompiled bodies).
            p_ty = p_ty[1]
        if p_ty[0] != "ptr":
            raise GenFail("delete of non-pointer operand")
        pointee = p_ty[1]
        if pointee[0] != "struct":
            return ("()", ("prim", "void"))
        cname = pointee[1]
        dname = "~" + cname
        entry, owner, virt = self.em._find_method(cname, dname)
        if entry is None:
            return ("()", ("prim", "void"))
        if is_array:
            raise GenFail("delete[] of %s: element count unmodeled "
                          "(env array new stores no cookie)" % cname)
        tmp = self.new_tmp()
        self.out.append("let %s: u32 = %s;" % (tmp, p_rs))
        self.out.append("if %s != PTR_NULL {" % tmp)
        if virt:
            call, _ = self._virtual_call(tmp, cname, dname, [], entry)
            self.out.append(call + ";")
        else:
            boff = self.em._base_offset(cname, owner)
            if boff is None:
                st = self.em.info.structs.get(cname)
                if st is not None and not st.get("bases"):
                    boff = 0  # flat decompiler class: bases sit at 0
                else:
                    raise GenFail("dtor owner %s not a base of %s"
                                  % (owner, cname))
            this_rs = tmp if boff == 0 else "(%s + %d)" % (tmp, boff)
            rust_fn = self.em._emit_method(owner, dname)
            if entry["body_toks"] is None:
                if self.em.method_resolver is None \
                        and self.em.home_info is None:
                    raise GenFail("dtor declaration only: %s" % cname)
                _o2, _s2, params, _r2 = self.em._extern_meta[
                    (owner, dname)]
            else:
                params = entry["params"]
            call, _ = self._call_args(rust_fn, params, [], None,
                                      this_rs=this_rs)
            self.out.append(call + ";")
        self.out.append("}")
        return ("()", ("prim", "void"))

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
        if k == "delete":
            return self._delete(node)
        if k == "initlist":
            return self._initlist_expr(node)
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
        if k == "qident":
            # value use of a scope-qualified name: the final component
            # names the entity (a static member, a namespace-scope
            # variable or a function); qualified *calls* are routed in
            # _call before this point.
            return self._ident(node[2])
        if k == "cast":
            e_rs, e_ty = self.expr(node[2])
            return (self.conv(e_rs, e_ty, node[1]), node[1])
        if k == "dyncast":
            return self._dyncast(node[2], node[1])
        if k == "bin":
            return self._bin(node)
        if k == "un":
            return self._un(node)
        if k == "pre":
            return self._incdec(node[2], node[1], pre=True)
        if k == "post":
            return self._incdec(node[2], node[1], pre=False)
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
            if tgt[0] == "ptr":
                # deref of a pointer-to-pointer reads the stored
                # pointer value (u32 in the env model), e.g.
                # *(void**)((char*)this + 0x50)
                return ("env.fix::<u32>(%s)" % e_rs, tgt)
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
        if node[0] == "qident":
            return self._addr_of(("ident", node[2]))
        if node[0] == "ident":
            if node[1] in self.locals:
                ty, rn = self.locals[node[1]]
                if ty[0] in ("struct", "array"):
                    return (rn, ("ptr", ty[1] if ty[0] == "array" else ty))
                if ty[0] == "ref":
                    # & of a reference variable is the pointer it
                    # holds (the local already stores the address)
                    return (rn, ("ptr", ty[1]))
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
        if k == "call":
            # a reference-returning call is an lvalue: the call's
            # value is the referent's fixture address (operator()
            # accessors are the common case: v(k) = x).
            r_rs, r_ty = self.expr(node)
            if r_ty[0] == "ref" and r_ty[1] is not None:
                tgt = r_ty[1]
                if tgt[0] == "prim":
                    rt = rust_type(tgt)
                    return ("env.fix::<%s>(%s)" % (rt, r_rs),
                            lambda v: "env.set_fix::<%s>(%s, %s);"
                                      % (rt, r_rs, v), tgt)
                if tgt[0] == "ptr":
                    return ("env.fix::<u32>(%s)" % r_rs,
                            lambda v: "env.set_fix::<u32>(%s, %s);"
                                      % (r_rs, v), tgt)
            raise GenFail("not an lvalue: call")
        if k == "qident":
            return self.lvalue(("ident", node[2]))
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
            if tgt[0] == "ptr":
                # assigning through a pointer-to-pointer stores a
                # pointer value (u32 in the env model)
                return ("env.fix::<u32>(%s)" % p_rs,
                        lambda v: "env.set_fix::<u32>(%s, %s);"
                                  % (p_rs, v), tgt)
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
        if o_ty[0] == "ref" and o_ty[1] is not None \
                and o_ty[1][0] in ("ptr", "ref") \
                and o_ty[1][1] is not None \
                and o_ty[1][1][0] == "struct":
            # reference to a pointer: the member access reads the
            # pointer value out of the referent, then accesses the
            # struct it points at
            base_kind, base_rs, sname = \
                "fix", "env.fix::<u32>(%s)" % o_rs, o_ty[1][1][1]
        elif o_ty[0] in ("ptr", "ref") and o_ty[1] is not None \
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
        fl = self._field_lookup(sname, field)
        if fl is None:
            raise GenFail("no field %s in %s" % (field, sname))
        fty, off = fl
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
        if o_ty[0] == "ref" and o_ty[1] is not None \
                and o_ty[1][0] in ("ptr", "ref") \
                and o_ty[1][1] is not None \
                and o_ty[1][1][0] == "struct":
            base_kind, base_rs, sname = \
                "fix", "env.fix::<u32>(%s)" % o_rs, o_ty[1][1][1]
        elif o_ty[0] in ("ptr", "ref") and o_ty[1] is not None \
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
        fl = self._field_lookup(sname, field)
        if fl is None:
            raise GenFail("no field %s in %s" % (field, sname))
        fty, off = fl
        if fty[0] == "prim":
            rt = rust_type(fty)
            if base_kind == "fix":
                return ("env.fix::<%s>(%s + %d)" % (rt, base_rs, off),
                        lambda v: "env.set_fix::<%s>(%s + %d, %s);"
                        % (rt, base_rs, off, v), fty)
            return ("env.cell::<%s>(%s, %d)" % (rt, base_rs, off),
                    lambda v: "env.set_cell::<%s>(%s, %d, %s);"
                    % (rt, base_rs, off, v), fty)
        if fty[0] in ("ptr", "ref"):
            # pointer-valued field: the stored value is the address
            if base_kind == "fix":
                return ("env.fix::<u32>(%s + %d)" % (base_rs, off),
                        lambda v: "env.set_fix::<u32>(%s + %d, %s);"
                        % (base_rs, off, v), fty)
            return ("env.cell::<u32>(%s, %d)" % (base_rs, off),
                    lambda v: "env.set_cell::<u32>(%s, %d, %s);"
                    % (base_rs, off, v), fty)
        if fty[0] in ("struct", "array"):
            # aggregate field: the lvalue is its address; assignment
            # is a byte copy of the field's image
            if base_kind != "fix":
                raise GenFail("assign to aggregate cell field")
            sz = type_size(fty, self.em.info.structs)
            addr = "(%s + %d)" % (base_rs, off)
            return (addr,
                    lambda v: "env.copy_bytes(%s, %s, %d);"
                    % (addr, v, sz), fty)
        raise GenFail("assign to non-scalar field")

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
            if elem[0] in ("ptr", "ref"):
                sz = type_size(elem, self.em.info.structs)
                return ("env.fix::<u32>(%s + ((%s as u32) * %d))" % (
                    b_rs, i_rs, sz), elem)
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
            if elem[0] == "prim":
                rt = rust_type(elem)
                sz = type_size(elem, self.em.info.structs)
                addr = "(%s + ((%s as u32) * %d))" % (b_rs, i_rs, sz)
                return ("env.fix::<%s>(%s)" % (rt, addr),
                        lambda v: "env.set_fix::<%s>(%s, %s);"
                        % (rt, addr, v), elem)
            if elem[0] in ("ptr", "ref"):
                sz = type_size(elem, self.em.info.structs)
                addr = "(%s + ((%s as u32) * %d))" % (b_rs, i_rs, sz)
                return ("env.fix::<u32>(%s)" % addr,
                        lambda v: "env.set_fix::<u32>(%s, %s);"
                        % (addr, v), elem)
            if elem[0] == "struct":
                sz = type_size(elem, self.em.info.structs)
                addr = "(%s + ((%s as u32) * %d))" % (b_rs, i_rs, sz)
                return (addr,
                        lambda v: "env.copy_bytes(%s, %s, %d);"
                        % (addr, v, sz), elem)
            raise GenFail("index assign elem %r" % (elem,))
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
        # pointer compound assignment: p += n / p -= n scale by the
        # pointee size, exactly as the binary path models them
        if l_ty[0] in ("ptr", "ref") and op in ("+", "-") \
                and is_int(r_ty):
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
        if not ((is_scalar(l_ty) or l_ty[0] == "x87f")
                and (is_scalar(r_ty) or r_ty[0] == "x87f")):
            raise GenFail("compound assign non-scalar")
        ct = common_type(
            ("prim", "float") if l_ty[0] == "x87f" else l_ty,
            ("prim", "float") if r_ty[0] == "x87f" else r_ty)
        if ct == ("prim", "float") and op in ("+", "-", "*", "/"):
            # as in the binary path: single-precision compound
            # arithmetic is evaluated in x87 register form and the
            # caller converts the result back to the lvalue's type
            l2 = self.conv(l_rs, l_ty, ("x87f",))
            r2 = self.conv(r_rs, r_ty, ("x87f",))
            fn = {"+": "x87_add", "-": "x87_sub",
                  "*": "x87_mul", "/": "x87_div"}[op]
            return ("env.%s(%s, %s)" % (fn, l2, r2), ("x87f",))
        if op in ("<<", ">>"):
            return ("((%s as %s) %s ((%s) as u32))" % (
                l_rs, rust_type(ct), op, r_rs), ct)
        return ("((%s as %s) %s (%s as %s))" % (
            l_rs, rust_type(ct), op, r_rs, rust_type(ct)), ct)

    # ---------------- calls ----------------
    def _virtual_call(self, obj_rs, sname, meth, args, entry):
        """Virtual call through the (vtable value, slot) dispatcher
        registered on the emitter; finalized alongside the token
        dispatchers."""
        rust_fn = self.em.vdispatch_for(sname, meth, entry)
        return self._call_args(rust_fn, entry["params"], args,
                               entry["ret"], this_rs=obj_rs)

    def _dyncast(self, e_node, dst_ty):
        e_rs, e_ty = self.expr(e_node)
        if dst_ty[0] in ("ptr", "ref") and dst_ty[1][0] == "struct" \
                and e_ty[0] in ("ptr", "ref") and e_ty[1][0] == "struct":
            return (self.em.dynamic_cast_rs(e_rs, e_ty[1][1],
                                            dst_ty[1][1]), dst_ty)
        # non-polymorphic target: dynamic_cast degrades to a static
        # cast in the original as well
        return (self.conv(e_rs, e_ty, dst_ty), dst_ty)

    def _qualified_call(self, fexpr, args):
        """Class::Method(...) -- a qualified call suppresses virtual
        dispatch and binds the method found from the qualifier class,
        with `this` adjusted to the qualifier subobject.  Returns
        None when the qualifier is not a class (a namespace-scope
        function: plain-name handling applies)."""
        _k, quals, name = fexpr
        qual = quals[-1]
        m, owner, _virt = self.em._find_method(qual, name)
        if m is None and qual not in self.em.info.structs:
            return None
        if m is not None and m.get("static"):
            rust_fn = self.em._emit_method(qual, name)
            return self._call_args(rust_fn, m["params"], args, m["ret"])
        if self.this_ty is None:
            return None
        boff = self.em._base_offset(self.this_ty[1], qual)
        if boff is None:
            st = self.em.info.structs.get(self.this_ty[1])
            if st is not None and not st.get("bases"):
                boff = 0  # flat decompiler class: bases sit at 0
            else:
                raise GenFail("qualified base %s not a base of %s"
                              % (qual, self.this_ty[1]))
        if m is None:
            try:
                rust_fn = self.em._emit_method(qual, name)
            except GenFail:
                return None
            owner2, static2, params, ret = self.em._extern_meta[
                (qual, name)]
            if static2:
                return self._call_args(rust_fn, params, args, ret)
        else:
            rust_fn = self.em._emit_method(qual, name)
            if m["body_toks"] is not None:
                params, ret, owner2 = m["params"], m["ret"], owner
            else:
                owner2, static2, params, ret = self.em._extern_meta[
                    (qual, name)]
                if static2:
                    return self._call_args(rust_fn, params, args, ret)
        boff2 = self.em._base_offset(qual, owner2)
        if boff2 is None:
            stq = self.em.info.structs.get(qual)
            if stq is not None and not stq.get("bases"):
                boff2 = 0
            else:
                raise GenFail("method owner not a base: %s" % owner2)
        tot = boff + boff2
        this_rs = "this_" if tot == 0 else "(this_ + %d)" % tot
        return self._call_args(rust_fn, params, args, ret,
                               this_rs=this_rs)

    def _oracle_named(self, name):
        """Oracle experiment fallback for named calls: the table's
        free-function answer for this name.  Returns (info2, entry)
        or None (owner answers are left to the extern path)."""
        try:
            import oracle_wire
            if not oracle_wire.enabled():
                return None
            ans = oracle_wire.method_answer(name, name)
        except Exception:
            return None
        if ans is None or ans.get("owner"):
            return None
        try:
            import gen as _gen
            info2 = _gen._whole_info(ans["unit"])
        except Exception:
            return None
        e = info2.functions.get(ans["name"])
        if e is None or e.get("body_toks") is None:
            return None
        return info2, e

    def _named_call(self, name, args):
        """Resolve a named free function to a bodied definition in
        another unit (unique, parameter-verified).  Returns the call
        or None when no definition applies."""
        if self.em.named_resolver is None:
            return None
        ptys = []
        for a in args:
            try:
                ptys.append(self.typeof_expr(a))
            except GenFail:
                return None
        try:
            info2, e2, o2 = self.em.named_resolver(name, ptys)
        except GenFail as e:
            import oracle_log
            oracle_log.log("named", name=name, params=repr(ptys),
                           ok=False, err=str(e))
            picked = self._oracle_named(name)
            if picked is None:
                return None
            info2, e2 = picked
            rust_fn = self.em._emit_named_function(name, info2)
            return self._call_args(rust_fn, e2["params"], args, e2["ret"])
        if o2 is None:
            rust_fn = self.em._emit_named_function(name, info2)
            return self._call_args(rust_fn, e2["params"], args, e2["ret"])
        # namespaced free function: registered as a method of the
        # namespace-as-class; callable only when it is static
        rust_fn = self.em._emit_method(o2, name)
        _o3, static3, _p, _r = self.em._extern_meta[(o2, name)]
        if static3:
            return self._call_args(rust_fn, _p, args, _r)
        raise GenFail("unmodeled call %s (named: instance method)"
                      % name)

    def _call(self, node):
        _k, fexpr, args, _va = node
        # the clang adapter's dependent-call folding can wrap an
        # already-complete call in a zero-argument call node (a
        # temporary-materialization wrapper around a prvalue): the
        # wrapper is the identity of the inner call.
        if fexpr[0] == "call" and not args:
            return self.expr(fexpr)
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
        # qualified call: Class::Method(...) or ns::func(...)
        if fexpr[0] == "qident":
            r = self._qualified_call(fexpr, args)
            if r is not None:
                return r
            fexpr = ("ident", fexpr[2])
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
            if st.get("builtin_seed"):
                # compiler builtin type (SSE vectors): clang spells a
                # by-value copy of a vector as a construction call;
                # model the copy (and the zero-arg value init) as a
                # fresh fixture cell with the same bytes.
                if len(args) == 1:
                    a_rs, a_ty = self.expr(args[0])
                    if a_ty == ("struct", name) or (
                            a_ty[0] in ("ptr", "ref")
                            and a_ty[1] == ("struct", name)):
                        tmp = "__ctor_tmp_%d" % self.em.counter
                        self.em.counter += 1
                        return ("{ let %s: u32 = env.alloc(%d); "
                                "env.copy_bytes(%s, %s, %d); %s }"
                                % (tmp, st["size"], tmp, a_rs,
                                   st["size"], tmp), ("struct", name))
                if len(args) == 0:
                    tmp = "__ctor_tmp_%d" % self.em.counter
                    self.em.counter += 1
                    zero = "".join(
                        "env.set_fix::<u32>(%s + %d, 0);"
                        % (tmp, off) for off in range(0, st["size"], 4))
                    return ("{ let %s: u32 = env.alloc(%d); %s %s }"
                            % (tmp, st["size"], zero, tmp),
                            ("struct", name))
                raise GenFail("struct construction %s" % name)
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
                        return self._virtual_call(
                            "this_", self.this_ty[1], name, args, m)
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
            # bare method call whose owner class is not in this block:
            # the method-symbol index names every (owner, name) in the
            # binary; keep only owners the static hierarchy proves are
            # bases of the current class (exactly one may remain).
            if self.this_ty is not None and self.em.method_index:
                owners = {o for (k, o, n) in self.em.method_index
                          if n == name and k in ("method", "ctor", "dtor")}
                cands = [o for o in owners
                         if self.em._base_offset(self.this_ty[1], o)
                         is not None]
                if len(cands) == 1:
                    rust_fn = self.em._emit_method(cands[0], name)
                    o2, static2, _p, _r = self.em._extern_meta[
                        (cands[0], name)]
                    if static2:
                        return self._call_args(rust_fn, _p, args, _r)
                    boff = self.em._base_offset(self.this_ty[1], o2)
                    if boff is None:
                        raise GenFail("method owner not a base: %s" % o2)
                    this_rs = "this_" if boff == 0 else "(this_ + %d)" % boff
                    return self._call_args(rust_fn, _p, args, _r,
                                           this_rs=this_rs)
                # binary call-graph disambiguation: among this
                # function's direct callees in the original binary,
                # exactly one may carry this method name.
                if self.em.self_va is not None and self.em.va_target:
                    hits = set()
                    for cva in self.em.call_edges.get(self.em.self_va, ()):
                        tgt = self.em.va_target(cva)
                        if tgt is not None and tgt[1] == name \
                                and tgt[2] in ("method", "ctor", "dtor") \
                                and tgt[0] is not None:
                            hits.add(tgt[0])
                    if len(hits) == 1:
                        owner3 = hits.pop()
                        rust_fn = self.em._emit_method(owner3, name)
                        o2, static2, _p, _r = self.em._extern_meta[
                            (owner3, name)]
                        if static2:
                            return self._call_args(rust_fn, _p, args, _r)
                        boff = self.em._base_offset(self.this_ty[1], o2)
                        if boff is None:
                            st = self.em.info.structs.get(self.this_ty[1])
                            if st is not None and not st.get("bases"):
                                boff = 0  # flat decompiler class
                            else:
                                raise GenFail(
                                    "method owner not a base: %s" % o2)
                        this_rs = "this_" if boff == 0 \
                            else "(this_ + %d)" % boff
                        return self._call_args(rust_fn, _p, args, _r,
                                               this_rs=this_rs)
            # named free function defined in another unit
            r = self._named_call(name, args)
            if r is not None:
                return r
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
            r = self._named_call(name, args)
            if r is not None:
                return r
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
        # ---- gen5 library models ----------------------------------
        # CRT math: the exe's CRT dispatches these to its SSE2 cores
        # (see the crt lane's closure analysis); the Rust libm calls
        # below are the generation-level model, with bit-exactness of
        # the transcendental cores left to the crt lane's ports.
        if name in ("sqrt", "sin", "cos", "tan", "atan", "exp", "log",
                    "floor", "ceil"):
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            a_rs, a_ty = self.expr(args[0])
            v = self.conv(a_rs, a_ty, ("prim", "double"))
            return ("(%s).%s()" % (v, name), ("prim", "double"))
        if name in ("sqrtf", "sinf", "cosf", "tanf", "atanf", "expf",
                    "logf", "floorf", "ceilf"):
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            a_rs, a_ty = self.expr(args[0])
            v = self.conv(a_rs, a_ty, ("prim", "float"))
            return ("(%s).%s()" % (v, name[:-1]), ("prim", "float"))
        if name in ("atan2", "pow", "fmod"):
            if len(args) != 2:
                raise GenFail("unmodeled call %s" % name)
            a_rs, a_ty = self.expr(args[0])
            b_rs, b_ty = self.expr(args[1])
            a = self.conv(a_rs, a_ty, ("prim", "double"))
            b = self.conv(b_rs, b_ty, ("prim", "double"))
            if name == "fmod":
                return ("((%s) %% (%s))" % (a, b), ("prim", "double"))
            return ("(%s).%s(%s)" % (a, name + "f" if name == "pow"
                                     else name, b), ("prim", "double"))
        if name == "abs":
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            a_rs, a_ty = self.expr(args[0])
            if is_int(a_ty):
                v = self.conv(a_rs, a_ty, ("prim", "int"))
                return ("(%s).wrapping_abs()" % v, ("prim", "int"))
            raise GenFail("unmodeled call %s" % name)
        if name == "rand":
            if args:
                raise GenFail("unmodeled call %s" % name)
            return ("env.crt_rand()", ("prim", "int"))
        if name in ("strcmp", "memcmp", "NiStricmp"):
            if name == "memcmp":
                if len(args) != 3:
                    raise GenFail("unmodeled call %s" % name)
            elif len(args) != 2:
                raise GenFail("unmodeled call %s" % name)
            a_rs, a_ty = self.expr(args[0])
            b_rs, b_ty = self.expr(args[1])
            a = self.conv(a_rs, a_ty, ("ptr", ("prim", "char")))
            b = self.conv(b_rs, b_ty, ("ptr", ("prim", "char")))
            fold = ""
            if name == "NiStricmp":
                fold = ("let __x = if __x >= 65 && __x <= 90 "
                        "{ __x + 32 } else { __x }; "
                        "let __y = if __y >= 65 && __y <= 90 "
                        "{ __y + 32 } else { __y }; ")
            if name == "memcmp":
                n_rs, _n_ty = self.expr(args[2])
                return ("({ let __a = %s; let __b = %s; "
                        "let __n = %s as u32; let mut __i: u32 = 0; "
                        "let mut __r: i32 = 0; while __i < __n { "
                        "let __x = env.fix::<u8>(__a + __i); "
                        "let __y = env.fix::<u8>(__b + __i); "
                        "if __x != __y { __r = (__x as i32) - (__y as i32); "
                        "break; } __i += 1; } __r })"
                        % (a, b, n_rs), ("prim", "int"))
            return ("({ let __a = %s; let __b = %s; let mut __i: u32 = 0; "
                    "loop { let __x = env.fix::<u8>(__a + __i); "
                    "let __y = env.fix::<u8>(__b + __i); %s"
                    "if __x != __y { break (__x as i32) - (__y as i32); } "
                    "if __x == 0 { break 0; } __i += 1; } })"
                    % (a, b, fold), ("prim", "int"))
        if name == "strcpy_s":
            if len(args) != 3:
                raise GenFail("unmodeled call %s" % name)
            d_rs, d_ty = self.expr(args[0])
            z_rs, _z_ty = self.expr(args[1])
            s_rs, s_ty = self.expr(args[2])
            d = self.conv(d_rs, d_ty, ("ptr", ("prim", "char")))
            s = self.conv(s_rs, s_ty, ("ptr", ("prim", "char")))
            return ("({ let __d = %s; let __z = %s as u32; let __s = %s; "
                    "let mut __i: u32 = 0; while __i + 1 < __z { "
                    "let __c = env.fix::<u8>(__s + __i); "
                    "env.set_fix::<u8>(__d + __i, __c); "
                    "if __c == 0 { break; } __i += 1; } "
                    "if __z > 0 { env.set_fix::<u8>(__d + __i, 0); } "
                    "0 })" % (d, z_rs, s), ("prim", "int"))
        if name == "memmove_s":
            if len(args) != 4:
                raise GenFail("unmodeled call %s" % name)
            d_rs, d_ty = self.expr(args[0])
            _z_rs, _z_ty = self.expr(args[1])
            s_rs, s_ty = self.expr(args[2])
            n_rs, _n_ty = self.expr(args[3])
            d = self.conv(d_rs, d_ty, ("ptr", ("prim", "char")))
            s = self.conv(s_rs, s_ty, ("ptr", ("prim", "char")))
            return ("({ env.fix_memcpy(%s, %s, %s as u32); 0 })"
                    % (d, s, n_rs), ("prim", "int"))
        if name == "strchr":
            if len(args) != 2:
                raise GenFail("unmodeled call %s" % name)
            a_rs, a_ty = self.expr(args[0])
            c_rs, _c_ty = self.expr(args[1])
            a = self.conv(a_rs, a_ty, ("ptr", ("prim", "char")))
            return ("({ let __a = %s; let __c = (%s as u8); "
                    "let mut __i: u32 = 0; loop { "
                    "let __x = env.fix::<u8>(__a + __i); "
                    "if __x == __c { break __a + __i; } "
                    "if __x == 0 { break PTR_NULL; } __i += 1; } })"
                    % (a, c_rs), ("ptr", ("prim", "char")))
        if name == "tolower":
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            a_rs, a_ty = self.expr(args[0])
            v = self.conv(a_rs, a_ty, ("prim", "int"))
            return ("(if %s >= 65 && %s <= 90 { %s + 32 } else { %s })"
                    % (v, v, v, v), ("prim", "int"))
        # Win32 interlocked family: single-threaded read-modify-write
        # is the exact semantics (the harness runs one thread).
        if name in ("InterlockedIncrement", "InterlockedDecrement"):
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            p_rs, p_ty = self.expr(args[0])
            p = self.conv(p_rs, p_ty, ("ptr", ("prim", "int")))
            d = "+ 1" if name == "InterlockedIncrement" else "- 1"
            return ("({ let __v = env.fix::<i32>(%s) %s; "
                    "env.set_fix::<i32>(%s, __v); __v })"
                    % (p, d, p), ("prim", "int"))
        if name == "InterlockedCompareExchange":
            if len(args) != 3:
                raise GenFail("unmodeled call %s" % name)
            p_rs, p_ty = self.expr(args[0])
            e_rs, _e_ty = self.expr(args[1])
            c_rs, _c_ty = self.expr(args[2])
            p = self.conv(p_rs, p_ty, ("ptr", ("prim", "int")))
            return ("({ let __o = env.fix::<i32>(%s); "
                    "if __o == (%s as i32) { env.set_fix::<i32>(%s, %s as i32); } "
                    "__o })" % (p, c_rs, p, e_rs), ("prim", "int"))
        if name == "InterlockedExchange":
            if len(args) != 2:
                raise GenFail("unmodeled call %s" % name)
            p_rs, p_ty = self.expr(args[0])
            e_rs, _e_ty = self.expr(args[1])
            p = self.conv(p_rs, p_ty, ("ptr", ("prim", "int")))
            return ("({ let __o = env.fix::<i32>(%s); "
                    "env.set_fix::<i32>(%s, %s as i32); __o })"
                    % (p, p, e_rs), ("prim", "int"))
        # Win32 synchronization / system: no observable state change
        # in the single-threaded harness model beyond argument
        # evaluation (critical-section internals are not part of the
        # compared computation trace for these rows).
        if name in ("EnterCriticalSection", "LeaveCriticalSection",
                    "InitializeCriticalSection", "DeleteCriticalSection",
                    "fnv_EnterCriticalSection", "fnv_LeaveCriticalSection"):
            # the fnv_ forms are dllimport wrappers of the same Win32
            # entry points (declared so in the canon units themselves)
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            self.expr(args[0])
            return ("()", ("prim", "void"))
        if name == "fnv_SinCos":
            # project x87 helper (fnv_asm_helpers.h): writes sin and
            # cos of the angle through its two reference arguments
            if len(args) != 3:
                raise GenFail("unmodeled call %s" % name)
            a_rs, a_ty = self.expr(args[0])
            v = self.conv(a_rs, a_ty, ("prim", "double"))
            _g1, set_s, _t1 = self.lvalue(args[1])
            _g2, set_c, _t2 = self.lvalue(args[2])
            self.out.append(set_s("((%s).sin() as f32)" % v))
            self.out.append(set_c("((%s).cos() as f32)" % v))
            return ("()", ("prim", "void"))
        if name == "TlsGetValue":
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            a_rs, _a_ty = self.expr(args[0])
            return ("env.tls_get(%s as u32)" % a_rs,
                    ("ptr", ("prim", "void")))
        if name == "TlsSetValue":
            if len(args) != 2:
                raise GenFail("unmodeled call %s" % name)
            a_rs, _a_ty = self.expr(args[0])
            v_rs, v_ty = self.expr(args[1])
            v = self.conv(v_rs, v_ty, ("ptr", ("prim", "void")))
            return ("({ env.tls_set(%s as u32, %s); 1 })"
                    % (a_rs, v), ("prim", "int"))
        if name == "GetTickCount":
            if args:
                raise GenFail("unmodeled call %s" % name)
            return ("env.tick_count()", ("prim", "unsigned int"))
        if name == "GetCurrentThreadId":
            if args:
                raise GenFail("unmodeled call %s" % name)
            return ("env.thread_id", ("prim", "unsigned int"))
        if name == "QueryPerformanceFrequency":
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            p_rs, p_ty = self.expr(args[0])
            p = self.conv(p_rs, p_ty, ("ptr", ("prim", "void")))
            return ("({ env.set_fix::<u64>(%s, 10000000); 1 })" % p,
                    ("prim", "int"))
        if name == "Sleep":
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            self.expr(args[0])
            return ("()", ("prim", "void"))
        if name == "WaitForSingleObject":
            if len(args) != 2:
                raise GenFail("unmodeled call %s" % name)
            self.expr(args[0])
            self.expr(args[1])
            return ("0", ("prim", "unsigned int"))
        # compiler intrinsics / allocation
        if name == "_alloca":
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            a_rs, _a_ty = self.expr(args[0])
            return ("env.alloc(%s as usize)" % a_rs,
                    ("ptr", ("prim", "void")))
        if name in ("_byteswap_ulong", "_byteswap_ushort",
                    "_byteswap_uint64"):
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            a_rs, a_ty = self.expr(args[0])
            src = {"_byteswap_ulong": "unsigned int",
                   "_byteswap_ushort": "unsigned short",
                   "_byteswap_uint64": "unsigned long long"}[name]
            v = self.conv(a_rs, a_ty, ("prim", src))
            return ("(%s).swap_bytes()" % v, ("prim", src))
        if name in ("_ReadWriteBarrier", "_WriteBarrier", "_ReadBarrier"):
            return ("()", ("prim", "void"))
        if name == "__assume":
            # the argument is not evaluated by the original either
            return ("()", ("prim", "void"))
        if name == "__ArrayUnwind":
            # EH unwind helper: runs only on exception paths, which
            # the model does not take; arguments are evaluated for
            # their side effects
            for a in args:
                self.expr(a)
            return ("()", ("prim", "void"))
        if name in ("NiMalloc", "_NiMalloc", "NiMemAlloc"):
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            a_rs, _a_ty = self.expr(args[0])
            return ("env.alloc(%s as usize)" % a_rs,
                    ("ptr", ("prim", "void")))
        if name in ("NiFree", "NiFreeAlias", "_NiFree", "_NiFreeAlias"):
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            self.expr(args[0])
            return ("()", ("prim", "void"))
        if name == "_delete":
            # MSVC deleting-destructor free (pointer, size): the
            # destructor itself is a separate function; the memory
            # release is a no-op in the environment model, exactly
            # like NiFree above
            if len(args) != 2:
                raise GenFail("unmodeled call %s" % name)
            for a in args:
                self.expr(a)
            return ("()", ("prim", "void"))
        if name == "atexit":
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            # registration order is observable only at process exit,
            # outside a function-level case; the handler identity is
            # validated by resolving the argument expression
            self.expr(args[0])
            return ("0", ("prim", "int"))
        if name == "fnv_FloatToInt":
            if len(args) != 1:
                raise GenFail("unmodeled call %s" % name)
            a_rs, a_ty = self.expr(args[0])
            v = self.conv(a_rs, a_ty, ("prim", "double"))
            return ("(env.x87_to_i64(%s) as i32)" % v, ("prim", "int"))
        if name in ("FUN_00c0050a", "__RTDynamicCast"):
            if len(args) != 5:
                raise GenFail("unmodeled call %s (rtcast arity)" % name)
            if args[1][0] != "num" or int(args[1][1], 0) != 0:
                raise GenFail("unmodeled call %s (rtcast vfdelta)" % name)

            def _td_va(node):
                if node[0] == "un" and node[1] == "&":
                    node = node[2]
                if node[0] == "num":
                    # some blocks pass the type descriptors as raw
                    # integer address constants
                    try:
                        return int(node[1], 0)
                    except ValueError:
                        return None
                if node[0] in ("ident", "qident"):
                    nm = node[1] if node[0] == "ident" else node[2]
                    mm = re.fullmatch(r"DAT_([0-9a-fA-F]{8})", nm or "")
                    if mm:
                        return int(mm.group(1), 16)
                return None

            dst_va = _td_va(args[3])
            if dst_va is None or self.em.td_class is None:
                raise GenFail("unmodeled call %s (rtcast td)" % name)
            dst_cls = self.em.td_class(dst_va)
            if dst_cls is None:
                raise GenFail("unmodeled call %s (rtcast td class)"
                              % name)
            src_cls = None
            src_va = _td_va(args[2])
            if src_va is not None:
                src_cls = self.em.td_class(src_va)
            o_rs, o_ty = self.expr(args[0])
            if src_cls is None:
                if o_ty[0] in ("ptr", "ref") and o_ty[1][0] == "struct":
                    src_cls = o_ty[1][1]
                else:
                    raise GenFail("unmodeled call %s (rtcast src)"
                                  % name)
            o = self.conv(o_rs, o_ty, ("ptr", ("prim", "void")))
            return (self.em.dynamic_cast_rs(o, src_cls, dst_cls),
                    ("ptr", ("prim", "void")))
        # ---- SSE intrinsics (_mm_*) -------------------------------
        if name.startswith("_mm_"):
            r = self._sse(name, args)
            if r is not None:
                return r
        return None

    def _sse_addr(self, node):
        """Fixture address of an expression holding a 128-bit vector
        value (a struct cell) or pointing at one."""
        rs, ty = self.expr(node)
        if ty[0] in ("ptr", "ref", "struct"):
            return rs
        raise GenFail("sse operand type %r" % (ty,))

    def _sse(self, name, args):
        """Models for the _mm_* SSE intrinsics.  A __m128/__m128i
        value is a 16-byte fixture cell whose address is the value
        expression; lanes are read/written with env.fix/set_fix.
        rcp/rsqrt are the hardware's approximate instructions; they
        are modeled with the exact reciprocal here and flagged for
        the FP calibration pass (same status as the libm CRT
        models).  Returns (rs, ty) or None when unmodeled."""
        M128 = ("struct", "__m128")
        M128I = ("struct", "__m128i")
        VOID = ("prim", "void")

        def cell(lanes, lty):
            parts = []
            for i, e in enumerate(lanes):
                parts.append("env.set_fix::<%s>(__t + %d, %s);"
                             % (lty, 4 * i, e))
            return ("{ let __t: u32 = env.alloc(16); %s __t }"
                    % "".join(parts))

        def rd(addr, off, lty="f32"):
            return "env.fix::<%s>(%s + %d)" % (lty, addr, off)

        def binop(a_node, b_node, lty, fmt, ret):
            a = self._sse_addr(a_node)
            b = self._sse_addr(b_node)
            lanes = []
            for i in range(4):
                off = 4 * i
                lanes.append("({ let __x = %s; let __y = %s; %s })"
                             % (rd(a, off, lty), rd(b, off, lty),
                                fmt % ("__x", "__y")))
            return (cell(lanes, lty), ret)

        def binop_ss(a_node, b_node, fmt):
            a = self._sse_addr(a_node)
            b = self._sse_addr(b_node)
            lanes = ["({ let __x = %s; let __y = %s; %s })"
                     % (rd(a, 0), rd(b, 0), fmt % ("__x", "__y"))]
            for i in (1, 2, 3):
                lanes.append(rd(a, 4 * i))
            return (cell(lanes, "f32"), M128)

        def unop(a_node, fmt, lty="f32", ret=None, wty=None):
            a = self._sse_addr(a_node)
            lanes = [fmt % rd(a, 4 * i, lty) for i in range(4)]
            return (cell(lanes, wty or lty), ret or M128)

        def cmpop(a_node, b_node, fmt, ss):
            a = self._sse_addr(a_node)
            b = self._sse_addr(b_node)

            def one(off):
                return ("(if { let __x = %s; let __y = %s; %s }"
                        " { 4294967295u32 } else { 0u32 })"
                        % (rd(a, off), rd(b, off),
                           fmt % ("__x", "__y")))
            if ss:
                lanes = [one(0)] + [rd(a, 4 * i, "u32") for i in (1, 2, 3)]
                return (cell(lanes, "u32"), M128)
            return (cell([one(4 * i) for i in range(4)], "u32"), M128)

        def scalar(node):
            rs, ty = self.expr(node)
            return self.conv(rs, ty, ("prim", "float"))

        def scalar_local(node):
            """&local for a scalar local: (rust_name, ty) or None.
            Scalar locals are plain Rust variables, not fixture
            cells, so stores/loads through their address are modeled
            as direct reads/writes of the variable."""
            if node[0] == "un" and node[1] == "&" \
                    and node[2][0] == "ident":
                nm = node[2][1]
                if nm in self.locals:
                    ty, rn = self.locals[nm]
                    if ty[0] == "prim":
                        return rn, ty
            return None

        def imm(node):
            if node[0] == "num":
                return int(node[1], 0)
            raise GenFail("sse immediate form %s" % (node[0],))

        arith = {"add": "%s + %s", "sub": "%s - %s", "mul": "%s * %s",
                 "div": "%s / %s"}
        for op, fmt in arith.items():
            if name == "_mm_%s_ps" % op:
                return binop(args[0], args[1], "f32", fmt, M128)
            if name == "_mm_%s_ss" % op:
                return binop_ss(args[0], args[1], fmt)
        if name in ("_mm_min_ps", "_mm_max_ps"):
            op = "<" if name == "_mm_min_ps" else ">"
            a = self._sse_addr(args[0])
            b = self._sse_addr(args[1])
            lanes = []
            for i in range(4):
                off = 4 * i
                lanes.append("({ let __x = %s; let __y = %s; "
                             "if __x %s __y { __x } else { __y } })"
                             % (rd(a, off), rd(b, off), op))
            return (cell(lanes, "f32"), M128)
        if name in ("_mm_min_ss", "_mm_max_ss"):
            op = "<" if name == "_mm_min_ss" else ">"
            a = self._sse_addr(args[0])
            b = self._sse_addr(args[1])
            lanes = ["({ let __x = %s; let __y = %s; "
                     "if __x %s __y { __x } else { __y } })"
                     % (rd(a, 0), rd(b, 0), op)]
            lanes += [rd(a, 4 * i) for i in (1, 2, 3)]
            return (cell(lanes, "f32"), M128)
        for nm, fmt in (("_mm_and_ps", "%s & %s"), ("_mm_or_ps", "%s | %s"),
                        ("_mm_xor_ps", "%s ^ %s"),
                        ("_mm_andnot_ps", "(%s ^ 4294967295u32) & %s")):
            if name == nm:
                return binop(args[0], args[1], "u32", fmt, M128)
        cmps = {"cmpeq": "%s == %s", "cmplt": "%s < %s",
                "cmple": "%s <= %s", "cmpgt": "%s > %s",
                "cmpge": "%s >= %s", "cmpneq": "%s != %s",
                "cmpunord": "%s.is_nan() || %s.is_nan()",
                "cmpord": "!%s.is_nan() && !%s.is_nan()"}
        for cop, fmt in cmps.items():
            if name == "_mm_%s_ps" % cop:
                return cmpop(args[0], args[1], fmt, False)
            if name == "_mm_%s_ss" % cop:
                return cmpop(args[0], args[1], fmt, True)
        if name in ("_mm_sqrt_ps", "_mm_rsqrt_ps", "_mm_rcp_ps"):
            if name == "_mm_sqrt_ps":
                return unop(args[0], "(%s).sqrt()")
            if name == "_mm_rsqrt_ps":
                return unop(args[0], "(1.0f32 / (%s).sqrt())")
            return unop(args[0], "(1.0f32 / %s)")
        if name in ("_mm_sqrt_ss", "_mm_rsqrt_ss", "_mm_rcp_ss"):
            a = self._sse_addr(args[0])
            if name == "_mm_sqrt_ss":
                e0 = "(%s).sqrt()" % rd(a, 0)
            elif name == "_mm_rsqrt_ss":
                e0 = "(1.0f32 / (%s).sqrt())" % rd(a, 0)
            else:
                e0 = "(1.0f32 / %s)" % rd(a, 0)
            lanes = [e0] + [rd(a, 4 * i) for i in (1, 2, 3)]
            return (cell(lanes, "f32"), M128)
        if name == "_mm_cvtss_f32":
            a = self._sse_addr(args[0])
            return (rd(a, 0), ("prim", "float"))
        if name == "_mm_cvtepi32_ps":
            return unop(args[0], "((%s) as f32)", lty="i32", wty="f32")
        if name in ("_mm_cvtps_epi32", "_mm_cvttps_epi32"):
            a = self._sse_addr(args[0])
            if name == "_mm_cvtps_epi32":
                lanes = ["((%s).round_ties_even() as i32)" % rd(a, 4 * i)
                         for i in range(4)]
            else:
                lanes = ["((%s) as i32)" % rd(a, 4 * i) for i in range(4)]
            return (cell(lanes, "i32"), M128I)
        if name == "_mm_movemask_ps":
            a = self._sse_addr(args[0])
            terms = " | ".join(
                "((%s >> 31) << %d)" % (rd(a, 4 * i, "u32"), i)
                for i in range(4))
            return ("((%s) as i32)" % terms, ("prim", "int"))
        if name == "_mm_movemask_epi8":
            a = self._sse_addr(args[0])
            terms = " | ".join(
                "(((%s as u32) >> 7) << %d)" % (rd(a, i, "u8"), i)
                for i in range(16))
            return ("((%s) as i32)" % terms, ("prim", "int"))
        if name in ("_mm_load_ps", "_mm_loadu_ps", "_mm_load_si128"):
            p = self._sse_addr(args[0])
            ret = M128I if name == "_mm_load_si128" else M128
            return ("{ let __t: u32 = env.alloc(16); "
                    "env.copy_bytes(__t, %s, 16); __t }" % p, ret)
        if name == "_mm_load_ss":
            sl = scalar_local(args[0])
            if sl is not None:
                rn, ty = sl
                v = self.conv(rn, ty, ("prim", "float"))
                return (cell([v, "0.0", "0.0", "0.0"], "f32"), M128)
            p = self._sse_addr(args[0])
            return (cell([rd(p, 0), "0.0", "0.0", "0.0"], "f32"), M128)
        if name in ("_mm_load_ps1", "_mm_load1_ps"):
            p = self._sse_addr(args[0])
            v = rd(p, 0)
            return (cell([v, v, v, v], "f32"), M128)
        if name in ("_mm_store_ps", "_mm_storeu_ps", "_mm_store_si128"):
            p = self._sse_addr(args[0])
            a = self._sse_addr(args[1])
            return ("{ env.copy_bytes(%s, %s, 16); }" % (p, a), VOID)
        if name == "_mm_store_ss":
            a = self._sse_addr(args[1])
            sl = scalar_local(args[0])
            if sl is not None:
                rn, ty = sl
                v = self.conv(rd(a, 0), ("prim", "float"), ty)
                return ("{ %s = %s; }" % (rn, v), VOID)
            p = self._sse_addr(args[0])
            return ("{ env.set_fix::<f32>(%s, %s); }" % (p, rd(a, 0)),
                    VOID)
        if name == "_mm_store1_ps":
            p = self._sse_addr(args[0])
            a = self._sse_addr(args[1])
            v = rd(a, 0)
            parts = "".join("env.set_fix::<f32>(%s + %d, %s);"
                            % (p, 4 * i, v) for i in range(4))
            return ("{ %s }" % parts, VOID)
        if name in ("_mm_setzero_ps", "_mm_setzero_si128"):
            ret = M128I if name.endswith("si128") else M128
            return (cell(["0.0", "0.0", "0.0", "0.0"], "f32"), ret)
        if name == "_mm_set_ss":
            v = scalar(args[0])
            return (cell([v, "0.0", "0.0", "0.0"], "f32"), M128)
        if name in ("_mm_set1_ps", "_mm_set_ps1"):
            v = scalar(args[0])
            return (cell([v, v, v, v], "f32"), M128)
        if name == "_mm_set_ps":
            vs = [scalar(args[i]) for i in range(4)]
            return (cell([vs[3], vs[2], vs[1], vs[0]], "f32"), M128)
        if name == "_mm_setr_ps":
            vs = [scalar(args[i]) for i in range(4)]
            return (cell(vs, "f32"), M128)
        if name == "_mm_move_ss":
            a = self._sse_addr(args[0])
            b = self._sse_addr(args[1])
            lanes = [rd(b, 0)] + [rd(a, 4 * i) for i in (1, 2, 3)]
            return (cell(lanes, "f32"), M128)
        if name == "_mm_movelh_ps":
            a = self._sse_addr(args[0])
            b = self._sse_addr(args[1])
            lanes = [rd(a, 0), rd(a, 4), rd(b, 0), rd(b, 4)]
            return (cell(lanes, "f32"), M128)
        if name == "_mm_movehl_ps":
            a = self._sse_addr(args[0])
            b = self._sse_addr(args[1])
            lanes = [rd(b, 8), rd(b, 12), rd(a, 8), rd(a, 12)]
            return (cell(lanes, "f32"), M128)
        if name in ("_mm_unpacklo_ps", "_mm_unpackhi_ps"):
            a = self._sse_addr(args[0])
            b = self._sse_addr(args[1])
            base = (0, 4) if name == "_mm_unpacklo_ps" else (8, 12)
            lanes = [rd(a, base[0]), rd(b, base[0]),
                     rd(a, base[1]), rd(b, base[1])]
            return (cell(lanes, "f32"), M128)
        if name == "_mm_shuffle_ps":
            a = self._sse_addr(args[0])
            b = self._sse_addr(args[1])
            m = imm(args[2])
            lanes = [rd(a, 4 * (m & 3)), rd(a, 4 * ((m >> 2) & 3)),
                     rd(b, 4 * ((m >> 4) & 3)), rd(b, 4 * ((m >> 6) & 3))]
            return (cell(lanes, "f32"), M128)
        if name in ("_mm_slli_epi32", "_mm_srli_epi32", "_mm_srai_epi32"):
            a = self._sse_addr(args[0])
            n = imm(args[1])
            if name == "_mm_slli_epi32":
                fmt, lty = "((%%s) << %d)" % n, "u32"
                lanes = [fmt % rd(a, 4 * i, "u32") for i in range(4)]
                return (cell(lanes, "u32"), M128I)
            if name == "_mm_srli_epi32":
                lanes = ["((%s) >> %d)" % (rd(a, 4 * i, "u32"), n)
                         for i in range(4)]
                return (cell(lanes, "u32"), M128I)
            lanes = ["((%s) >> %d)" % (rd(a, 4 * i, "i32"), n)
                     for i in range(4)]
            return (cell(lanes, "i32"), M128I)
        if name in ("_mm_add_epi32", "_mm_sub_epi32"):
            fmt = ("%s.wrapping_add(%s)" if name == "_mm_add_epi32"
                   else "%s.wrapping_sub(%s)")
            return binop(args[0], args[1], "u32", fmt, M128I)
        if name in ("_mm_castps_si128", "_mm_castsi128_ps",
                    "_mm_castps_pd", "_mm_castpd_ps",
                    "_mm_castpd_si128", "_mm_castsi128_pd"):
            a = self._sse_addr(args[0])
            ret = {"_mm_castps_si128": M128I, "_mm_castsi128_ps": M128,
                   "_mm_castps_pd": ("struct", "__m128d"),
                   "_mm_castpd_ps": M128,
                   "_mm_castpd_si128": M128I,
                   "_mm_castsi128_pd": ("struct", "__m128d")}[name]
            return (a, ret)
        if name == "_mm_prefetch":
            self.expr(args[0])
            return ("()", VOID)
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
            return self._virtual_call(base, sname, meth, args, m)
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
                if init[0] == "initlist":
                    self._fill_agg(rn, ty, init[2])
                elif init[0] == "ctorinit":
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
                if init[0] == "initlist":
                    self._fill_agg(rn, ty, init[2])
                elif init[0] == "str" and ty[1][0] == "prim" \
                        and ty[1][1] in ("char", "signed char",
                                         "unsigned char"):
                    self._fill_char_array(rn, ty, init)
                else:
                    raise GenFail("array local init")
            return
        if init is not None and init[0] == "initlist":
            # scalar/pointer local with a list initializer (text
            # path; the adapter already unwraps these)
            if len(init[2]) == 1 and init[2][0][0] != "desig":
                init = init[2][0]
                if init[0] == "initlist":
                    raise GenFail("nested scalar initlist")
            elif len(init[2]) == 0:
                init = None
            else:
                raise GenFail("scalar initlist with %d elements"
                              % len(init[2]))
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
