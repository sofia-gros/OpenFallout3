#!/usr/bin/env python3
"""Decode an MSVC mangled function signature into C++ declaration text.

Used by build_m.py to generate canon driver declarations whose mangled
names match the canon unit exactly. The declaration parser (decl.py)
drops cv-qualifiers, but MSVC encodes them in the symbol (a const
method is QBE not QAE; a pointer to const is PBU not PAU), so a
declaration rebuilt from the parsed signature alone can reference a
symbol that does not exist (LNK2019). Decoding the true symbol avoids
that whole class.

Subset: primitive types, pointers/references with pointee cv,
struct/class/union names (bare last component, back-references
resolved), member/free functions, ctors/dtors (parameters only).
Parameter lists end with '@Z' after at least one type, or are 'XZ'
(void). Anything else raises DecodeFail and the caller falls back.
"""
import re


class DecodeFail(Exception):
    pass


PRIM = {
    "X": "void", "D": "char", "C": "signed char", "E": "unsigned char",
    "F": "short", "G": "unsigned short", "H": "int", "I": "unsigned int",
    "J": "long", "K": "unsigned long", "M": "float", "N": "double",
    "W": "wchar_t",
}
PRIM2 = {"_N": "bool", "_W": "wchar_t", "_J": "long long",
         "_K": "unsigned long long"}


class Decoder:
    def __init__(self, sym):
        self.s = sym
        self.names = []   # identifier back-reference table
        self.types = []   # type back-reference table

    def _add_name(self, n):
        if n not in self.names:
            self.names.append(n)

    def _reg_type(self, t):
        if t not in self.types and len(self.types) < 10:
            self.types.append(t)

    # A qualified name is a sequence of elements separated by '@' and
    # terminated by '@@'. An element is an identifier or a single-digit
    # back-reference; a digit element may follow another digit element
    # with no separator.
    def _read_element(self, i):
        """Returns (name, i_after, was_digit_backref)."""
        s = self.s
        if i >= len(s):
            raise DecodeFail("eof in name")
        c = s[i]
        if c.isdigit():
            idx = int(c)
            if idx >= len(self.names):
                raise DecodeFail("name backref %d" % idx)
            return self.names[idx], i + 1, True
        j = i
        while j < len(s) and (s[j].isalnum() or s[j] in "_$"):
            j += 1
        if j == i:
            raise DecodeFail("bad name element at %d" % i)
        name = s[i:j]
        self._add_name(name)
        return name, j, False

    def _read_tail(self, i, last_was_digit=False):
        """Read the remaining elements of a qualified name whose first
        element was already consumed; i points just past it. Returns
        (last_element, i_after).

        Terminator (measured against real symbols): after an
        identifier element the name ends with '@@'; after a digit
        back-reference element it ends with a single '@' (e.g. the
        class back-reference in 'PAU12@PAUVec@@@Z')."""
        s = self.s
        last = None
        while True:
            if i >= len(s):
                raise DecodeFail("eof in qualified name")
            c = s[i]
            if c == "@":
                if last_was_digit:
                    return last, i + 1
                if i + 1 < len(s) and s[i + 1] == "@":
                    return last, i + 2
                i += 1
                last, i, last_was_digit = self._read_element(i)
            elif c.isdigit():
                last, i, last_was_digit = self._read_element(i)
            else:
                raise DecodeFail("expected @ in qualified name")

    def parse_qualified(self, i):
        """Parse a qualified name starting at element position i.
        Returns (first_element, i_after). For a struct/class type the
        first element is the type's own name; the rest are its scopes,
        innermost first."""
        first, i, was_digit = self._read_element(i)
        _last, i = self._read_tail(i, was_digit)
        return first, i

    def decode_type(self, i):
        s = self.s
        if i >= len(s):
            raise DecodeFail("eof in type")
        c = s[i]
        if c.isdigit():
            idx = int(c)
            if idx >= len(self.types):
                raise DecodeFail("type backref %d" % idx)
            return self.types[idx], i + 1
        if c in PRIM:
            t = PRIM[c]
            self._reg_type(t)
            return t, i + 1
        if c == "_":
            t = PRIM2.get(s[i:i + 2])
            if t is None:
                raise DecodeFail("prim2 %s" % s[i:i + 2])
            self._reg_type(t)
            return t, i + 2
        if c in "PA":
            if i + 1 >= len(s):
                raise DecodeFail("eof in ptr")
            cv = s[i + 1]
            if cv not in "ABCD":
                raise DecodeFail("ptr cv %s" % cv)
            inner, j = self.decode_type(i + 2)
            t = ("const " if cv in "BD" else "") + inner \
                + (" *" if c == "P" else " &")
            self._reg_type(t)
            return t, j
        if c in "UTV":
            name, j = self.parse_qualified(i + 1)
            if name is None:
                raise DecodeFail("empty struct name")
            self._reg_type(name)
            return name, j
        raise DecodeFail("type code %s" % c)


def _decode_params(d, i):
    s = d.s
    params = []
    if s[i:i + 2] == "XZ":
        return [], i + 2
    while True:
        if i >= len(s):
            raise DecodeFail("eof in params")
        if s[i] == "Z":
            return params, i + 1
        if s[i] == "@":
            if i + 1 < len(s) and s[i + 1] == "Z":
                return params, i + 2
            raise DecodeFail("stray @ in params")
        t, i = d.decode_type(i)
        params.append(t)


def decode_signature(sym):
    """Returns dict(ret, params, const, static, kind) of declaration
    texts, or raises DecodeFail. ret is None for ctor/dtor."""
    if not sym or not sym.startswith("?"):
        raise DecodeFail("not a mangled name")
    d = Decoder(sym)
    if sym.startswith("??"):
        # special name: '??' code class... (ctor/dtor/operator)
        body = sym[2:]
        if body.startswith("_"):
            code, off = body[:2], 2
        else:
            code, off = body[:1], 1
        if code not in ("0", "1"):
            raise DecodeFail("special name %s not ctor/dtor" % code)
        m = re.match(r"([^@]*)", body[off:])
        cls = m.group(1)
        if not cls:
            raise DecodeFail("ctor without class")
        d._add_name(cls)
        i = 2 + off + len(cls)
        _last, i = d._read_tail(i)
        if i + 2 >= len(sym):
            raise DecodeFail("eof at ctor access")
        i += 3  # access, cv, calling convention
        if i < len(sym) and sym[i] == "@":
            i += 1  # empty return-type slot of ctor/dtor
        params, _i = _decode_params(d, i)
        return {"ret": None, "params": params, "const": False,
                "static": False,
                "kind": "ctor" if code == "0" else "dtor"}
    # ordinary function: name element, then scope tail
    m = re.match(r"\?([^@]*)", sym)
    name = m.group(1)
    if not name:
        raise DecodeFail("empty name")
    d._add_name(name)
    i = 1 + len(name)
    _last, i = d._read_tail(i)
    if i >= len(sym):
        raise DecodeFail("no encoding chunk")
    access = sym[i]
    is_free = access in "YZ"
    is_static = access in "CDKLST"
    i += 1
    is_const = False
    if is_free or is_static:
        i += 1  # calling convention
    else:
        if i >= len(sym):
            raise DecodeFail("eof at cv")
        is_const = sym[i] in "BD"
        i += 2  # cv + calling convention
    ret, i = d.decode_type(i)
    params, i = _decode_params(d, i)
    return {"ret": ret, "params": params, "const": is_const,
            "static": is_static, "kind": "free" if is_free else "method"}
