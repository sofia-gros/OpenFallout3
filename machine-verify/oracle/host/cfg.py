#!/usr/bin/env python3
"""General fallback: statement-level CFG lowering for the generator.

Used when the structured emitter meets a statement form it cannot nest
(switch, goto/labels). The whole function body is lowered to an explicit
control-flow graph rendered as a Rust state machine:

    let mut __pc: u32 = ENTRY;
    loop { match __pc { B => { <statements> __pc = NEXT; } ... } }

Properties (the design contract for the fallback):
- No information is dropped. Expressions go through the exact same
  modeled expression translator as the structured path (FnCtx.expr);
  only control flow is made explicit. Evaluation order, iteration
  counts, side effects and constants are preserved by construction:
  each source statement lands in exactly one block, blocks are chained
  by the same edges the source control flow defines, switch dispatch
  compares the discriminant against the case constants in source order,
  fallthrough is the edge from a segment's end to the next segment, and
  break/continue/goto are edges to the same targets as in the source.
- Statements outside the model (try, or expressions the expression
  translator rejects) still abort the row with the usual GenFail; the
  lowering never approximates a statement away.
- Local declarations are hoisted to the function prologue (one slot per
  name, in first-appearance order), because Rust match arms do not
  share scope. Initializers still execute at the declaration point.
  This changes only WHERE an uninitialized slot is created, never a
  value or an evaluation order.
"""
from emit import GenFail, rust_type, type_size, _zero
from cpp import is_scalar


class Block:
    __slots__ = ("stmts", "term")

    def __init__(self):
        self.stmts = []
        self.term = None  # ("fall",k) ("branch",cond,kt,kf)
        # ("switch", var, [(val_rs, k)], kelse) ("exit",)


def _walk_stmts(stmts, fn):
    for s in stmts:
        fn(s)
        k = s[0]
        if k == "block":
            _walk_stmts(s[1], fn)
        elif k == "if":
            _walk_stmts([s[2]], fn)
            if s[3] is not None:
                _walk_stmts([s[3]], fn)
        elif k == "while":
            _walk_stmts([s[2]], fn)
        elif k == "dowhile":
            _walk_stmts([s[1]], fn)
        elif k == "for":
            if s[1] is not None:
                _walk_stmts([s[1]], fn)
            _walk_stmts([s[4]], fn)
        elif k == "switch":
            _walk_stmts([x for x in s[2] if x[0] not in ("case", "default")],
                        fn)
        elif k == "try":
            _walk_stmts([s[1]], fn)
        elif k == "seh_finally":
            _walk_stmts([s[1]], fn)
            _walk_stmts([s[2]], fn)
        elif k == "seh_except":
            _walk_stmts([s[1]], fn)
            _walk_stmts([s[3]], fn)


