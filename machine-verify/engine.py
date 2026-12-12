#!/usr/bin/env python3
"""Trace-diff engine v1: parse canon traces from the ledger, extract traces
from Rust code, and compare them mechanically.

Design notes (name-independence):
- Canon identifiers (FUN_/DAT_/m_XX offsets) have no Rust counterparts, so the
  comparison uses name-independent features: control-structure skeleton
  (kind+depth event sequence), numeric constants (with source context),
  call counts / named-call overlap where names survive, and the byte-size
  sequence of binary reads (parser class).
"""
import difflib
import re
import struct
from collections import Counter

# ---------------------------------------------------------------- constants

def f32key(x: float):
    """Round a float through f32 so a canon f64-widened f32 constant matches
    the same constant written as a short decimal in Rust."""
    try:
        return struct.unpack("f", struct.pack("f", x))[0]
    except OverflowError:
        return x

NUM_RE = re.compile(r"""
    (?<![\w.])          # not glued to an identifier / member access
    -?
    (?:
        0x[0-9a-fA-F_]+
      | \d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?
    )
    (?![\w])
""", re.VERBOSE)

def norm_num(tok: str):
    """Return a comparable key for a numeric literal token, or None."""
    t = tok.replace("_", "")
    try:
        if t.lower().startswith(("0x", "-0x")):
            return ("i", int(t, 16))
        if any(c in t for c in ".eE") and not t.lstrip("-").isdigit():
            v = float(t)
            return ("f", f32key(v))
        return ("i", int(t))
    except ValueError:
        return None

def extract_constants(text: str, skip_spans=()):
    out = []
    for m in NUM_RE.finditer(text):
        if any(s <= m.start() < e for s, e in skip_spans):
            continue
        k = norm_num(m.group(0))
        if k is not None:
            out.append(k)
    return out

# ---------------------------------------------------------------- canon side

CANON_EVENT_TAGS = {
    "ASN": "ASN", "VAR": "ASN", "CALL": "CALL", "IF": "IF", "ELIF": "IF",
    "ELSE": "ELSE", "FOR": "FOR", "WHILE": "FOR", "RET": "RET",
    "CASE": "CASE", "BREAK": "BREAK", "STMT": "STMT", "EXPR": "STMT",
    "INSN": "STMT", "G": "STMT", "FLOW": "STMT",
}
OPENERS = {"IF", "FOR", "WHILE"}
CLOSERS = {"ENDIF", "ENDLOOP", "ENDBLOCK", "ENDWHILE", "ENDFOR"}

def _canon_call_name(stmt: str):
    m = re.match(r"CALL\s+([^\s(]+)", stmt)
    if not m:
        return None
    name = m.group(1)
    name = re.split(r"::|->|\.", name)[-1]
    return name.strip().lower() or None

def _is_opaque_call(name):
    if name is None:
        return True
    return bool(re.match(r"(fun|dat|unk|sub|loc|off)_[0-9a-fx]+$", name)) or \
        name.startswith(("fun_", "dat_", "s_")) and False

def parse_canon(trace: str):
    """Parse a ledger canon_trace into events/constants/calls/read sizes."""
    info = {"events": [], "constants": [], "cond_constants": [],
            "calls": [], "read_sizes": [], "loops": 0, "ifs": 0,
            "n_stmt": 0, "raw_tags": Counter()}
    if not trace:
        return info
    depth = 0
    stmts = [s.strip() for s in trace.split(" ; ")]
    for stmt in stmts:
        if not stmt:
            continue
        m = re.match(r"([A-Z_]+)", stmt)
        tag = m.group(1) if m else "?"
        info["raw_tags"][tag] += 1
        if tag == "SIG":
            continue
        info["n_stmt"] += 1
        if tag in CLOSERS:
            depth = max(0, depth - 1)
            continue
        kind = CANON_EVENT_TAGS.get(tag)
        # read sizes from any statement mentioning a sized read
        for rm in re.finditer(r"(?:S_BinRead|BinRead|::Read|->Read|\bRead)\s*\(([^)]*)\)", stmt):
            args = rm.group(1).split(",")
            if args:
                last = args[-1].strip()
                if re.fullmatch(r"\d+", last):
                    info["read_sizes"].append(int(last))
        if kind is not None:
            info["events"].append((kind, depth))
        if tag in OPENERS:
            if tag == "IF":
                info["ifs"] += 1
            else:
                info["loops"] += 1
            # constants inside conditions are value-context constants
            info["cond_constants"].extend(extract_constants(stmt))
            depth += 1
        if tag == "ELSE" or tag == "ELIF":
            pass
        if tag == "CALL":
            nm = _canon_call_name(stmt)
            if nm and not _is_opaque_call(nm):
                info["calls"].append(nm)
        info["constants"].extend(extract_constants(stmt))
    return info

