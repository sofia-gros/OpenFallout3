#!/usr/bin/env python3
"""Shared machinery for checker v2.

Both sides are reduced to a common structured representation:

  node = ('seq', [node...])
       | ('if', [(cond_text, [node...]), ...], [else node...])
       | ('loop', kind, cond_text, [node...])     kind in for/while/do
       | ('switch', cond_text, [(label, [node...]), ...])
       | ('leaf', kind, text)   kind in asn/call/ret/decl/stmt/break/cont/jmp

Canon side: parsed from the ledger canon_trace statement list.
Rust side:  parsed from the located fn body (token-level recursive descent).

On top of the trees: control fingerprints (guard flattening, nested-if
merge, && / || atom split), conversion chains, and arithmetic expression
trees, all name-independent in the same style as engine v1.
"""
import csv
import os
import pickle
import re
import sys
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
P1 = os.path.join(MV, "phase1")
for p in (MV, P1, HERE):
    if p not in sys.path:
        sys.path.insert(0, p)
import engine  # noqa: E402
import locate  # noqa: E402
import anchors as A  # noqa: E402

csv.field_size_limit(10 ** 9)

# ---------------------------------------------------------------- population

def load_population():
    """Exactly the checker.py v1 population: rows located by the
    calibration lane (file + fn in results*.tsv) whose fn text extracts.
    Returns {va: {ground_truth, engine, file, fn, trace, rust_text}}."""
    ds = {}
    for r in csv.DictReader(open(os.path.join(MV, "dataset.tsv"),
                                 encoding="utf-8"), delimiter="\t"):
        ds.setdefault(locate.norm_va(r["va"]), r)
    cal = {}
    for fn_ in ("results.tsv", "results_extra.tsv"):
        for r in csv.DictReader(open(os.path.join(MV, fn_), encoding="utf-8"),
                                delimiter="\t"):
            va = locate.norm_va(r["va"])
            ent = cal.setdefault(va, {"ground_truth": "", "machine": "",
                                      "file": "", "fn": ""})
            if r.get("ground_truth"):
                ent["ground_truth"] = r["ground_truth"]
            if r.get("machine"):
                ent["machine"] = r["machine"]
            if r.get("fn"):
                ent["file"], ent["fn"] = r["file"], r["fn"]
    pop = {}
    for va, ent in cal.items():
        if not ent["fn"]:
            continue
        with open(ent["file"], encoding="utf-8", errors="replace") as fh:
            text = fh.read()
        nm, fn_text = locate.extract_fn(text, name=ent["fn"])
        if nm is None:
            continue
        pop[va] = {"ground_truth": ent["ground_truth"],
                   "engine": ent["machine"], "file": ent["file"],
                   "fn": ent["fn"], "trace": ds[va]["canon_trace"],
                   "rust_text": fn_text, "file_text": text}
    return pop


def load_v1_results():
    """phase1/checker_results.tsv keyed by va (K1..K5, ANY, engine)."""
    out = {}
    path = os.path.join(P1, "checker_results.tsv")
    for r in csv.DictReader(open(path, encoding="utf-8"), delimiter="\t"):
        out[locate.norm_va(r["va"])] = r
    return out


def load_canon_df():
    with open(os.path.join(P1, "corpus_df.pkl"), "rb") as f:
        return pickle.load(f)

# ---------------------------------------------------------------- canon tree

TAG_RE = re.compile(r"([A-Z_]+)\b")
EXIT_TAGS = {"RET", "BREAK", "CONTINUE"}
LEAF_KIND = {"ASN": "asn", "CALL": "call", "RET": "ret", "VAR": "decl",
             "BREAK": "break", "CONTINUE": "cont", "JMP": "jmp",
             "GOTO": "jmp"}


def _split_inline_exit(stmt):
    """`IF (cond) RET` shorthand: split trailing bare exit keyword."""
    m = re.match(r"^(.*\))\s+(RET|BREAK|CONTINUE)\s*$", stmt)
    if m:
        return m.group(1), m.group(2)
    return stmt, None


