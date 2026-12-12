#!/usr/bin/env python3
"""Mutant calibration for the checker suite.

Base pairs: the 120 located PASS rows of the calibration population.
Mutations are applied to the canon trace -- the canon-side artifact the
checkers actually read (rewriting f3_decomp source would not change any
checker input).  One mutant per operator per row, first applicable site:

  M1 term-deletion   drop one summand/factor of an ASN/RET expression
  M2 nesting-move    move the statement after an ENDIF inside the IF
                     (or the last IF-body statement out)
  M3 width-change    float<->double in a cast/declaration, (int)->(long long)
  M4 const-rewrite   change one distinctive numeric constant

Each mutant is scored by engine v1 (recomputed), checker v1 (K1..K5
recomputed for the mutant trace), and checker v2 (check_row).  The
unmutated pairs are scored with the same recomputation as a baseline /
sanity check against the stored v1 results.
"""
import csv
import os
import re
import sys
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(os.path.dirname(HERE), "phase1"))
import common as C  # noqa: E402
import expr as X  # noqa: E402
import checker_v2 as V2  # noqa: E402
import engine  # noqa: E402
import anchors as A  # noqa: E402
import checker as V1MOD  # noqa: E402  (phase1/checker.py: numeric_keys)

# ------------------------------------------------------------- mutations

def _tag(stmt):
    m = re.match(r"([A-Z_]+)", stmt)
    return m.group(1) if m else "?"


def _stmts(trace):
    return [s.strip() for s in (trace or "").split(" ; ") if s.strip()]


def _join(stmts):
    return " ; ".join(stmts)


def _is_noise_num(node):
    return node[0] == "num" and node[1] and (
        (node[1][0] == "i" and node[1][1] in (0, 1, -1)) or
        (node[1][0] == "f" and node[1][1] in (0.0, 1.0)))


def mut_term_delete(trace):
    """Drop one summand / factor / subtrahend from the first ASN/RET
    expression whose parsed tree has an additive or multiplicative root.
    Tree-based: text splitting corrupts `->`, comparisons and unary
    minus, so the mutation is done on the canonical tree and the result
    re-serialized."""
    stmts = _stmts(trace)
    for i, stmt in enumerate(stmts):
        if _tag(stmt) not in ("ASN", "RET"):
            continue
        rhs = X.canon_rhs(stmt)
        if not rhs:
            continue
        tree = X.parse_expr(rhs)
        if not tree or tree[0] != "op":
            continue
        op = tree[1]
        kids = list(tree[2:])
        if op == "+" and len(kids) >= 2 and not _is_noise_num(kids[-1]):
            new_tree = kids[0] if len(kids) == 2 else \
                ("op", "+", *kids[:-1])
            dropped = X.tree_to_text(kids[-1])
        elif op == "*" and len(kids) >= 2 and not _is_noise_num(kids[-1]):
            new_tree = kids[0] if len(kids) == 2 else \
                ("op", "*", *kids[:-1])
            dropped = X.tree_to_text(kids[-1])
        elif op == "-" and len(kids) == 2 and not _is_noise_num(kids[1]):
            new_tree = kids[0]
            dropped = X.tree_to_text(kids[1])
        else:
            continue
        new_rhs = X.tree_to_text(new_tree)
        if _tag(stmt) == "RET":
            stmts[i] = f"RET {new_rhs}"
        else:
            m = re.match(r"(ASN|VAR)\s+(.*?)\s*=\s*(.*)$", stmt, re.S)
            if not m:
                continue
            stmts[i] = f"ASN {m.group(2)} = {new_rhs}"
        return _join(stmts), f"stmt{i}: drop '{dropped[:30]}'"
    return None, ""


def _find_if_site(nodes):
    """First (parent_list, index) of an if-node that has a following
    sibling or a non-empty first branch, DFS order."""
    for idx, nd in enumerate(nodes):
        if nd[0] == "if" and (idx + 1 < len(nodes)
                              or (nd[1] and nd[1][0][1])):
            return nodes, idx
        for child in _child_seqs(nd):
            hit = _find_if_site(child)
            if hit:
                return hit
    return None


