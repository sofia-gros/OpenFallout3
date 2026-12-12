#!/usr/bin/env python3
"""Per-unit definition index + authoritative VA map from units.json.

The index locates candidate definitions in a canon unit's raw source:
free functions, qualified (Owner::Name) definitions, definitions inside
struct bodies, and definitions carrying an @fnv/@f3 VA marker comment.
It only *locates*; decl.parse_block remains the authority that a located
definition actually parses into an entry with a body.

DefRef: dict(owner, name, kind, ns_va, pos)
  kind: 'free' | 'qualified' | 'structbody'
  ns_va: VA of the enclosing namespace f3m_<va>, if any
"""
import json
import os
import re

CANON_ROOT = "/home/hatch/workspace/openfallout3/f3_decomp"
UNITS_JSON = os.path.join(CANON_ROOT, "build", "units.json")

_units_map = None


def units_index():
    """va_hex (lowercase, no 0x) -> (unit_rel, mangled symbol)."""
    global _units_map
    if _units_map is None:
        uj = json.load(open(UNITS_JSON))
        m = {}
        for u in uj["units"]:
            for f in u["functions"]:
                va = f["address"].lower().replace("0x", "")
                m.setdefault(va, (u["source"], f.get("symbol") or ""))
        _units_map = m
    return _units_map


def _brace_span(src, brace):
    """(start_of_open, end_after_close) for the '{' at position brace."""
    depth = 0
    j = brace
    while j < len(src):
        if src[j] == "{":
            depth += 1
        elif src[j] == "}":
            depth -= 1
            if depth == 0:
                return brace, j + 1
        j += 1
    return brace, len(src)


def _is_definition(src, lparen):
    """From the '(' of a candidate call/signature, decide whether this is
    a function definition: after the matching ')' (and an optional ctor
    init list / const / throw() tail) comes '{' rather than ';'."""
    depth = 0
    j = lparen
    while j < len(src):
        c = src[j]
        if c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                break
        j += 1
    else:
        return False
    j += 1
    # tail: skip whitespace/comments
    while j < len(src):
        if src[j] in " \t\r\n":
            j += 1
        elif src.startswith("//", j):
            j = src.find("\n", j) + 1
        elif src.startswith("/*", j):
            j = src.find("*/", j) + 2
        else:
            break
    if j >= len(src):
        return False
    if src[j] == "{":
        return True
    if src[j] == ";":
        return False
    if src[j] == ":":
        # ctor init list: body '{' is the first '{' at paren depth 0
        depth = 0
        j += 1
        while j < len(src):
            c = src[j]
            if c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
            elif c == "{" and depth == 0:
                return True
            elif c == ";" and depth == 0:
                return False
            j += 1
        return False
    if src[j].isalpha() or src[j] == "_":
        # tail keywords: const / throw(...) / noexcept / override /
        # final, possibly several, then '{' (definition) or ';'
        while j < len(src):
            m = re.match(r"[A-Za-z_][A-Za-z0-9_]*", src[j:])
            if m and m.group(0) in ("const", "throw", "noexcept",
                                    "override", "final"):
                j += m.end()
                # skip a parenthesised group (throw(...))
                while j < len(src) and src[j] in " \t\r\n":
                    j += 1
                if j < len(src) and src[j] == "(":
                    depth = 0
                    while j < len(src):
                        if src[j] == "(":
                            depth += 1
                        elif src[j] == ")":
                            depth -= 1
                            if depth == 0:
                                j += 1
                                break
                        j += 1
                while j < len(src) and src[j] in " \t\r\n":
                    j += 1
                continue
            break
        return j < len(src) and src[j] == "{"
    return False


_IDENT = r"[A-Za-z_][A-Za-z0-9_]*"


