#!/usr/bin/env python3
"""Locate the Rust function implementing a ledger row.

Sources, in order:
1. port_location path (branch-hinted tree, else vm-drafts/BASE)
2. address-comment search (0xVA) in the canon block's reatk trees / BASE
"""
import glob
import os
import re
import subprocess

HOME = os.path.expanduser("~")
BASE = os.path.join(HOME, "workspace/openfallout3/vm-drafts/BASE")
VM_DRAFTS = os.path.join(HOME, "workspace/openfallout3/vm-drafts")
AUDIT_PORT = os.path.join(HOME, "workspace/openfallout3/audit/port")

PATH_RE = re.compile(r"((?:crates/)?fo3_[a-z0-9_]+/src/[A-Za-z0-9_/]+\.rs)")
LINE_RE = re.compile(r"\.rs:(\d+)(?:-(\d+))?")
BRANCH_RE = re.compile(r"(branch-[a-z0-9-]+)")
TYPEFN_RE = re.compile(r"([A-Z][A-Za-z0-9_]*)::([a-z_][a-z0-9_]*)")


def _skip_string(text, i):
    n = len(text)
    c = text[i]
    if c == '"':
        i += 1
        while i < n:
            if text[i] == "\\":
                i += 2
                continue
            if text[i] == '"':
                return i + 1
            i += 1
        return i
    return i + 1


def fn_span(text, fn_idx):
    """Given index of the `fn` keyword, return (start, end) of the whole
    definition using brace matching that skips strings/comments/chars."""
    n = len(text)
    i = fn_idx
    # find opening brace of the body (skip generics/parens carefully: the
    # first '{' after the parameter list's closing paren at depth 0)
    paren = 0
    while i < n:
        c = text[i]
        if c == '"':
            i = _skip_string(text, i)
            continue
        if text[i:i + 2] == "//":
            j = text.find("\n", i)
            i = n if j < 0 else j
            continue
        if c == "(":
            paren += 1
        elif c == ")":
            paren -= 1
        elif c == "{" and paren == 0:
            break
        elif c == ";" and paren == 0:
            return None  # declaration without body
        i += 1
    if i >= n:
        return None
    depth = 0
    j = i
    while j < n:
        c = text[j]
        if c == '"':
            j = _skip_string(text, j)
            continue
        if text[j:j + 2] == "//":
            k = text.find("\n", j)
            j = n if k < 0 else k
            continue
        if text[j:j + 2] == "/*":
            d = 1
            j += 2
            while j < n and d:
                if text[j:j + 2] == "/*":
                    d += 1
                    j += 2
                elif text[j:j + 2] == "*/":
                    d -= 1
                    j += 2
                else:
                    j += 1
            continue
        if c == "'":
            # char literal or lifetime: try char literal first
            m = re.match(r"'(\\.|[^\\'])'", text[j:])
            if m:
                j += len(m.group(0))
                continue
            j += 1
            continue
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return (fn_idx, j + 1)
        j += 1
    return None


def all_fn_spans(text):
    spans = []
    for m in re.finditer(r"\bfn\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*[(<]", text):
        sp = fn_span(text, m.start())
        if sp:
            spans.append((m.group(1), sp[0], sp[1]))
    return spans


def impl_block_span(text, type_name):
    """Return (start, end) of `impl ... TypeName ... { ... }` block."""
    for m in re.finditer(r"\bimpl\b[^{]*\b" + re.escape(type_name) + r"\b[^{]*\{", text):
        # brace-match from the '{' at the end of the match
        brace_idx = m.end() - 1
        depth = 0
        j = brace_idx
        n = len(text)
        while j < n:
            c = text[j]
            if c == '"':
                j = _skip_string(text, j)
                continue
            if text[j:j + 2] == "//":
                k = text.find("\n", j)
                j = n if k < 0 else k
                continue
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    return (m.start(), j + 1)
            j += 1
    return None


def extract_fn(text, name=None, line=None, type_name=None):
    """Return (fn_name, fn_text) or (None, reason)."""
    spans = all_fn_spans(text)
    if not spans:
        return None, "no-fn-in-file"
    if type_name and name:
        blk = impl_block_span(text, type_name)
        if blk:
            inner = [(nm, s, e) for nm, s, e in spans
                     if blk[0] <= s < blk[1] and nm == name]
            if inner:
                inner.sort(key=lambda x: x[2] - x[1])
                nm, s, e = inner[0]
                return nm, text[s:e]
            return None, f"fn-not-in-impl:{type_name}::{name}"
        # fall through to plain name search
    if line is not None:
        # char offset of the start of that line
        off = 0
        for _ in range(line - 1):
            nl = text.find("\n", off)
            if nl < 0:
                break
            off = nl + 1
        best = None
        for nm, s, e in spans:
            if s <= off < e:
                if best is None or (e - s) < (best[2] - best[1]):
                    best = (nm, s, e)
        if best:
            return best[0], text[best[1]:best[2]]
        return None, "line-not-in-fn"
    if name:
        cands = [(nm, s, e) for nm, s, e in spans if nm == name]
        if len(cands) == 1:
            nm, s, e = cands[0]
            return nm, text[s:e]
        if len(cands) > 1:
            # prefer the shortest (most specific) body
            cands.sort(key=lambda x: x[2] - x[1])
            nm, s, e = cands[0]
            return nm, text[s:e]
        return None, f"fn-name-not-found:{name}"
    return None, "no-hint"