def parse_canon_tree(trace):
    """Parse a ledger canon_trace into the common tree.
    Returns (root_seq_nodes, info) with info['sig'], info['n_sig']."""
    stmts = [s.strip() for s in (trace or "").split(" ; ")]
    root = []
    # frame: dict(kind, branches=[(cond, list)], else list|None, cur list,
    #              cond, cases=[(label, list)])
    stack = []

    def cur_list():
        if not stack:
            return root
        fr = stack[-1]
        if fr["kind"] == "if":
            if fr["in_else"]:
                return fr["else"]
            return fr["branches"][-1][1]
        if fr["kind"] == "switch":
            if fr["cases"]:
                return fr["cases"][-1][1]
            return fr["pre"]
        return fr["body"]

    def append(node):
        cur_list().append(node)

    def pop_frame():
        if not stack:
            return
        fr = stack.pop()
        if fr["kind"] == "if":
            append(("if", fr["branches"], fr["else"] or []))
        elif fr["kind"] in ("loop", "do"):
            append(("loop", "do" if fr["kind"] == "do" else fr["lkind"],
                    fr["cond"] or "", fr["body"]))
        elif fr["kind"] == "switch":
            append(("switch", fr["cond"] or "", fr["cases"]))
        elif fr["kind"] == "scope":
            append(("seq", fr["body"]))

    info = {"sig": "", "n_sig": 0, "n_scope": 0, "sigs": []}
    for stmt in stmts:
        if not stmt:
            continue
        m = TAG_RE.match(stmt)
        tag = m.group(1) if m else "?"
        rest = stmt[m.end():].strip() if m else stmt
        if tag == "SIG":
            info["n_sig"] += 1
            info["sigs"].append(stmt)
            if not info["sig"]:
                info["sig"] = stmt
            continue
        if tag in ("BLOCK", "TYPE"):
            info["n_scope"] += 1
            stack.append({"kind": "scope", "body": []})
            continue
        if tag == "IF":
            cond, inline = _split_inline_exit(rest)
            if inline:
                append(("if", [(cond, [("leaf", LEAF_KIND[inline],
                                         inline)])], []))
            else:
                stack.append({"kind": "if", "branches": [(rest, [])],
                              "else": None, "in_else": False})
            continue
        if tag == "ELIF":
            if stack and stack[-1]["kind"] == "if":
                stack[-1]["branches"].append((rest, []))
                stack[-1]["in_else"] = False
            else:  # stray ELIF: treat as a fresh IF
                stack.append({"kind": "if", "branches": [(rest, [])],
                              "else": None, "in_else": False})
            continue
        if tag == "ELSE":
            if stack and stack[-1]["kind"] == "if":
                stack[-1]["else"] = []
                stack[-1]["in_else"] = True
            elif stack and stack[-1]["kind"] == "switch":
                stack[-1]["cases"].append(("default", []))
            continue
        if tag == "ENDIF":
            if stack and stack[-1]["kind"] == "if":
                pop_frame()
            continue
        if tag in ("FOR", "WHILE"):
            if tag == "WHILE" and stack and stack[-1]["kind"] == "do":
                stack[-1]["cond"] = rest
                pop_frame()
            else:
                stack.append({"kind": "loop",
                              "lkind": "for" if tag == "FOR" else "while",
                              "cond": rest, "body": []})
            continue
        if tag == "DO":
            stack.append({"kind": "do", "cond": None, "body": []})
            continue
        if tag in ("ENDLOOP", "ENDWHILE"):
            if stack and stack[-1]["kind"] in ("loop", "do"):
                pop_frame()
            continue
        if tag == "SWITCH":
            stack.append({"kind": "switch", "cond": rest, "cases": [],
                          "pre": []})
            continue
        if tag == "CASE":
            if stack and stack[-1]["kind"] == "switch":
                stack[-1]["cases"].append((rest, []))
            else:
                append(("leaf", "stmt", stmt))
            continue
        if tag == "ENDSWITCH":
            if stack and stack[-1]["kind"] == "switch":
                pop_frame()
            continue
        if tag == "ENDBLOCK":
            pop_frame()
            continue
        if tag == "ENDFUNC":
            while stack:
                pop_frame()
            continue
        # embedded case marker inside a switch: `ASN case 0: ...`
        if stack and stack[-1]["kind"] == "switch":
            cm = re.match(r"(?:ASN|STMT|EXPR)?\s*case\s+([^:]+):\s*(.*)$",
                          stmt)
            if cm:
                stack[-1]["cases"].append((cm.group(1).strip(), []))
                if cm.group(2):
                    append(("leaf", "asn" if tag == "ASN" else "stmt",
                            cm.group(2)))
                continue
        kind = LEAF_KIND.get(tag, "stmt")
        append(("leaf", kind, stmt))
    while stack:
        pop_frame()
    return root, info