def _child_seqs(nd):
    if nd[0] == "if":
        return [b for _c, b in nd[1]] + ([nd[2]] if nd[2] else [])
    if nd[0] == "loop":
        return [nd[3]]
    if nd[0] == "switch":
        return [b for _l, b in nd[2]]
    if nd[0] == "seq":
        return [nd[1]]
    return []


def mut_nesting_move(trace):
    """Tree-level: move the statement after an IF into the IF body
    (or the IF's first body statement out). Serialized back to trace
    text with explicit closers."""
    import copy
    tree, info = C.parse_canon_tree(trace)
    tree = copy.deepcopy(tree)
    hit = _find_if_site(tree)
    if not hit:
        return None, ""
    parent, idx = hit
    ifnode = parent[idx]
    branches = [(c, list(b)) for c, b in ifnode[1]]
    els = list(ifnode[2])
    if idx + 1 < len(parent):
        moved = parent.pop(idx + 1)
        branches[0] = (branches[0][0], branches[0][1] + [moved])
        parent[idx] = ("if", branches, els)
        site = "move sibling into IF"
    else:
        moved = branches[0][1].pop(0)
        parent[idx] = ("if", branches, els)
        parent.insert(idx, moved)
        site = "move IF-body stmt out"
    return C.serialize_canon_tree(tree, info["sigs"]), site


def mut_width_change(trace):
    """Casts first (they feed the conversion-chain / SIG-type channels),
    then a float<->double swap in the SIG statement (feeds K4/K5).
    Bare declarations in body statements feed no checker and are not
    used."""
    stmts = _stmts(trace)
    pats = [
        (re.compile(r"\(float\)"), "(double)", "cast float->double"),
        (re.compile(r"\(double\)"), "(float)", "cast double->float"),
        (re.compile(r"\(int\)"), "(long long)", "cast int->long long"),
    ]
    for i, stmt in enumerate(stmts):
        if _tag(stmt) not in ("SIG", "ASN", "VAR", "IF", "CALL", "RET"):
            continue
        for rx, rep, name in pats:
            if rx.search(stmt):
                stmts[i] = rx.sub(rep, stmt, count=1)
                return _join(stmts), f"stmt{i}: {name}"
    if stmts and _tag(stmts[0]) == "SIG":
        for rx, rep, name in (
                (re.compile(r"\bfloat\b"), "double", "SIG float->double"),
                (re.compile(r"\bdouble\b"), "float", "SIG double->float")):
            if rx.search(stmts[0]):
                stmts[0] = rx.sub(rep, stmts[0], count=1)
                return _join(stmts), f"stmt0: {name}"
    return None, ""


def _numtok_key(tok):
    """anchors.row_anchors-compatible key for one numeric token."""
    t = tok.replace("_", "")
    try:
        if t.lower().lstrip("-").startswith("0x"):
            return ("i", int(t, 16))
        if any(c in t for c in ".eE") and not t.lstrip("-").isdigit():
            return A.float_key(float(t))
        return ("i", int(t))
    except ValueError:
        return None


def mut_const_rewrite(trace, canon_df=None):
    """Rewrite one *distinctive* constant (corpus df <= 20 -- the class
    the constant channels can actually see). Condition statements are
    tried first (engine's missing-condition-constant channel), then
    assignments/returns/calls."""
    stmts = _stmts(trace)
    order = sorted(range(len(stmts)),
                   key=lambda i: 0 if _tag(stmts[i]) in
                   ("IF", "ELIF", "FOR", "WHILE") else 1)
    for i in order:
        if _tag(stmts[i]) not in ("ASN", "IF", "ELIF", "FOR", "WHILE",
                                  "RET", "CALL"):
            continue
        stmt = stmts[i]
        for m in A.NUMTOK_RE.finditer(stmt):
            key = _numtok_key(m.group(0))
            if key is None:
                continue
            if key[0] == "i" and (abs(key[1]) < 0x10
                                  or key[1] in A.NOISE_INTS):
                continue
            if key[0] in ("f32", "f64"):
                try:
                    if float(m.group(0).replace("_", "")) in \
                            A.NOISE_FLOATS:
                        continue
                except ValueError:
                    continue
            if canon_df is not None and \
                    not (0 < canon_df.get(A.key_str(key), 0) <= 20):
                continue
            if key[0] == "i":
                new = str(key[1] * 2)
            else:
                new = repr(key[1] * 1.5)
            stmts[i] = stmt[:m.start()] + new + stmt[m.end():]
            return _join(stmts), f"stmt{i}: {m.group(0)}->{new}"
    return None, ""