def unit_def_index(src):
    """Build the definition index for one unit's source text."""
    # --- container spans: structs/classes and f3m namespaces
    structs = []     # (start, end, name)
    for m in re.finditer(r"(?:struct|class)\s+(%s)[^{;]*\{" % _IDENT, src):
        b, e = _brace_span(src, m.end() - 1)
        structs.append((m.start(), e, m.group(1)))
    namespaces = []  # (start, end, va)
    for m in re.finditer(r"namespace\s+f3m_([0-9a-fA-F]{8})\s*\{", src):
        b, e = _brace_span(src, m.end() - 1)
        namespaces.append((m.start(), e, m.group(1).lower()))

    import bisect as _bisect
    structs_sorted = sorted(structs)
    ns_sorted = sorted(namespaces)
    struct_starts = [s for s, e, n in structs_sorted]
    ns_starts = [s for s, e, v in ns_sorted]

    def _innermost(sorted_spans, starts, pos):
        # spans containing pos, innermost = greatest start; walk back
        # from the last span starting at or before pos
        k = _bisect.bisect_right(starts, pos) - 1
        while k >= 0:
            s, e, v = sorted_spans[k]
            if pos < e:
                return v
            k -= 1
        return None

    def container(pos):
        return _innermost(structs_sorted, struct_starts, pos)

    def ns_of(pos):
        return _innermost(ns_sorted, ns_starts, pos)

    by_fun_va = {}
    by_owner_name = {}
    by_marker = {}

    def add(ref):
        nm = ref["name"]
        if re.fullmatch(r"FUN_[0-9a-fA-F]{8}", nm or ""):
            by_fun_va.setdefault(nm[4:].lower(), ref)
        if ref["owner"]:
            by_owner_name.setdefault((ref["owner"], nm), ref)

    # --- qualified definitions Owner::Name(...) and free Name(...)
    sites = []
    for m in re.finditer(r"(%s)\s*::\s*(~?\s*%s)\s*\(" % (_IDENT, _IDENT), src):
        owner, name = m.group(1), m.group(2).replace(" ", "")
        if not _is_definition(src, m.end() - 1):
            continue
        sites.append(m.start())
        add({"owner": owner, "name": name, "kind": "qualified",
             "ns_va": ns_of(m.start()), "pos": m.start()})
    for m in re.finditer(r"(?<![\w:~.])(%s)\s*\(" % _IDENT, src):
        name = m.group(1)
        if name in ("if", "while", "for", "switch", "return", "sizeof",
                    "catch"):
            continue
        if not _is_definition(src, m.end() - 1):
            continue
        sites.append(m.start())
        owner = container(m.start())
        if owner:
            add({"owner": owner, "name": name, "kind": "structbody",
                 "ns_va": ns_of(m.start()), "pos": m.start()})
        elif re.fullmatch(r"FUN_[0-9a-fA-F]{8}", name):
            add({"owner": None, "name": name, "kind": "free",
                 "ns_va": ns_of(m.start()), "pos": m.start()})

    # --- @fnv / @f3 VA markers: associate the next definition
    sites.sort()
    import bisect
    for m in re.finditer(r"//\s*@f(?:nv|3)\s+0x([0-9a-fA-F]{8})", src):
        va = m.group(1).lower()
        k = bisect.bisect_left(sites, m.end())
        if k < len(sites) and sites[k] - m.end() < 4000:
            pos = sites[k]
            # describe that site: qualified or struct-body or free
            seg = src[pos:pos + 200]
            qm = re.match(r"(%s)\s*::\s*(~?\s*%s)" % (_IDENT, _IDENT), seg)
            if qm:
                ref = {"owner": qm.group(1),
                       "name": qm.group(2).replace(" ", ""),
                       "kind": "qualified", "ns_va": ns_of(pos), "pos": pos}
            else:
                nm = re.match(r"(%s)" % _IDENT, seg).group(1)
                owner = container(pos)
                ref = {"owner": owner, "name": nm,
                       "kind": "structbody" if owner else "free",
                       "ns_va": ns_of(pos), "pos": pos}
            by_marker.setdefault(va, ref)
            add(ref)
    return {"fun_va": by_fun_va, "owner_name": by_owner_name,
            "marker": by_marker, "namespaces": namespaces,
            "structs": structs}