def serialize_canon_tree(nodes, sigs=()):
    """Serialize a canon tree back to ledger trace text. Leaf statements
    keep their original text; structure gets explicit closers. SIG
    statements (not part of the tree) are re-emitted first so the
    multi-function gate and the SIG-anchored signals see the same
    inputs as with the original trace. Used for tree-level mutations
    (the result re-parses to an equivalent tree)."""
    out = list(sigs)

    def rec(ns):
        for nd in ns:
            if nd[0] == "leaf":
                txt = nd[2]
                if not TAG_RE.match(txt):
                    txt = "STMT " + txt
                out.append(txt)
            elif nd[0] == "seq":
                rec(nd[1])
            elif nd[0] == "if":
                for i, (cond, body) in enumerate(nd[1]):
                    out.append(("IF " if i == 0 else "ELIF ") + cond)
                    rec(body)
                if nd[2]:
                    out.append("ELSE")
                    rec(nd[2])
                out.append("ENDIF")
            elif nd[0] == "loop":
                if nd[1] == "do":
                    out.append("DO")
                    rec(nd[3])
                    out.append("WHILE " + (nd[2] or ""))
                else:
                    out.append(("FOR " if nd[1] == "for" else "WHILE ")
                               + (nd[2] or ""))
                    rec(nd[3])
                    out.append("ENDLOOP")
            elif nd[0] == "switch":
                out.append("SWITCH " + (nd[1] or ""))
                for label, body in nd[2]:
                    out.append("CASE " + label)
                    rec(body)
                out.append("ENDSWITCH")

    rec(nodes)
    return " ; ".join(out)


# ---------------------------------------------------------------- rust tree

def _toks(text):
    clean = engine.strip_rust(text)
    return [m.group(0) for m in engine.TOKEN_RE.finditer(clean)
            if m.group(0).strip()]


class _RustParser:
    def __init__(self, toks, i):
        self.t = toks
        self.i = i
        self.n = len(toks)

    def peek(self, k=0):
        j = self.i + k
        return self.t[j] if j < self.n else ""

    def parse_block(self):
        """Parse items until the matching '}' (consumed) or EOF.
        Assumes current token is just past the opening '{'."""
        nodes = []
        while self.i < self.n:
            t = self.t[self.i]
            if t == "}":
                self.i += 1
                return nodes
            node = self.parse_item()
            if node is not None:
                if node[0] == "seq":
                    nodes.extend(node[1])
                else:
                    nodes.append(node)
        return nodes

    def _until_brace(self):
        """Collect tokens until a '{' at paren/bracket depth 0; consume it.
        Returns the collected token list."""
        out = []
        nest = 0
        while self.i < self.n:
            t = self.t[self.i]
            if t in ("(", "["):
                nest += 1
            elif t in (")", "]"):
                nest -= 1
            elif t == "{" and nest == 0:
                self.i += 1
                return out
            elif t == "}" and nest == 0:
                return out
            out.append(t)
            self.i += 1
        return out

    def parse_item(self):
        t = self.t[self.i]
        if t == "if":
            self.i += 1
            cond = " ".join(self._until_brace())
            then = self.parse_block()
            branches = [(cond, then)]
            els = []
            while self.peek() == "else":
                self.i += 1
                if self.peek() == "if":
                    self.i += 1
                    c2 = " ".join(self._until_brace())
                    b2 = self.parse_block()
                    branches.append((c2, b2))
                else:
                    if self.peek() == "{":
                        self.i += 1
                        els = self.parse_block()
                    break
            return ("if", branches, els)
        if t == "while":
            self.i += 1
            cond = " ".join(self._until_brace())
            body = self.parse_block()
            return ("loop", "while", cond, body)
        if t == "for":
            self.i += 1
            cond = " ".join(self._until_brace())
            body = self.parse_block()
            return ("loop", "for", cond, body)
        if t == "loop":
            self.i += 1
            if self.peek() == "{":
                self.i += 1
            body = self.parse_block()
            return ("loop", "loop", "", body)
        if t == "match":
            self.i += 1
            cond = " ".join(self._until_brace())
            cases = []
            while self.i < self.n and self.t[self.i] != "}":
                pat = []
                nest = 0
                while self.i < self.n:
                    tt = self.t[self.i]
                    if tt == "}" and nest == 0:
                        break
                    if tt in ("(", "[", "{"):
                        nest += 1
                    elif tt in (")", "]"):
                        nest -= 1
                    if tt == "=>" and nest == 0:
                        self.i += 1
                        break
                    pat.append(tt)
                    self.i += 1
                body = []
                if self.peek() == "{":
                    self.i += 1
                    body = self.parse_block()
                else:
                    expr = []
                    nest = 0
                    while self.i < self.n:
                        tt = self.t[self.i]
                        if tt in ("(", "[", "{"):
                            nest += 1
                        elif tt in (")", "]", "}"):
                            if nest == 0:
                                break
                            nest -= 1
                        if tt == "," and nest == 0:
                            self.i += 1
                            break
                        expr.append(tt)
                        self.i += 1
                    if expr:
                        body = [("leaf", "stmt", " ".join(expr))]
                cases.append((" ".join(pat), body))
                if self.peek() == ",":
                    self.i += 1
            if self.peek() == "}":
                self.i += 1
            return ("switch", cond, cases)
        if t == "{":
            self.i += 1
            return ("seq", self.parse_block())
        # generic statement: consume until ';' at depth 0, absorbing
        # inner blocks (closures, unsafe, struct literals)
        parts = []
        nest = 0
        while self.i < self.n:
            tt = self.t[self.i]
            if tt in ("(", "["):
                nest += 1
                parts.append(tt)
                self.i += 1
                continue
            if tt in (")", "]"):
                nest -= 1
                parts.append(tt)
                self.i += 1
                continue
            if tt == "{" and nest == 0:
                self.i += 1
                inner = self.parse_block()
                parts.append("{")
                parts.extend(_flatten_text(inner))
                parts.append("}")
                continue
            if tt == "}" and nest == 0:
                break
            if tt == ";" and nest == 0:
                self.i += 1
                break
            parts.append(tt)
            self.i += 1
        text = " ".join(parts)
        if not text.strip():
            return None
        return ("leaf", _rust_leaf_kind(parts), text)