class CfgBuilder:
    def __init__(self, em, ctx):
        self.em = em
        self.ctx = ctx
        self.blocks = []
        self.labels = {}
        self.fin_stack = []   # {"nv": next-var name, "et_ret": block id}
        self.fin_counter = 0
        self.ret_block = None
        self.exit_block = None

    def new_block(self):
        self.blocks.append(Block())
        return len(self.blocks) - 1

    def fill(self, bid, fn):
        saved = self.ctx.out
        self.ctx.out = self.blocks[bid].stmts
        try:
            fn()
        finally:
            self.ctx.out = saved

    # ---------------- translation ----------------
    def translate_seq(self, stmts, succ, loops):
        entry = succ
        for s in reversed(stmts):
            entry = self.translate_stmt(s, entry, loops)
        return entry

    def translate_stmt(self, s, succ, loops):
        k = s[0]
        ctx = self.ctx
        if k == "block":
            return self.translate_seq(s[1], succ, loops)
        if k == "label":
            bid = self.labels[s[1]]
            self.blocks[bid].term = ("fall", succ)
            return bid
        if k == "goto":
            bid = self.new_block()
            self.blocks[bid].term = ("fall", self.labels[s[1]])
            return bid
        if k == "break":
            if loops is None:
                raise GenFail("break outside loop (cfg)")
            bid = self.new_block()
            self.blocks[bid].term = ("fall", loops[0])
            return bid
        if k == "continue":
            if loops is None:
                raise GenFail("continue outside loop (cfg)")
            bid = self.new_block()
            self.blocks[bid].term = ("fall", loops[1])
            return bid
        if k == "return":
            if not self.fin_stack:
                bid = self.new_block()
                self.fill(bid, lambda: ctx.stmt(s))
                self.blocks[bid].term = ("fall", succ)
                return bid
            # return inside __try: stash the value, run the finally
            # chain first (its exit dispatch performs the real return)
            bid = self.new_block()
            top = self.fin_stack[-1]

            def f():
                if s[1] is not None and ctx.ret_ty is not None \
                        and ctx.ret_ty != ("prim", "void"):
                    v_rs, v_ty = ctx.expr(s[1])
                    ctx.out.append("__ret_slot = %s;"
                                   % ctx.conv(v_rs, v_ty, ctx.ret_ty))
                elif s[1] is not None:
                    ctx.expr(s[1])
                self.blocks[bid].term = ("fall", top["et_ret"])
            self.fill(bid, f)
            return bid
        if k == "expr":
            bid = self.new_block()
            self.fill(bid, lambda: ctx.stmt(s))
            self.blocks[bid].term = ("fall", succ)
            return bid
        if k == "decl":
            bid = self.new_block()
            self.fill(bid, lambda: self._decl_init(s))
            self.blocks[bid].term = ("fall", succ)
            return bid
        if k == "if":
            then_e = self.translate_stmt(s[2], succ, loops)
            else_e = self.translate_stmt(s[3], succ, loops) \
                if s[3] is not None else succ
            bid = self.new_block()

            def f():
                c_rs, c_ty = ctx.expr(s[1])
                self.blocks[bid].term = ("branch", ctx.truthy(c_rs, c_ty),
                                         then_e, else_e)
            self.fill(bid, f)
            return bid
        if k == "while":
            hdr = self.new_block()
            body_e = self.translate_stmt(s[2], hdr, (succ, hdr))

            def f():
                c_rs, c_ty = ctx.expr(s[1])
                self.blocks[hdr].term = ("branch", ctx.truthy(c_rs, c_ty),
                                         body_e, succ)
            self.fill(hdr, f)
            return hdr
        if k == "dowhile":
            cond_b = self.new_block()
            body_e = self.translate_stmt(s[1], cond_b, (succ, cond_b))

            def f():
                c_rs, c_ty = ctx.expr(s[2])
                self.blocks[cond_b].term = ("branch", ctx.truthy(c_rs, c_ty),
                                            body_e, succ)
            self.fill(cond_b, f)
            return body_e
        if k == "for":
            _k, init, cond, inc, body = s
            inc_b = self.new_block()
            hdr = self.new_block()
            body_e = self.translate_stmt(body, inc_b, (succ, inc_b))

            def fi():
                if inc is not None:
                    if inc[0] in ("assign", "pre", "post", "call"):
                        ctx.expr(inc)
                    else:
                        rs, _t = ctx.expr(inc)
                        ctx.out.append("let _ = %s;" % rs)
                self.blocks[inc_b].term = ("fall", hdr)
            self.fill(inc_b, fi)

            def fh():
                if cond is None:
                    self.blocks[hdr].term = ("branch", "true", body_e, succ)
                else:
                    c_rs, c_ty = ctx.expr(cond)
                    self.blocks[hdr].term = ("branch",
                                             ctx.truthy(c_rs, c_ty),
                                             body_e, succ)
            self.fill(hdr, fh)
            if init is not None:
                return self.translate_stmt(init, hdr, loops)
            return hdr
        if k == "switch":
            return self._switch(s, succ, loops)
        if k == "seh_finally":
            return self._seh_finally(s, succ, loops)
        if k == "seh_except":
            raise GenFail("unsupported statement __except")
        if k == "try":
            raise GenFail("unsupported statement try")
        raise GenFail("statement kind %s (cfg)" % k)

    def _seh_finally(self, s, succ, loops):
        """__try { body } __finally { fin }: fin runs on every modeled
        exit from body (fall-through, return, break, continue). The
        finally sequence is entered through trampoline blocks that
        record the exit kind in a per-finally variable; the finally's
        exit block dispatches on it. Exceptions do not exist in the
        model; on the canon side an exception in body still runs fin
        and then propagates out of the driver, so the row cannot be
        judged a pass from a divergent trace."""
        _k, body, fin = s
        for subtree in (body, fin):
            labs = set()
            gotos = []

            def probe(x):
                if x[0] == "label":
                    labs.add(x[1])
                elif x[0] == "goto":
                    gotos.append(x[1])
            _walk_stmts([subtree], probe)
            for g in gotos:
                if g not in labs:
                    raise GenFail("goto crossing __finally")
        idx = self.fin_counter
        self.fin_counter += 1
        nv = "__fin_next_%d" % idx
        exit_b = self.new_block()
        fin_entry = self.translate_stmt(fin, exit_b, loops)
        ets = {}
        for code, nm in ((0, "fall"), (1, "ret"), (2, "break"), (3, "cont")):
            b = self.new_block()
            self.blocks[b].stmts.append("%s = %d;" % (nv, code))
            self.blocks[b].term = ("fall", fin_entry)
            ets[nm] = b
        chain_ret = self.fin_stack[-1]["et_ret"] if self.fin_stack \
            else self.ret_block
        self.blocks[exit_b].term = (
            "switch", nv,
            [("0", succ), ("1", chain_ret),
             ("2", loops[0] if loops else succ),
             ("3", loops[1] if loops else succ)],
            succ)
        self.fin_stack.append({"nv": nv, "et_ret": ets["ret"]})
        try:
            return self.translate_stmt(body, ets["fall"],
                                       (ets["break"], ets["cont"]))
        finally:
            self.fin_stack.pop()

    def _switch(self, s, succ, loops):
        _k, discr, stmts = s
        pre = []
        segs = []  # each: [case label exprs, is_default, [stmts]]
        cur = None
        for x in stmts:
            if x[0] == "case":
                if cur is not None and not cur[2]:
                    cur[0].append(x[1])
                else:
                    cur = ([x[1]], False, [])
                    segs.append(cur)
            elif x[0] == "default":
                if cur is not None and not cur[2]:
                    cur[1] = True
                else:
                    cur = ([], True, [])
                    segs.append(cur)
            else:
                if cur is None:
                    pre.append(x)
                else:
                    cur[2].append(x)
        # translate segments back to front; break leaves the switch,
        # continue still targets the enclosing loop
        sw_loops = (succ, loops[1] if loops else None)
        entries = []
        next_e = succ
        for labels, is_def, body in reversed(segs):
            e = self.translate_seq(body, next_e, sw_loops)
            entries.append((labels, is_def, e))
            next_e = e
        entries.reverse()
        if pre:
            self.translate_seq(pre, next_e, loops)
        disp = self.new_block()
        ctx = self.ctx

        def f():
            d_rs, d_ty = ctx.expr(discr)
            ctx.out.append("let __sw: i64 = (%s as i64);" % ctx.conv(
                d_rs, d_ty, ("prim", "long long")))
            cases = []
            default_e = succ
            for labels, is_def, e in entries:
                if is_def:
                    default_e = e
                for lab in labels:
                    v_rs, v_ty = ctx.expr(lab)
                    cases.append((ctx.conv(v_rs, v_ty, ("prim", "long long")),
                                  e))
            self.blocks[disp].term = ("switch", "__sw", cases, default_e)
        self.fill(disp, f)
        return disp

    def _decl_init(self, s):
        """Emit only the initializer effects of a declaration statement;
        the slots themselves are hoisted to the prologue."""
        ctx = self.ctx
        for (nm, ty, init) in s[1]:
            if init is None:
                continue
            _lty, rn = ctx.locals[nm]
            if ty[0] == "struct":
                if init[0] == "ctorinit":
                    ctx._ctor_call_on(ty[1], init[1], rn)
                else:
                    a_rs, a_ty = ctx.expr(init)
                    if a_ty == ty or (a_ty[0] in ("ptr", "ref")
                                      and a_ty[1] == ty):
                        st = self.em.info.structs[ty[1]]
                        ctx.out.append("env.copy_bytes(%s, %s, %d);"
                                       % (rn, a_rs, st["size"]))
                    elif is_scalar(a_ty):
                        ctx._converting_ctor(a_rs, a_ty, ty[1], this_rs=rn)
                    else:
                        raise GenFail("struct local init form")
                continue
            if ty[0] == "array":
                raise GenFail("array local init")
            if init[0] == "ctorinit":
                if len(init[1]) != 1:
                    raise GenFail("scalar ctor init args")
                a_rs, a_ty = ctx.expr(init[1][0])
                ctx.out.append("%s = %s;" % (rn, ctx.conv(a_rs, a_ty, ty)))
            else:
                a_rs, a_ty = ctx.expr(init)
                ctx.out.append("%s = %s;" % (rn, ctx.conv(a_rs, a_ty, ty)))

    # ---------------- rendering ----------------
    def render(self, entry):
        lines = ["let mut __pc: u32 = %d;" % entry, "loop {", "match __pc {"]
        for bid, blk in enumerate(self.blocks):
            lines.append("%d => {" % bid)
            lines.extend(blk.stmts)
            t = blk.term
            if t is None or t[0] == "fall":
                lines.append("__pc = %d;" % (t[1] if t else 0))
            elif t[0] == "branch":
                lines.append("__pc = if %s { %d } else { %d };"
                             % (t[1], t[2], t[3]))
            elif t[0] == "switch":
                _k, var, cases, default_e = t
                if not cases:
                    lines.append("__pc = %d;" % default_e)
                else:
                    parts = []
                    for i, (v, e) in enumerate(cases):
                        kw = "if" if i == 0 else "else if"
                        parts.append("%s %s == (%s as i64) { %d }"
                                     % (kw, var, v, e))
                    parts.append("else { %d }" % default_e)
                    lines.append("__pc = %s;" % " ".join(parts))
            elif t[0] == "exit":
                lines.append("break;")
            lines.append("}")
        # __pc only ever takes generated block ids; the wildcard arm
        # exists solely to make the match exhaustive for rustc.
        lines.append("_ => { break; }")
        lines.append("}")
        lines.append("}")
        return lines


