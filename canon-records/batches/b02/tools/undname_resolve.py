#!/usr/bin/env python3
"""Compute callee-clean stack bytes from undname (dbghelp) output text."""
import re

_CONV = re.compile(r"__(cdecl|stdcall|thiscall|fastcall)\b")


def _split_args(text):
    out, depth, cur = [], 0, []
    for ch in text:
        if ch in "(<[":
            depth += 1
        elif ch in ")]>":
            depth -= 1
        if ch == "," and depth == 0:
            out.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    if cur:
        out.append("".join(cur).strip())
    return [a for a in out if a and a != "void"]


def _arg_size(a):
    a = a.strip()
    if "(*" in a or "( __" in a.replace(" ", "") or "::*" in a:
        return None  # function/member-function pointer: size not in text
    if a.endswith("*") or a.endswith("&") or " *" in a or " &" in a:
        return 4
    if re.search(r"\bdouble\b", a):
        return 8
    if "__int64" in a:
        return 8
    if re.search(r"\bfloat\b", a):
        return 4
    if a.startswith("struct ") or a.startswith("class ") or a.startswith("union "):
        return None  # by-value class: needs sizeof
    return 4


def retbytes_from_demangled(text):
    """(retbytes or None, conv or None)."""
    if not text or text.startswith("<"):
        return None, None
    m = _CONV.search(text)
    if not m:
        return None, None
    conv = m.group(1)
    if conv == "cdecl":
        return 0, conv
    # parameter list: first '(' after the conv keyword's function name —
    # use the paren group that starts the arg list: the first '(' that is
    # followed (at depth 0) by the matching ')' at end-ish of string.
    i = text.find("(", m.end())
    if i < 0:
        return None, conv
    depth = 0
    j = i
    while j < len(text):
        if text[j] == "(":
            depth += 1
        elif text[j] == ")":
            depth -= 1
            if depth == 0:
                break
        j += 1
    if j >= len(text):
        return None, conv
    args = _split_args(text[i + 1:j])
    total = 0
    nreg = 0
    for a in args:
        if a == "...":
            return None, conv
        sz = _arg_size(a)
        if sz is None:
            return None, conv
        eligible = sz <= 4 and not re.search(r"\bfloat\b|\bdouble\b", a)
        if conv == "fastcall" and eligible and nreg < 2:
            nreg += 1
            continue
        total += sz
    return total, conv
