#!/usr/bin/env python3
"""Extended textual definition index (gen4 lane), linear-scan version.

Records *every* definition site in a unit's raw source (free functions
of any name, qualified definitions, struct-body definitions), plus the
@fnv/@f3 marker -> site association. A site is textual evidence only:
"a definition-shaped text (signature followed by a body brace) exists
here". decl.parse_block remains the authority on whether a site parses
into a bodied entry.

Implementation: a single sweep over brace/container/head events in
position order (the naive span-per-struct approach is quadratic on the
multi-MB f3blk units).

Site: dict(owner, name, kind, ns_va, pos, prefix)
  kind: 'free' | 'qualified' | 'structbody'
  prefix: up to 240 chars of source immediately before the site
"""
import bisect
import re

import defindex

_IDENT = defindex._IDENT

_STRUCT_OPEN = re.compile(r"(?:struct|class)\s+(%s)[^{;]*\{" % _IDENT)
_NS_OPEN = re.compile(r"namespace\s+f3m_([0-9a-fA-F]{8})\s*\{")
_BRACE = re.compile(r"[{}]")
_QUAL_HEAD = re.compile(r"(%s)\s*::\s*(~?\s*%s)\s*\(" % (_IDENT, _IDENT))
_FREE_HEAD = re.compile(r"(?<![\w:~.])(%s)\s*\(" % _IDENT)
_MARKER = re.compile(r"//\s*@f(?:nv|3)\s+0x([0-9a-fA-F]{8})")
_SKIP_HEADS = ("if", "while", "for", "switch", "return", "sizeof",
               "catch")


def definition_span(src, lparen):
    """(brace_pos, end_after_close) of the definition whose parameter
    list opens at lparen, or None if the head is not a definition.
    Mirrors defindex._is_definition's tail rules."""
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
        return None
    j += 1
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
        return None
    if src[j] == ";":
        return None
    if src[j] == ":":
        depth = 0
        j += 1
        while j < len(src):
            c = src[j]
            if c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
            elif c == "{" and depth == 0:
                break
            elif c == ";" and depth == 0:
                return None
            j += 1
        else:
            return None
    elif src[j].isalpha() or src[j] == "_":
        while j < len(src):
            m = re.match(r"[A-Za-z_][A-Za-z0-9_]*", src[j:])
            if m and m.group(0) in ("const", "throw", "noexcept",
                                    "override", "final"):
                j += m.end()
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
        if j >= len(src) or src[j] != "{":
            return None
    elif src[j] != "{":
        return None
    brace = j
    _b, end = defindex._brace_span(src, brace)
    return brace, end


def unit_def_sites(src):
    # events: (pos, prio, payload); prio orders opens before heads at
    # the same position (a head cannot share a position with a brace,
    # but struct-open braces and the '{' brace event coincide).
    opens = {}   # brace_pos -> ('struct', name, start) | ('ns', va, start)
    for m in _STRUCT_OPEN.finditer(src):
        opens[m.end() - 1] = ("struct", m.group(1), m.start())
    for m in _NS_OPEN.finditer(src):
        opens[m.end() - 1] = ("ns", m.group(1).lower(), m.start())

    heads = []   # (pos, owner|None-for-free-scan, name, lparen, qual)
    for m in _QUAL_HEAD.finditer(src):
        heads.append((m.start(), m.group(1),
                      m.group(2).replace(" ", ""), m.end() - 1, True))
    for m in _FREE_HEAD.finditer(src):
        heads.append((m.start(), None, m.group(1), m.end() - 1, False))
    heads.sort(key=lambda h: h[0])
    head_i = 0

    sites = []
    struct_spans = []   # (start, end, name) filled when a struct closes
    stack = []   # ('struct', name, start) | ('ns', va, start) |
    #              ('block', None, None)

    def container():
        for kind, val, _st in reversed(stack):
            if kind == "struct":
                return val
        return None

    def ns_of():
        for kind, val, _st in reversed(stack):
            if kind == "ns":
                return val
        return None

    def flush_heads(upto):
        nonlocal head_i
        while head_i < len(heads) and heads[head_i][0] < upto:
            pos, owner, name, lparen, qual = heads[head_i]
            head_i += 1
            if not qual and name in _SKIP_HEADS:
                continue
            span = definition_span(src, lparen)
            if span is None:
                continue
            brace, end = span
            if qual:
                sites.append({"owner": owner, "name": name,
                              "kind": "qualified", "ns_va": ns_of(),
                              "pos": pos, "brace": brace, "end": end,
                              "prefix": src[max(0, pos - 240):pos]})
            else:
                own = container()
                sites.append({"owner": own, "name": name,
                              "kind": "structbody" if own else "free",
                              "ns_va": ns_of(), "pos": pos,
                              "brace": brace, "end": end,
                              "prefix": src[max(0, pos - 240):pos]})

    for m in _BRACE.finditer(src):
        flush_heads(m.start())
        if m.group(0) == "{":
            stack.append(opens.get(m.start(), ("block", None, None)))
        else:
            if stack:
                kind, val, start = stack.pop()
                if kind == "struct":
                    struct_spans.append((start, m.end(), val))
    flush_heads(len(src) + 1)

    sites.sort(key=lambda s: s["pos"])
    markers = {}
    positions = [s["pos"] for s in sites]
    namespaces = []
    for m in _NS_OPEN.finditer(src):
        namespaces.append((m.start(), None, m.group(1).lower()))
    for m in _MARKER.finditer(src):
        va = m.group(1).lower()
        k = bisect.bisect_left(positions, m.end())
        if k < len(sites) and sites[k]["pos"] - m.end() < 4000:
            markers.setdefault(va, k)
    return {"sites": sites, "markers": markers,
            "namespaces": namespaces, "struct_spans": struct_spans}