# ---------------------------------------------------------------- rust side

def strip_rust(text: str) -> str:
    """Remove comments; blank out string/char literal contents (keep quotes)."""
    out = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        two = text[i:i + 2]
        if two == "//":
            j = text.find("\n", i)
            i = n if j < 0 else j
            continue
        if two == "/*":
            depth = 1
            i += 2
            while i < n and depth:
                if text[i:i + 2] == "/*":
                    depth += 1
                    i += 2
                elif text[i:i + 2] == "*/":
                    depth -= 1
                    i += 2
                else:
                    i += 1
            out.append(" ")
            continue
        if c == "r" and i + 1 < n and (text[i + 1] == '"' or
                                       (text[i + 1] == "#" and '"' in text[i + 1:i + 4])):
            # raw string r"..." or r#"..."#
            j = i + 1
            hashes = 0
            while j < n and text[j] == "#":
                hashes += 1
                j += 1
            if j < n and text[j] == '"':
                end = '"' + "#" * hashes
                k = text.find(end, j + 1)
                i = n if k < 0 else k + len(end)
                out.append('""')
                continue
        if c == '"':
            j = i + 1
            while j < n:
                if text[j] == "\\":
                    j += 2
                    continue
                if text[j] == '"':
                    break
                j += 1
            out.append('""')
            i = j + 1
            continue
        if c == "'" and i + 3 < n and text[i + 2] == "'" and text[i + 1] != "'":
            # char literal like 'a' or '\n' (approx: 1 char or escape)
            out.append("' '")
            i += 3
            continue
        if c == "b" and i + 1 < n and text[i + 1] == "'":
            out.append("b")
            i += 1
            continue
        out.append(c)
        i += 1
    return "".join(out)

TOKEN_RE = re.compile(r"""
    [A-Za-z_][A-Za-z0-9_]*      # identifier / keyword
  | 0x[0-9a-fA-F_]+
  | \d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?
  | -> | => | == | != | <= | >= | && | \|\| | \+= | -= | \*= | /= | %= | << | >> | \.\.=
  | .                          # any single char
""", re.VERBOSE)

READ_SIZE_BY_NAME = {
    "read_u8": 1, "read_i8": 1, "read_bool": 1,
    "read_u16": 2, "read_i16": 2,
    "read_u32": 4, "read_i32": 4, "read_f32": 4,
    "read_u64": 8, "read_i64": 8, "read_f64": 8,
}