def _flatten_text(nodes):
    out = []
    for nd in nodes:
        if nd[0] == "leaf":
            out.append(nd[2])
        elif nd[0] == "seq":
            out.extend(_flatten_text(nd[1]))
        elif nd[0] == "if":
            for c, b in nd[1]:
                out.append("if " + c)
                out.extend(_flatten_text(b))
            out.extend(_flatten_text(nd[2]))
        elif nd[0] == "loop":
            out.extend(_flatten_text(nd[3]))
        elif nd[0] == "switch":
            for _, b in nd[2]:
                out.extend(_flatten_text(b))
    return out


def _rust_leaf_kind(parts):
    if not parts:
        return "stmt"
    t0 = parts[0]
    if t0 == "return":
        return "ret"
    if t0 == "break":
        return "break"
    if t0 == "continue":
        return "cont"
    if t0 == "let":
        return "asn"
    # plain/compound assignment: a bare '=' or op= token at depth 0
    nest = 0
    for t in parts:
        if t in ("(", "["):
            nest += 1
        elif t in (")", "]"):
            nest -= 1
        elif nest == 0 and t in ("=", "+=", "-=", "*=", "/=", "%="):
            return "asn"
    if "(" in parts:
        return "call"
    return "stmt"


def parse_rust_tree(fn_text):
    toks = _toks(fn_text)
    try:
        start = toks.index("{")
    except ValueError:
        return [], {}
    p = _RustParser(toks, start + 1)
    body = p.parse_block()
    return body, {}

# ------------------------------------------------------- condition atoms

CMP_OPS = ("==", "!=", "<=", ">=", "<", ">")
OPAQUE_RE = re.compile(r"(fun|dat|unk|sub|loc|off)_[0-9a-fx]+$")


def _split_top(text, ops):
    """Split on top-level (paren-depth 0) occurrences of any op in ops."""
    parts, cur, nest, i = [], [], 0, 0
    while i < len(text):
        c = text[i]
        if c in "([{":
            nest += 1
        elif c in ")]}":
            nest -= 1
        if nest == 0:
            hit = None
            for op in ops:
                if text.startswith(op, i):
                    hit = op
                    break
            if hit:
                parts.append("".join(cur))
                cur = []
                i += len(hit)
                continue
        cur.append(c)
        i += 1
    parts.append("".join(cur))
    return [p.strip() for p in parts if p.strip()]


