#!/usr/bin/env python3
"""Improved MSVC x86 mangled-name stack-byte decoder (production).

Fixes over the pilot coffkit decoder:
- qualified names with digit back-reference components written without '@'
  separators (e.g. ?FUN_00401db0@f3m_00cec510@11@YAXXZ), including names
  with no '@@' at all;
- function-pointer argument types (P6... / P8...);
- class-name consumption in type position using the component grammar
  (identifier components end with '@', digit components are single chars,
  the name ends at a terminating '@' or at a signature/type start);
- reference encodings A/B/C/D and the '?A' return-type prefix;
- __fastcall register allocation (first two eligible args in ECX/EDX are
  not part of the callee-clean byte count);
- type back-references (digits) resolved through the signature's own
  type table.

Returns the callee-clean stack byte count, 0 for __cdecl, or None when the
signature cannot be determined (by-value class args of unknown size,
member-function pointers, templates, ...).
"""

_PRIM = {  # single-char primitive type -> stack bytes
    "D": 4, "E": 4, "F": 4, "G": 4, "H": 4, "I": 4, "J": 4, "K": 4,
    "C": 4, "M": 4, "N": 8, "O": 8,
}
_PRIM2 = {"_N": 4, "_J": 8, "_K": 8, "_H": 4, "_W": 4}
_CONVS = set("ABCDEFGHIJ")
_TYPE_START = set("PQRSABCDTUVWX_$?0123456789")


class _Fail(Exception):
    pass


def _is_ident_char(c):
    return c.isalnum() or c in "_?$<>"


def parse_qname(s, i):
    """Parse a qualified name starting at s[i]; return index just past it.

    Components: identifier (chars up to and including the separating '@')
    or digit back-references (single chars, no separators). The name ends
    when an identifier separator '@' is immediately followed by another
    '@' (consumed), or when digit components are followed by '@'
    (consumed), or at end of string.
    """
    n = len(s)
    while i < n:
        c = s[i]
        if c.isdigit():
            while i < n and s[i].isdigit():
                i += 1
            if i < n and s[i] == "@":
                return i + 1
            return i
        j = s.find("@", i)
        if j < 0:
            return n
        i = j + 1  # consumed component + separator '@'
        if i < n and s[i] == "@":
            return i + 1
        # otherwise another component (identifier or digit run) follows
    return i


def parse_type(s, i, ttab, taint=None, record=True):
    """Parse one type at s[i]; return (stack_bytes, next_i).

    stack_bytes is None for by-value class/template types (unknown size).
    Raises _Fail on unparseable input. Completed complex types are appended
    to ttab (their sizes) for digit back-references.
    """
    n = len(s)
    if i >= n:
        raise _Fail()
    c = s[i]
    if c.isdigit():
        if taint is not None:
            taint.append(True)
        d = ord(c) - 48
        if d < len(ttab):
            return ttab[d], i + 1
        raise _Fail()
    if c == "X":  # void (only as return type / empty args; treat as 0)
        return 0, i + 1
    if c == "_":
        code = s[i:i + 2]
        if code in _PRIM2:
            return _PRIM2[code], i + 2
        raise _Fail()
    if c in _PRIM:
        return _PRIM[c], i + 1
    if c == "?":
        # '?A' prefix (return-by-value/reference marker): parse inner type.
        if i + 1 < n and s[i + 1] == "A":
            return parse_type(s, i + 2, ttab, taint, record)
        raise _Fail()
    if c == "$":  # template type by value: unknown size, must consume
        j = parse_qname(s, i + 1)
        return None, j
    if c in "TUV":  # class/struct/union by value
        j = parse_qname(s, i + 1)
        if record:
            ttab.append(None)
        return None, j
    if c == "W":  # enum: W<digit?>?<qname>
        j = i + 1
        if j < n and s[j].isdigit():
            j += 1
        j = parse_qname(s, j)
        if record:
            ttab.append(4)
        return 4, j
    if c in "PQRS" or c in "ABCD":
        # pointer (PQRS) or reference (ABCD). Then optional CV letter,
        # then the pointee type.
        j = i + 1
        # function pointer: '6' (free) directly follows for P; for
        # references to functions the '6' also follows the letter.
        if j < n and s[j] == "6":
            j = _parse_functype(s, j, taint, ttab)
            if record:
                ttab.append(4)
            return 4, j
        if j < n and s[j] == "8":
            raise _Fail()  # member function pointer: size varies
        # optional CV letter before a non-function pointee
        if j + 1 < n and s[j] in "ABCD" and s[j + 1] in _TYPE_START:
            j += 1
        _sz, j = parse_type(s, j, ttab, taint, record=False)
        if record:
            ttab.append(4)
        return 4, j
    raise _Fail()


def _parse_functype(s, i, taint=None, ttab=None):
    """Parse a function type starting at the '6' in s[i]; return next index.

    Encoding: '6' <conv> <ret-type> <args...> where args is 'X' (void) or a
    type sequence closed by '@', and the whole type is closed by 'Z'.
    """
    n = len(s)
    j = i + 1
    if j >= n or s[j] not in _CONVS:
        raise _Fail()
    j += 1
    if ttab is None:
        ttab = []
    _sz, j = parse_type(s, j, ttab, taint, record=False)
    if j < n and s[j] == "X":
        j += 1
    else:
        while j < n and s[j] != "@":
            _sz, j = parse_type(s, j, ttab, taint, record=False)
        if j < n and s[j] == "@":
            j += 1
    if j < n and s[j] == "Z":
        j += 1
    return j