def _find_if_any(nodes):
    for idx, nd in enumerate(nodes):
        if nd[0] == "if" and nd[1] and nd[1][0][1]:
            return nodes, idx
        for child in _child_seqs(nd):
            hit = _find_if_any(child)
            if hit:
                return hit
    return None


def mut_if_unwrap(trace):
    """M5: remove the first IF wrapper, splicing its first branch body
    into the parent sequence (guard/nesting removal -- the RA-104
    error shape). Tree-level, serialized like M2."""
    import copy
    tree, info = C.parse_canon_tree(trace)
    tree = copy.deepcopy(tree)
    hit = _find_if_any(tree)
    if not hit:
        return None, ""
    parent, idx = hit
    ifnode = parent[idx]
    parent[idx:idx + 1] = list(ifnode[1][0][1])
    return C.serialize_canon_tree(tree, info["sigs"]), "unwrap IF"


OPERATORS = {"M1": mut_term_delete, "M2": mut_nesting_move,
             "M3": mut_width_change, "M4": mut_const_rewrite,
             "M5": mut_if_unwrap}

# ------------------------------------------------------------- evaluation

_file_pool_cache = {}


def file_consts_and_keys(ent):
    path = ent["file"]
    if path not in _file_pool_cache:
        _file_pool_cache[path] = (
            engine.extract_constants(engine.strip_rust(ent["file_text"])),
            V1MOD.numeric_keys(ent["file_text"]))
    return _file_pool_cache[path]


def eval_pair(trace, ent, canon_df):
    """Score one (canon trace, rust fn) pair with engine + v1 + v2.
    Returns dict with det flags per family."""
    rust_text = ent["rust_text"]
    file_consts, file_keys = file_consts_and_keys(ent)
    # engine v1
    canon = engine.parse_canon(trace)
    rust = engine.extract_rust(rust_text)
    verdict, _sig = engine.compare(canon, rust, file_consts)
    det_engine = int(verdict == "MISMATCH")
    # checker v1 recomputed for this trace
    fn_keys = V1MOD.numeric_keys(rust_text)
    anchors = A.row_anchors(trace)
    strong = [k for k in anchors
              if k[0] in ("f32", "f64", "i")
              and 0 < canon_df.get(A.key_str(k), 0) <= 20]
    k1 = int(any(k not in fn_keys for k in strong))
    k2 = int(any(k not in fn_keys and k not in file_keys
                 for k in strong))
    k3 = int(bool(canon["read_sizes"] and rust["read_sizes"]
                  and canon["read_sizes"] != rust["read_sizes"]))
    sig = trace.split(" ; ")[0]
    c_double = bool(re.search(r"\bdouble\b", sig))
    c_float = bool(re.search(r"\bfloat\b", sig))
    r_f32 = len(re.findall(r"\bf32\b", rust_text))
    r_f64 = len(re.findall(r"\bf64\b", rust_text))
    k4 = int((c_double and not c_float and r_f64 == 0 and r_f32 > 0) or
             (c_float and not c_double and r_f32 == 0 and r_f64 > 0))
    c_64 = ("long long" in sig) or ("__int64" in sig) or ("int64" in sig)
    c_short = bool(re.search(r"\bshort\b", sig))
    r_64 = bool(re.search(r"\b[ui]64\b|\b[ui]128\b", rust_text))
    r_16 = bool(re.search(r"\b[ui]16\b", rust_text))
    k5 = int((c_64 and not r_64) or (c_short and not r_16))
    det_v1 = int(any((k1, k2, k3, k4, k5)))
    # checker v2
    rec = V2.check_row(trace, rust_text)
    det_c1 = int(rec.get("C1a", 0) == 1 or rec.get("C1b", 0) == 1
                 or rec.get("C1c", 0) == 1)
    det_c3 = int(any(rec.get(s, 0) == 1
                     for s in ("C3a", "C3op", "C3num", "C3cnt")))
    det_c2 = int(any(rec.get(s, 0) == 1
                     for s in ("C2a", "C2b", "C2f")))
    det_c4 = int(rec.get("C4", 0) == 1)
    det_v2 = int(det_c1 or det_c3)
    return {"engine": det_engine, "v1": det_v1, "c1": det_c1,
            "c3": det_c3, "c2": det_c2, "c4": det_c4, "v2": det_v2,
            "any": int(det_engine or det_v1 or det_v2)}