def extract_rust(fn_text: str):
    """Extract events/constants/calls/read sizes from a Rust fn body text
    (the full `fn ... { ... }` definition)."""
    clean = strip_rust(fn_text)
    toks = [(m.group(0), m.start()) for m in TOKEN_RE.finditer(clean)]
    info = {"events": [], "constants": [], "cond_constants": [],
            "calls": [], "read_sizes": [], "loops": 0, "ifs": 0,
            "n_stmt": 0, "has_iter_closure": False,
            "seam_style": bool(re.search(
                r"FnMut|log\s*\.\s*push|logs\s*\.\s*push|events\s*\.\s*push"
                r"|records\s*\.\s*push|\bEv\d*::", clean))}
    info["constants"] = extract_constants(clean)
    # locate body start: first '{' token
    start = None
    for idx, (t, _) in enumerate(toks):
        if t == "{":
            start = idx
            break
    if start is None:
        return info
    depth = 0
    i = start
    n = len(toks)
    prev = None
    while i < n:
        t = toks[i][0]
        if t == "{":
            depth += 1
            i += 1
            continue
        if t == "}":
            depth -= 1
            if depth <= 0:
                break
            i += 1
            continue
        d = depth - 1  # depth relative to fn body block
        if t in ("if", "while") and prev not in (".",):
            kind = "IF" if t == "if" else "FOR"
            info["events"].append((kind, d))
            if t == "if":
                info["ifs"] += 1
            else:
                info["loops"] += 1
            # condition constants: tokens until the block '{' at this level
            j = i + 1
            cond = []
            nest = 0
            while j < n:
                tt = toks[j][0]
                if tt in ("(", "["):
                    nest += 1
                elif tt in (")", "]"):
                    nest -= 1
                elif tt == "{" and nest == 0:
                    break
                elif tt == ";" and nest == 0:
                    break
                cond.append(tt)
                j += 1
            info["cond_constants"].extend(
                extract_constants(" ".join(cond)))
            i += 1
            continue
        if t == "for" and prev not in (".",):
            info["events"].append(("FOR", d))
            info["loops"] += 1
            i += 1
            continue
        if t == "loop" and prev not in (".", "::"):
            info["events"].append(("FOR", d))
            info["loops"] += 1
            i += 1
            continue
        if t == "match" and prev not in (".",):
            info["events"].append(("CASE", d))
            info["ifs"] += 1
            i += 1
            continue
        if t == "else" and prev not in (".",):
            info["events"].append(("ELSE", d))
            i += 1
            continue
        if t == "return":
            info["events"].append(("RET", d))
            i += 1
            continue
        if t == "break":
            info["events"].append(("BREAK", d))
            i += 1
            continue
        if t == "let":
            info["events"].append(("ASN", d))
            i += 1
            continue
        if t in ("+=", "-=", "*=", "/=", "%=") or \
                (t == "=" and prev not in ("=", "!", "<", ">", "|", "&", "+", "-", "*", "/", "%")):
            # plain or compound assignment (avoid double counting after let)
            if not info["events"] or info["events"][-1][0] != "ASN" or \
                    info["events"][-1][1] != d:
                info["events"].append(("ASN", d))
            i += 1
            continue
        # calls: identifier followed by '(' or '!(' or '::<...>('
        if re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", t):
            nxt = toks[i + 1][0] if i + 1 < n else ""
            is_call = nxt in ("(", "!")
            if not is_call and nxt == "::" and i + 2 < n and toks[i + 2][0] == "<":
                # turbofish: scan ahead for the '(' that opens the arg list
                nest = 0
                for j in range(i + 2, min(i + 16, n)):
                    tt = toks[j][0]
                    if tt == "<":
                        nest += 1
                    elif tt == ">":
                        nest -= 1
                    elif tt == "(" and nest == 0:
                        is_call = True
                        break
                    elif tt in (";", "{", "}") and nest == 0:
                        break
            if is_call:
                name = t.lower()
                info["events"].append(("CALL", d))
                info["calls"].append(name)
                if name in READ_SIZE_BY_NAME:
                    info["read_sizes"].append(READ_SIZE_BY_NAME[name])
                if name in ("for_each", "map", "filter", "fold", "collect"):
                    info["has_iter_closure"] = True
            elif t in ("for_each", "map", "filter", "fold"):
                info["has_iter_closure"] = True
        prev = t
        i += 1
    info["n_stmt"] = len(info["events"])
    return info

# ---------------------------------------------------------------- compare

NOISE_CONSTS = {("i", 0), ("i", 1), ("i", -1), ("f", 0.0), ("f", 1.0), ("f", -1.0)}

def _multiset_diff(a, b):
    ca, cb = Counter(a), Counter(b)
    only_a = list((ca - cb).elements())
    only_b = list((cb - ca).elements())
    return only_a, only_b