def _parse_args(s, i, ttab, taint=None):
    """Parse an argument list; return (list_of_(size, eligible), next_i).

    Terminates at '@' (consumed) or 'Z' (varargs marker, consumed).
    'X' alone means (void)."""
    args = []
    n = len(s)
    if i < n and s[i] == "X":
        return args, i + 1
    while i < n:
        if s[i] == "@":
            return args, i + 1
        if s[i] == "Z":
            return args, i + 1
        start = i
        sz, i = parse_type(s, i, ttab, taint)
        raw = s[start:i]
        eligible = sz is not None and sz <= 4 and not raw.startswith(("M", "N", "O"))
        args.append((sz, eligible))
    raise _Fail()


def decode_retbytes2(mangled):
    """Callee-clean stack bytes for a mangled name, or None."""
    if not mangled.startswith("?"):
        if "@" in mangled:
            tail = mangled.rsplit("@", 1)[1]
            if tail.isdigit():
                return int(tail)
        return 0
    s = mangled
    try:
        i = parse_qname(s, 1)
    except _Fail:
        return None
    rest = s[i:]
    if not rest:
        return None
    special = len(s) >= 3 and s[1] == "?" and s[2] in "01"
    try:
        return _decode_signature(rest, special)
    except _Fail:
        return None


def _decode_signature(rest, special=False, want_taint=False):
    """Decode from the first char after the qualified name.

    special=True for constructors/destructors (??0 / ??1): they carry no
    return type; after the calling convention an '@' precedes the args.
    """
    n = len(rest)
    conv = None
    i = 0
    if rest[0] == "Y":  # free function
        if n < 2:
            raise _Fail()
        conv = rest[1]
        i = 2
    elif n >= 3 and rest[1] in "ABCD" and rest[2] in _CONVS:
        # instance member: <class><this-cv><conv>
        conv = rest[2]
        i = 3
    elif n >= 2 and rest[1] in _CONVS:
        # static member: <class><conv>
        conv = rest[1]
        i = 2
    else:
        raise _Fail()
    if conv == "A":  # __cdecl: caller cleans
        if want_taint:
            return 0, False
        return 0
    if conv not in ("C", "E", "G", "I"):
        raise _Fail()
    ttab = []
    taint = []
    if special:
        if i >= n or rest[i] != "@":
            raise _Fail()
        i += 1
    else:
        _rsz, i = parse_type(rest, i, ttab, taint, record=False)
    args, i = _parse_args(rest, i, ttab, taint)
    total = 0
    nreg = 0
    for sz, eligible in args:
        if sz is None:
            raise _Fail()
        if conv == "I" and eligible and nreg < 2:
            nreg += 1
            continue
        total += sz
    if want_taint:
        return total, bool(taint)
    return total


def name_components(mangled):
    """Split a mangled name into its qualified-name components.

    Returns (components, signature_rest). Digit back-reference components
    are returned as-is (single-character strings)."""
    s = mangled
    if not s.startswith("?"):
        return [s], ""
    comps = []
    i = 1
    n = len(s)
    while i < n:
        c = s[i]
        if c.isdigit():
            j = i
            while j < n and s[j].isdigit():
                comps.append(s[j])
                j += 1
            i = j
            if i < n and s[i] == "@":
                i += 1
            break
        j = s.find("@", i)
        if j < 0:
            comps.append(s[i:])
            i = n
            break
        comps.append(s[i:j])
        i = j + 1
        if i < n and s[i] == "@":
            i += 1
            break
        if i < n and s[i].isdigit():
            continue
        if i >= n:
            break
    return comps, s[i:]


def symbol_hints(mangled):
    """(basename, class_hint, ns_hints) for declaration resolution.

    For ctors/dtors the basename is the class name itself. Components
    that are digits are back-references and are skipped as hints."""
    comps, _rest = name_components(mangled)
    if not comps:
        return mangled, None, []
    base = comps[0]
    if base.startswith("?0") or base.startswith("?1"):
        base = base[2:]
    elif base.startswith("??"):
        base = base[2:]
    cls_hint = None
    if len(comps) >= 2 and not comps[1].isdigit():
        cls_hint = comps[1]
    ns_hints = [c for c in comps[1:] if not c.isdigit()]
    return base, cls_hint, ns_hints


def decode_retbytes2_info(mangled):
    """(retbytes, used_type_backref) — retbytes may be None."""
    if not mangled.startswith("?"):
        return decode_retbytes2(mangled), False
    s = mangled
    try:
        i = parse_qname(s, 1)
    except _Fail:
        return None, False
    rest = s[i:]
    if not rest:
        return None, False
    special = len(s) >= 3 and s[1] == "?" and s[2] in "01"
    try:
        return _decode_signature(rest, special, want_taint=True)
    except _Fail:
        return None, True