def atom_fingerprint(atom):
    """Name-independent fingerprint of one atomic condition:
    (negation parity, constants tuple, comparison ops tuple, calls tuple)."""
    s = atom.strip()
    neg = 0
    while True:
        s2 = s.strip()
        if s2.startswith("(") and s2.endswith(")"):
            # strip one balanced outer paren pair if it wraps everything
            nest = 0
            wraps = True
            for j, c in enumerate(s2):
                if c in "([{":
                    nest += 1
                elif c in ")]}":
                    nest -= 1
                if nest == 0 and j < len(s2) - 1:
                    wraps = False
                    break
            if wraps:
                s = s2[1:-1]
                continue
        break
    while s.startswith("!") and not s.startswith("!="):
        neg ^= 1
        s = s[1:].strip()
    if re.search(r"(==|!=)\s*(false|true)\s*$", s):
        neg ^= 1
        s = re.sub(r"(==|!=)\s*(false|true)\s*$", "", s).strip()
    consts = tuple(sorted(engine.extract_constants(s),
                          key=lambda k: str(k)))
    cmps = tuple(sorted({op for op in CMP_OPS if op in s}))
    calls = set()
    for m in re.finditer(r"([A-Za-z_][A-Za-z0-9_]*)\s*\(", s):
        nm = m.group(1).lower()
        if not OPAQUE_RE.match(nm):
            calls.add(nm.replace("_", ""))
    for m in re.finditer(r"\.\s*([A-Za-z_][A-Za-z0-9_]*)\s*\(", s):
        nm = m.group(1).lower()
        if not OPAQUE_RE.match(nm):
            calls.add(nm.replace("_", ""))
    return (neg, consts, cmps, tuple(sorted(calls)))


def cond_atoms(cond_text):
    """Ordered list of atomic condition fingerprints (split on && / ||)."""
    if not cond_text:
        return []
    parts = _split_top(cond_text, ("&&", "||"))
    if not parts:
        parts = [cond_text]
    return [atom_fingerprint(p) for p in parts]


def atom_distinctive(atom):
    neg, consts, cmps, calls = atom
    if calls:
        return True
    for k in consts:
        if k not in engine.NOISE_CONSTS:
            return True
    return False

# ------------------------------------------------------- control fingerprint

EXIT_KINDS = {"ret", "break", "cont"}


def _flat(nodes):
    out = []
    for nd in nodes:
        if nd[0] == "seq":
            out.extend(_flat(nd[1]))
        else:
            out.append(nd)
    return out


def _is_guard(ifnode):
    branches, els = ifnode[1], ifnode[2]
    if els or len(branches) != 1:
        return False
    body = _flat(branches[0][1])
    return len(body) == 1 and body[0][0] == "leaf" and \
        body[0][1] in EXIT_KINDS


def _merge_nested(ifnode):
    """if a { if b { X } else Y } (no outer else) -> cond list [a, b]."""
    conds = []
    node = ifnode
    while True:
        branches, els = node[1], node[2]
        if len(branches) != 1:
            return None
        conds.append(branches[0][0])
        body = _flat(branches[0][1])
        if els:
            return (conds, body, els) if len(conds) > 1 else None
        if len(body) == 1 and body[0][0] == "if":
            node = body[0]
            continue
        return (conds, body, []) if len(conds) > 1 else None


