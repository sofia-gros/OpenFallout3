#!/usr/bin/env python3
"""MSVC mangled-name light demangler.

Extracts only what the generator's target resolution needs: the entity
kind (free function / method / ctor / dtor), the simple name, the scope
chain (innermost first), and static/virtual hints from the encoding
letter. The demangle is a hint only — resolution always verifies the
candidate against the canon source, so a heuristic miss degrades to a
classified failure, never to a wrong target.

MSVC layout: '?' name ('@' scope)* '@' encoding-chunk, where the
encoding chunk starts with the access/convention letters glued to the
type encoding (e.g. 'QAEX...'), which is what we scan for. Purely
numeric components are back-references, not scopes.
"""
import re

# member-function encoding letters (MSVC):
#   A,B private instance; C,D private static; E,F private virtual
#   I,J protected instance; K,L protected static; M,N protected virtual
#   Q,R public instance;   S,T public static;   U,V public virtual
#   Y,Z non-member functions
_STATIC_ENC = set("CDKLST")
_VIRTUAL_ENC = set("EFMNUV")
_ENC_RE = re.compile(r"^([A-X][A-Z][A-Z]|[YZ][A-Z])")


def demangle_lite(sym):
    """Returns dict(kind, name, scopes, is_static, is_virtual) or None.

    kind: 'free' | 'method' | 'ctor' | 'dtor' | 'operator' | 'data' |
          'vftable'
    scopes: scope components, innermost (the class) first.
    """
    if not sym or not sym.startswith("?"):
        return None
    parts = sym[1:].split("@")
    if not parts:
        return None
    name0 = parts[0]
    comps = parts[1:]
    if name0.startswith("?"):
        # special name: code is '?'+1 char (or '?_'+1 char); the class
        # name follows it directly inside the same component
        if len(name0) >= 2 and name0[1] == "_":
            code, cls = name0[1:3], name0[3:]
        elif len(name0) >= 2:
            code, cls = name0[1], name0[2:]
        else:
            return None
        # scopes end at the '@@' terminator (first empty component);
        # anything past it is the encoding chunk (e.g. 'QAE@XZ' must
        # not leak into the scope chain)
        raw_scopes = []
        for c in comps:
            if c == "":
                break
            raw_scopes.append(c)
        scopes = ([cls] if cls else []) + [c for c in raw_scopes
                                           if c and not c.isdigit()]
        if code == "0":
            kind = "ctor"
        elif code == "1":
            kind = "dtor"
        elif code in ("_E", "_G"):
            kind = "dtor"
        elif code == "_7":
            return {"kind": "vftable", "name": None, "scopes": scopes,
                    "is_static": False, "is_virtual": False}
        else:
            return {"kind": "operator", "name": None, "scopes": scopes,
                    "is_static": False, "is_virtual": False}
        if not scopes:
            return None
        # ctor/dtor: the entity name is the class itself (first scope)
        return {"kind": kind, "name": scopes[0], "scopes": scopes,
                "is_static": False, "is_virtual": False}
    enc = None
    enc_idx = len(comps)
    # The scope chain is terminated by '@@' — an empty component in the
    # '@' split — and the encoding chunk follows it. A scope name that
    # merely looks like an encoding chunk (e.g. the class 'ZCtl', whose
    # first two letters match [YZ][A-Z]) must not be taken for the
    # chunk: '?FUN_007500f0@ZCtl@@QAE...' is a member function of ZCtl,
    # not a free function. So look past the '@@' terminator first and
    # only fall back to scanning when there is none.
    for k, c in enumerate(comps):
        if c == "" and k + 1 < len(comps) and _ENC_RE.match(comps[k + 1]):
            enc, enc_idx = comps[k + 1][0], k + 1
            break
    if enc is None:
        for k, c in enumerate(comps):
            if _ENC_RE.match(c):
                enc, enc_idx = c[0], k
                break
            if c == "" and k + 1 < len(comps) and _ENC_RE.match(comps[k + 1]):
                enc, enc_idx = comps[k + 1][0], k + 1
                break
    scopes = [c for c in comps[:enc_idx] if c and not c.isdigit()]
    first_comp = comps[0] if comps else None
    if enc is None:
        return {"kind": "data", "name": name0, "scopes": scopes,
                "is_static": False, "is_virtual": False,
                "first_comp": first_comp}
    kind = "free" if enc in "YZ" else "method"
    return {"kind": kind, "name": name0, "scopes": scopes,
            "is_static": enc in _STATIC_ENC,
            "is_virtual": enc in _VIRTUAL_ENC,
            "first_comp": first_comp}