def compare(canon, rust, rust_file_consts=None):
    """Return (verdict, signals) where verdict in PASS/MISMATCH/UNDECIDED.
    rust_file_consts: optional constant pool of the whole containing file;
    a canon condition constant counts as present if it appears anywhere in
    the file (seam-style code moves constants into input structs / tests)."""
    sig = {}
    cev = canon["events"]
    rev = rust["events"]
    ck = [k for k, _ in cev]
    rk = [k for k, _ in rev]
    sig["canon_events"] = len(cev)
    sig["rust_events"] = len(rev)
    sig["kinds_equal"] = ck == rk
    # depth profile over position-wise alignment (only when same length)
    depth_diffs = 0
    if len(cev) == len(rev):
        depth_diffs = sum(1 for (k1, d1), (k2, d2) in zip(cev, rev)
                          if k1 == k2 and d1 != d2)
    sig["depth_diffs"] = depth_diffs
    # constants
    c_only, r_only = _multiset_diff(canon["constants"], rust["constants"])
    sig["consts_only_canon"] = c_only
    sig["consts_only_rust"] = r_only
    sig["consts_equal"] = not c_only and not r_only
    # distinctive condition constants missing on the rust side
    rust_const_set = Counter(rust["constants"])
    file_const_set = Counter(rust_file_consts or [])
    missing_cond = []
    for k in canon["cond_constants"]:
        if k in NOISE_CONSTS:
            continue
        if rust_const_set.get(k, 0) > 0:
            rust_const_set[k] -= 1
        elif file_const_set.get(k, 0) > 0:
            file_const_set[k] -= 1
        else:
            missing_cond.append(k)
    sig["missing_cond_consts"] = missing_cond
    # loops / ifs
    sig["canon_loops"] = canon["loops"]
    sig["rust_loops"] = rust["loops"] + (1 if rust["has_iter_closure"] else 0)
    sig["canon_ifs"] = canon["ifs"]
    sig["rust_ifs"] = rust["ifs"]
    # read sizes
    sig["canon_reads"] = canon["read_sizes"]
    sig["rust_reads"] = rust["read_sizes"]
    sig["reads_equal"] = canon["read_sizes"] == rust["read_sizes"]
    # named call overlap
    cc, rc = Counter(canon["calls"]), Counter(rust["calls"])
    sig["call_overlap"] = sum((cc & rc).values())
    sig["canon_calls_named"] = sum(cc.values())
    sig["rust_calls"] = sum(rc.values())
    # event-kind sequence similarity and constant coverage (analysis features)
    sig["kind_seq_ratio"] = difflib.SequenceMatcher(None, ck, rk).ratio()
    canon_consts = Counter(canon["constants"])
    rust_consts = Counter(rust["constants"])
    tot = sum(canon_consts.values())
    hit = sum((canon_consts & rust_consts).values())
    sig["const_coverage"] = (hit / tot) if tot else 1.0
    sig["ev_ratio"] = (len(rev) / len(cev)) if cev else 0.0

    hard = []
    soft = []
    if (canon["loops"] > 0) != (sig["rust_loops"] > 0):
        # canon traces use FOR both for real loops and as shorthand for
        # unrolled repetition (and Rust sometimes loops where canon unrolls),
        # so presence alone is not verdict-grade; kept as a soft signal
        soft.append("loop-presence")
    if len(canon["read_sizes"]) >= 2 and len(rust["read_sizes"]) >= 2 \
            and canon["read_sizes"] != rust["read_sizes"]:
        hard.append("read-sequence")
    if missing_cond:
        # seam-style bodies absorb value constants into input structs and
        # cross-file test expectations; the signal is not verdict-grade there
        (soft if rust.get("seam_style") else hard).append("missing-cond-const")
    if len(cev) == len(rev) and depth_diffs >= 2:
        hard.append("depth-profile")
    if canon["ifs"] != rust["ifs"] and abs(canon["ifs"] - rust["ifs"]) >= 2 \
            and len(cev) > 0 and abs(len(cev) - len(rev)) <= max(2, len(cev) // 3):
        (soft if rust.get("seam_style") else hard).append("if-count")
    sig["hard_signals"] = hard
    sig["soft_signals"] = soft
    sig["seam_style"] = bool(rust.get("seam_style"))

    if hard:
        return "MISMATCH", sig
    if sig["kinds_equal"] and sig["consts_equal"] and depth_diffs == 0 \
            and sig["reads_equal"]:
        return "PASS", sig
    return "UNDECIDED", sig