def main():
    pop = C.load_population()
    v1stored = C.load_v1_results()
    canon_df = C.load_canon_df()
    base = {va: e for va, e in pop.items()
            if e["ground_truth"] == "PASS"}
    print(f"base PASS pairs: {len(base)}")
    # baseline sanity: recomputation vs stored verdicts
    mism_e = mism_v = 0
    for va, ent in base.items():
        r = eval_pair(ent["trace"], ent, canon_df)
        if (r["engine"] == 1) != (ent["engine"] == "MISMATCH"):
            mism_e += 1
        if (r["v1"] == 1) != (int(v1stored.get(va, {}).get("ANY", 0)) == 1):
            mism_v += 1
    print(f"baseline recompute disagreements: engine {mism_e}, "
          f"v1 {mism_v} (of {len(base)})")
    out = []
    for va in sorted(base):
        ent = base[va]
        brow = eval_pair(ent["trace"], ent, canon_df)
        out.append({"va": va, "op": "BASE", "site": "",
                    **{f"det_{k}": v for k, v in brow.items()}})
        # control: parse + re-serialize without mutation (M2's vehicle)
        ctree, _ci = C.parse_canon_tree(ent["trace"])
        ser = C.serialize_canon_tree(ctree, _ci["sigs"])
        srow = eval_pair(ser, ent, canon_df)
        out.append({"va": va, "op": "BASE_SER", "site": "",
                    **{f"det_{k}": v for k, v in srow.items()}})
        for op, fn in OPERATORS.items():
            if op == "M4":
                mtrace, site = fn(ent["trace"], canon_df)
            else:
                mtrace, site = fn(ent["trace"])
            if mtrace is None or mtrace == ent["trace"]:
                continue
            r = eval_pair(mtrace, ent, canon_df)
            out.append({"va": va, "op": op, "site": site,
                        **{f"det_{k}": v for k, v in r.items()}})
    fields = ["va", "op", "site", "det_engine", "det_v1", "det_c1",
              "det_c3", "det_c2", "det_c4", "det_v2", "det_any"]
    with open(os.path.join(HERE, "mutants.tsv"), "w", encoding="utf-8",
              newline="") as f:
        w = csv.DictWriter(f, fieldnames=fields, delimiter="\t",
                           extrasaction="ignore")
        w.writeheader()
        w.writerows(out)
    print(f"total records: {len(out)}")
    for op in ("BASE", "BASE_SER", "M1", "M2", "M3", "M4", "M5"):
        sub = [r for r in out if r["op"] == op]
        if not sub:
            continue
        n = len(sub)
        line = f"{op}: n={n}"
        for fam in ("engine", "v1", "c1", "c3", "c2", "c4", "v2", "any"):
            d = sum(r[f"det_{fam}"] for r in sub)
            line += f"  {fam} {d}/{n} ({d / n:.0%})"
        print(line)
    # per-operator: which family catches what the others miss
    for op in ("M1", "M2", "M3", "M4", "M5"):
        sub = [r for r in out if r["op"] == op]
        only = defaultdict(int)
        for r in sub:
            fams = tuple(f for f in ("engine", "v1", "c1", "c3")
                         if r[f"det_{f}"])
            if len(fams) == 1:
                only[fams[0]] += 1
        print(f"{op} sole-detector counts: {dict(only)}")


if __name__ == "__main__":
    main()