def control_fingerprint(nodes, want_paths=True):
    """Returns dict with:
      ctrl_seq   [(kind, depth)] control nodes after normalization
      atoms      Counter of condition atom fingerprints
      paths      Counter of path signatures or None if too many / too big
      leaves     linearized leaf kinds in source order
    Path signature: (decisions tuple, leaf-kind tuple) where a decision is
    (atom_fp, True/False). Loops contribute enter/skip decisions.

    Two passes: a single structural walk for ctrl_seq/atoms/leaves, and a
    separate bounded path enumeration (atom lists memoized per node).
    Path enumeration works on a *set* of states (converged states are
    deduplicated) with a global expansion budget; exceeding either bound
    yields paths=None (signal not applicable)."""
    ctrl_seq = []
    atoms = Counter()
    leaves = []
    atom_cache = {}

    def node_atoms(key, cond_text):
        if key not in atom_cache:
            atom_cache[key] = cond_atoms(cond_text)
        return atom_cache[key]

    # ---- pass 1: structural walk
    def walk1(seq, depth):
        for nd in _flat(seq):
            kind = nd[0]
            if kind == "leaf":
                leaves.append(nd[1])
            elif kind == "if":
                branches, els = nd[1], nd[2]
                if _is_guard(nd):
                    for a in node_atoms(id(nd), branches[0][0]):
                        atoms[a] += 1
                    ctrl_seq.append(("guard", depth))
                    continue
                merged = _merge_nested(nd)
                if merged:
                    conds, body, els2 = merged
                    for c in conds:
                        for a in cond_atoms(c):
                            atoms[a] += 1
                    ctrl_seq.append(("if", depth))
                    walk1(body, depth + 1)
                    walk1(els2, depth + 1)
                    continue
                ctrl_seq.append(("if", depth))
                for c, body in branches:
                    for a in cond_atoms(c):
                        atoms[a] += 1
                    walk1(body, depth + 1)
                walk1(els, depth + 1)
            elif kind == "loop":
                for a in node_atoms(id(nd), nd[2]):
                    atoms[a] += 1
                ctrl_seq.append(("loop", depth))
                walk1(nd[3], depth + 1)
            elif kind == "switch":
                for a in node_atoms(id(nd), nd[1]):
                    atoms[a] += 1
                ctrl_seq.append(("switch", depth))
                for _, body in nd[2]:
                    walk1(body, depth + 1)

    walk1(nodes, 0)

    # ---- pass 2: bounded path enumeration (set of states + budget)
    paths = None
    if want_paths and len(ctrl_seq) <= 48:
        overflow = [False]
        budget = [300000]

        def walk_seq(seq, dec, lv):
            states = {(dec, lv)}
            for nd in _flat(seq):
                new = set()
                for d0, l0 in states:
                    new.update(walk_node(nd, d0, l0))
                states = new
                if len(states) > 512:
                    overflow[0] = True
                    return []
            return [tuple(s) for s in states]

        def walk_node(nd, dec, lv):
            budget[0] -= 1
            if budget[0] <= 0:
                overflow[0] = True
                return []
            kind = nd[0]
            if kind == "leaf":
                return [(dec, lv + (nd[1],))]
            if kind == "if":
                branches, els = nd[1], nd[2]
                if _is_guard(nd):
                    aa = node_atoms(id(nd), branches[0][0])
                    body = _flat(branches[0][1])
                    return [(dec + tuple((a, True) for a in aa),
                             lv + (body[0][1],)),
                            (dec + tuple((a, False) for a in aa), lv)]
                merged = _merge_nested(nd)
                if merged:
                    conds, body, els2 = merged
                    all_atoms = []
                    for c in conds:
                        all_atoms.extend(cond_atoms(c))
                    out = walk_seq(body, dec + tuple(
                        (a, True) for a in all_atoms), lv) or []
                    for j in range(len(all_atoms)):
                        d2 = dec + tuple((a, True)
                                         for a in all_atoms[:j]) + \
                            ((all_atoms[j], False),)
                        if els2:
                            out.extend(walk_seq(els2, d2, lv) or [])
                        else:
                            out.append((d2, lv))
                    return out
                out = []
                prefix = []
                for c, body in branches:
                    aa = cond_atoms(c)
                    d2 = dec + tuple(prefix) + \
                        tuple((a, True) for a in aa)
                    out.extend(walk_seq(body, d2, lv) or [])
                    prefix.extend((a, False) for a in aa)
                if els:
                    out.extend(walk_seq(els, dec + tuple(prefix), lv)
                               or [])
                else:
                    out.append((dec + tuple(prefix), lv))
                return out
            if kind == "loop":
                aa = node_atoms(id(nd), nd[2])
                out = walk_seq(nd[3], dec + tuple((a, True) for a in aa),
                               lv) or []
                out.append((dec + tuple((a, False) for a in aa), lv))
                return out
            if kind == "switch":
                out = []
                for _, body in nd[2]:
                    out.extend(walk_seq(body, dec, lv) or [])
                return out or [(dec, lv)]
            if kind == "seq":
                return walk_seq(nd[1], dec, lv) or []
            return [(dec, lv)]

        states = walk_seq(nodes, (), ())
        if not overflow[0]:
            paths = Counter(states)
    return {"ctrl_seq": ctrl_seq, "atoms": atoms, "paths": paths,
            "leaves": leaves}