def emit_function(em, ctx, body, init=None, owner_name=None):
    """Lower a parsed body (list of stmt ASTs) to Rust lines via CFG.
    Returns the body lines (without the fn signature)."""
    b = CfgBuilder(em, ctx)
    exit_id = b.new_block()
    b.blocks[exit_id].term = ("exit",)

    labels = []

    def collect_label(s):
        if s[0] == "label":
            labels.append(s[1])
    _walk_stmts(body, collect_label)
    for name in labels:
        if name not in b.labels:
            b.labels[name] = b.new_block()

    # hoist declarations: one slot per name, first-appearance order
    decls = []

    def collect_decl(s):
        if s[0] == "decl":
            decls.extend(s[1])
    _walk_stmts(body, collect_decl)
    used = set(rn for (_t, rn) in ctx.locals.values())
    prologue = []
    for (nm, ty, _init) in decls:
        if ty == ("auto",):
            raise GenFail("auto declaration in cfg function")
        if nm in ctx.locals:
            continue  # param or an earlier declaration owns the slot
        rn = em._local_name(nm, len(ctx.locals))
        base = rn
        n = 0
        while rn in used:
            n += 1
            rn = "%s_h%d" % (base, n)
        used.add(rn)
        ctx.locals[nm] = (ty, rn)
        if ty[0] == "struct":
            st = em.info.structs.get(ty[1])
            if st is None or st.get("unresolved"):
                raise GenFail("unresolved struct local %s" % ty[1])
            prologue.append("let %s: u32 = env.alloc(%d);" % (rn, st["size"]))
        elif ty[0] == "array":
            sz = type_size(ty, em.info.structs)
            prologue.append("let %s: u32 = env.alloc(%d);" % (rn, sz))
        else:
            rt = rust_type(ty)
            prologue.append("let mut %s: %s = %s;" % (rn, rt, _zero(rt)))

    # __try/__finally support: per-finally exit-kind variables, a return
    # value slot, and the real-return block the finally chain ends in
    fin_count = [0]

    def count_fin(s):
        if s[0] == "seh_finally":
            fin_count[0] += 1
    _walk_stmts(body, count_fin)
    if fin_count[0]:
        for i in range(fin_count[0]):
            prologue.append("let mut __fin_next_%d: i64 = 0;" % i)
        rb = b.new_block()
        if ctx.ret_ty is None or ctx.ret_ty == ("prim", "void"):
            b.blocks[rb].stmts.append("return;")
        else:
            rt = rust_type(ctx.ret_ty)
            if ctx.ret_ty[0] in ("ptr", "ref", "struct", "array"):
                prologue.append("let mut __ret_slot: %s = PTR_NULL;" % rt)
            else:
                prologue.append("let mut __ret_slot: %s = %s;"
                                % (rt, _zero(rt)))
            b.blocks[rb].stmts.append("return __ret_slot;")
        b.blocks[rb].term = ("exit",)
        b.ret_block = rb
    b.exit_block = exit_id

    entry = b.translate_seq(body, exit_id, None)

    if init is not None:
        if owner_name is None:
            raise GenFail("ctor init list on non-method")
        prefix = []
        saved = ctx.out
        ctx.out = prefix
        try:
            em._emit_ctor_init(ctx, owner_name, init)
        finally:
            ctx.out = saved
        b.blocks[entry].stmts = prefix + b.blocks[entry].stmts

    return prologue + b.render(entry)