def _roots_for(row):
    ploc = row["port_location"] or ""
    roots = []
    bm = BRANCH_RE.search(ploc)
    if bm:
        roots.append(os.path.join(AUDIT_PORT, bm.group(1)))
    roots.append(BASE)
    return roots


def _path_candidates(ploc):
    return PATH_RE.findall(ploc)


def _resolve_file(root, rel):
    cands = []
    if rel.startswith("crates/"):
        cands.append(os.path.join(root, rel))
    else:
        cands.append(os.path.join(root, "crates", rel))
        cands.append(os.path.join(root, rel))
    for c in cands:
        if os.path.isfile(c):
            return c
    return None


def locate_by_port_location(row):
    ploc = row["port_location"] or ""
    paths = _path_candidates(ploc)
    if not paths:
        return None, "no-path-in-port-location"
    line = None
    lm = LINE_RE.search(ploc)
    if lm:
        line = int(lm.group(1))
    tf = TYPEFN_RE.findall(ploc)
    type_name = tf[-1][0] if tf else None
    method = tf[-1][1] if tf else None
    line_range = None
    if lm and lm.group(2):
        a, b = int(lm.group(1)), int(lm.group(2))
        if 0 < b - a <= 80:
            line_range = (a, b)
    for root in _roots_for(row):
        for rel in paths:
            f = _resolve_file(root, rel)
            if not f:
                continue
            with open(f, encoding="utf-8", errors="replace") as fh:
                text = fh.read()
            if line_range:
                lines = text.splitlines()
                a, b = line_range
                if a - 1 < len(lines):
                    region = "\n".join(lines[a - 1:b])
                    pseudo = "fn __region() {\n" + region + "\n}"
                    return (f, f"region:{a}-{b}", pseudo), "port-location-region"
            # most specific first: Type::method, then line, then bare name
            if type_name and method:
                nm, out = extract_fn(text, name=method, type_name=type_name)
                if nm:
                    return (f, nm, out), "port-location-impl"
            if line is not None:
                nm, out = extract_fn(text, line=line)
                if nm:
                    return (f, nm, out), "port-location-line"
            if method:
                nm, out = extract_fn(text, name=method)
                if nm:
                    return (f, nm, out), "port-location-name"
            if line is None and not method:
                return None, "path-but-no-hint"
            return None, f"fn-not-found-in:{os.path.basename(f)}"
    return None, "file-not-found"


def _reatk_trees(canon_file):
    m = re.search(r"f3blk_([0-9a-f]+)", canon_file or "")
    trees = []
    if m:
        block = m.group(1)
        for pat in (block[2:], block[3:], block):
            trees.extend(sorted(glob.glob(os.path.join(VM_DRAFTS, f"reatk-b1-{pat}*"))))
    return [t for t in trees if os.path.isdir(t)]


def norm_va(va):
    v = va.lower()
    if v.startswith("0x"):
        v = v[2:]
    return v.zfill(8)


def locate_by_address(row, extra_trees=()):
    va = norm_va(row["va"])
    pats = [f"0x{va}", f"0x{va.lstrip('0')}"]
    trees = list(extra_trees) + _reatk_trees(row["canon_file"]) + [BASE]
    seen = set()
    for tree in trees:
        if tree in seen or not os.path.isdir(tree):
            continue
        seen.add(tree)
        crates_dir = os.path.join(tree, "crates")
        if os.path.isdir(crates_dir):
            tree = crates_dir
        for pat in pats:
            try:
                r = subprocess.run(
                    ["rg", "-l", "--fixed-strings", pat, "-g", "*.rs", tree],
                    capture_output=True, text=True, timeout=120)
            except subprocess.TimeoutExpired:
                continue
            files = [x for x in r.stdout.splitlines() if x.strip()]
            # prefer implementation files over tests
            files.sort(key=lambda p: ("/tests/" in p, "test" in os.path.basename(p)))
            if not files:
                continue
            for f in files:
                with open(f, encoding="utf-8", errors="replace") as fh:
                    text = fh.read()
                idx = text.find(pat)
                if idx < 0:
                    continue
                spans = all_fn_spans(text)
                if not spans:
                    continue
                # best association: the fn whose doc block (the ~10 lines
                # above its start) mentions the address, or whose span
                # contains it; smallest distance wins
                best = None
                for nm, s, e in spans:
                    doc_start = text.rfind("\n\n", 0, s)
                    window = text[max(0, s - 800):s]
                    if pat in window or (s <= idx < e):
                        dist = abs(s - idx)
                        if best is None or dist < best[0]:
                            best = (dist, nm, s, e)
                if best:
                    _, nm, s, e = best
                    return (f, nm, text[s:e]), f"address-doc:{pat}"
                after = [(nm, s, e) for nm, s, e in spans if s > idx]
                if after:
                    after.sort(key=lambda x: x[1])
                    nm, s, e = after[0]
                    return (f, nm, text[s:e]), f"address-comment:{pat}"
            # found the address but no fn (e.g. only in tests) -> keep looking
    return None, "address-not-found"


def locate(row):
    """Return (result, how). result = (file, fn_name, fn_text) or None."""
    res, how = locate_by_port_location(row)
    if res:
        return res, how
    res2, how2 = locate_by_address(row)
    if res2:
        return res2, how2
    return None, f"{how}|{how2}"
