#!/usr/bin/env python3
"""Rebuild a demangle dict from the mangled symbol itself.

The regen bundle's demangle_lite drops the scope chain for symbols
whose owner lives in a namespace (e.g.
?FUN_005ad730@FUN_005ad730_Owner@f3m_005ad730@@QAEXH@Z came back with
scopes=[] and is_virtual=True, while the symbol is a non-virtual
member of f3m_005ad730::FUN_005ad730_Owner).  Driver declarations built
from that dem referenced symbols that do not exist (LNK2019, batch 2:
10 method units).  The mangled symbol is the ground truth the linker
checks, so batch 3 derives kind / scopes / virtual / static / const
from it directly.

scopes convention (as in gen/build_m.py): innermost first, and for
member kinds scopes[0] is the owner.  For free functions scopes are
the namespaces, innermost first (possibly empty).
"""
import os
import re
import sys

sys.path.insert(0, os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/gen"))
from msvc_sig import Decoder, DecodeFail, decode_signature  # noqa: E402

VIRTUAL_ACCESS = set("EFMNUV")


def _read_tail_collect(d, i, last_was_digit=False):
    """msvc_sig.Decoder._read_tail, but collects every element."""
    elems = []
    last = None
    while True:
        if i >= len(d.s):
            raise DecodeFail("eof in qualified name")
        c = d.s[i]
        if c == "@":
            if last_was_digit:
                return elems, i + 1
            if i + 1 < len(d.s) and d.s[i + 1] == "@":
                return elems, i + 2
            i += 1
            last, i, last_was_digit = d._read_element(i)
            elems.append(last)
        elif c.isdigit():
            last, i, last_was_digit = d._read_element(i)
            elems.append(last)
        else:
            raise DecodeFail("expected @ in qualified name")


def parse_symbol(sym):
    """dict(kind, name, scopes, virtual, static, const, access)."""
    if not sym or not sym.startswith("?"):
        raise DecodeFail("not a mangled name")
    d = Decoder(sym)
    if sym.startswith("??"):
        body = sym[2:]
        if body.startswith("_"):
            code, off = body[:2], 2
        else:
            code, off = body[:1], 1
        if code not in ("0", "1"):
            raise DecodeFail("special name %s not ctor/dtor" % code)
        first, i, was_digit = d._read_element(2 + off)
        tail, i = _read_tail_collect(d, i, was_digit)
        return {"kind": "ctor" if code == "0" else "dtor",
                "name": first, "scopes": [first] + tail,
                "virtual": False, "static": False, "const": False,
                "access": sym[i] if i < len(sym) else ""}
    m = re.match(r"\?([^@]*)", sym)
    name = m.group(1)
    if not name:
        raise DecodeFail("empty name")
    d._add_name(name)
    i = 1 + len(name)
    tail, i = _read_tail_collect(d, i)
    if i >= len(sym):
        raise DecodeFail("no encoding chunk")
    access = sym[i]
    dec = decode_signature(sym)
    return {"kind": dec["kind"], "name": name, "scopes": tail,
            "virtual": access in VIRTUAL_ACCESS,
            "static": dec["static"], "const": dec["const"],
            "access": access}


def dem_from_symbol(sym):
    """A dem dict in the shape build_m / build_m_tl consume, derived
    from the symbol.  Name uses the definition-side convention (ctor
    name == owner, dtor name == '~' + owner) so the resolution
    identity check compares like with like."""
    ps = parse_symbol(sym)
    scopes = ps["scopes"]
    if ps["kind"] == "ctor":
        name = scopes[0] if scopes else ps["name"]
    elif ps["kind"] == "dtor":
        name = "~" + (scopes[0] if scopes else ps["name"])
    else:
        name = ps["name"]
    return {"kind": ps["kind"], "scopes": scopes, "name": name,
            "is_virtual": ps["virtual"],
            "first_comp": scopes[0] if scopes else None}
