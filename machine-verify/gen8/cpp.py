#!/usr/bin/env python3
"""Minimal C++ subset lexer/parser for f3_decomp reconstructed sources.

Produces a small AST sufficient for trace-preserving transpilation of
straight-line / control-flow scalar functions. Anything outside the subset
raises ParseError with a reason string (used as generation-failure reasons).
"""
import re


class ParseError(Exception):
    pass


# ---------------------------------------------------------------- lexer
TOKEN_RE = re.compile(r"""
    (?P<ws>\s+)
  | (?P<comment>//[^\n]*|/\*.*?\*/)
  | (?P<str>"(?:\\.|[^"\\])*")
  | (?P<chr>'(?:\\.|[^'\\])*')
  | (?P<num>0[xX][0-9a-fA-F]+[uUlL]*|\d+\.\d*(?:[eE][+-]?\d+)?[fFlL]?|\.\d+(?:[eE][+-]?\d+)?[fFlL]?|\d+(?:[eE][+-]?\d+)[fFlL]?|\d+[uUlL]*)
  | (?P<id>[A-Za-z_][A-Za-z0-9_]*)
  | (?P<op><<|>>|->|::|\+\+|--|<=|>=|==|!=|&&|\|\||\+=|-=|\*=|/=|%=|&=|\|=|\^=|\.\.\.)
  | (?P<punct>.)
""", re.VERBOSE | re.DOTALL)


class Tok:
    __slots__ = ("kind", "text")

    def __init__(self, kind, text):
        self.kind = kind
        self.text = text

    def __repr__(self):
        return "Tok(%s,%r)" % (self.kind, self.text)


def lex(src):
    toks = []
    i = 0
    while i < len(src):
        m = TOKEN_RE.match(src, i)
        if not m:
            raise ParseError("lex fail at %d" % i)
        i = m.end()
        kind = m.lastgroup
        if kind in ("ws", "comment"):
            continue
        toks.append(Tok(kind, m.group()))
    toks.append(Tok("eof", ""))
    return toks


# ---------------------------------------------------------------- types
# Type = tuple: ('prim', name) | ('ptr', T) | ('ref', T) | ('array', T, n|None)
#              | ('struct', name) | ('func', ret, [params]) | ('vaargs',)
PRIMS = {
    "void", "bool", "char", "signed char", "unsigned char", "wchar_t",
    "short", "short int", "unsigned short", "unsigned short int",
    "int", "unsigned", "unsigned int", "long", "long int",
    "unsigned long", "unsigned long int", "long long", "unsigned long long",
    "float", "double", "long double", "size_t", "intptr_t", "uintptr_t",
}
INT_RANK = {  # (rank, signed)
    "bool": (0, False), "char": (1, True), "signed char": (1, True),
    "unsigned char": (1, False), "wchar_t": (2, False),
    "short": (2, True), "short int": (2, True),
    "unsigned short": (2, False), "unsigned short int": (2, False),
    "int": (3, True), "unsigned": (3, False), "unsigned int": (3, False),
    "long": (4, True), "long int": (4, True),
    "unsigned long": (4, False), "unsigned long int": (4, False),
    "long long": (5, True), "unsigned long long": (5, False),
    "size_t": (4, False), "intptr_t": (4, True), "uintptr_t": (4, False),
}
FLOATS = {"float", "double", "long double"}


def is_int(t):
    return t[0] == "prim" and t[1] in INT_RANK


def is_float(t):
    return t[0] == "prim" and t[1] in FLOATS


def is_scalar(t):
    return is_int(t) or is_float(t) or t[0] in ("ptr",)


def common_type(a, b):
    """C++ usual arithmetic conversions (subset)."""
    if a == b:
        return a
    if is_float(a) or is_float(b):
        for f in ("long double", "double", "float"):
            if a == ("prim", f) or b == ("prim", f):
                return ("prim", f)
    if is_int(a) and is_int(b):
        ra, sa = INT_RANK[a[1]]
        rb, sb = INT_RANK[b[1]]
        if ra < 3 and rb < 3:
            return ("prim", "int")
        if sa == sb:
            return a if ra >= rb else b
        # mixed signedness: unsigned of >= rank wins; else signed if it fits
        if sa and not sb:
            s, u, rs, ru = a, b, ra, rb
        else:
            s, u, rs, ru = b, a, rb, ra
        if ru >= rs:
            return u
        return s
    return a


# Well-known typedef names from the Win32 API, the MSVC CRT and the
# C99 stdint headers.  Canon units (the f3twins CRT-adjacent units in
# particular) write signatures with these names and no typedef is in
# scope for the block parser, so without this table every such
# signature dies as 'unknown type'.  Consulted only when the name is
# not a known struct and does not start a primitive phrase.
TYPEDEFS = {
    "PVOID": ("ptr", ("prim", "void")), "LPVOID": ("ptr", ("prim", "void")),
    "PCVOID": ("ptr", ("prim", "void")), "LPCVOID": ("ptr", ("prim", "void")),
    "DWORD": ("prim", "unsigned int"), "DWORD32": ("prim", "unsigned int"),
    "DWORD64": ("prim", "unsigned long long"),
    "LONG": ("prim", "int"), "LONGLONG": ("prim", "long long"),
    "ULONG": ("prim", "unsigned int"),
    "ULONGLONG": ("prim", "unsigned long long"),
    "INT": ("prim", "int"), "INT32": ("prim", "int"),
    "INT64": ("prim", "long long"),
    "UINT": ("prim", "unsigned int"), "UINT32": ("prim", "unsigned int"),
    "UINT64": ("prim", "unsigned long long"),
    "BOOL": ("prim", "int"), "BOOLEAN": ("prim", "unsigned char"),
    "BYTE": ("prim", "unsigned char"), "WORD": ("prim", "unsigned short"),
    "PBYTE": ("ptr", ("prim", "unsigned char")),
    "LPBYTE": ("ptr", ("prim", "unsigned char")),
    "WCHAR": ("prim", "unsigned short"),
    "LPSTR": ("ptr", ("prim", "char")), "LPCSTR": ("ptr", ("prim", "char")),
    "LPWSTR": ("ptr", ("prim", "unsigned short")),
    "LPCWSTR": ("ptr", ("prim", "unsigned short")),
    "PSTR": ("ptr", ("prim", "char")), "PCSTR": ("ptr", ("prim", "char")),
    "HANDLE": ("ptr", ("prim", "void")), "HMODULE": ("ptr", ("prim", "void")),
    "HINSTANCE": ("ptr", ("prim", "void")), "HWND": ("ptr", ("prim", "void")),
    "HRESULT": ("prim", "int"),
    "WPARAM": ("prim", "unsigned int"), "LPARAM": ("prim", "int"),
    "LRESULT": ("prim", "int"),
    "SIZE_T": ("prim", "unsigned int"), "SSIZE_T": ("prim", "int"),
    "ATOM": ("prim", "unsigned short"),
    "VOID": ("prim", "void"),
    "errno_t": ("prim", "int"), "time_t": ("prim", "int"),
    "ptrdiff_t": ("prim", "int"),
    "__int64": ("prim", "long long"), "__int32": ("prim", "int"),
    "__int16": ("prim", "short"), "__int8": ("prim", "char"),
    "uint8_t": ("prim", "unsigned char"), "int8_t": ("prim", "char"),
    "uint16_t": ("prim", "unsigned short"), "int16_t": ("prim", "short"),
    "uint32_t": ("prim", "unsigned int"), "int32_t": ("prim", "int"),
    "uint64_t": ("prim", "unsigned long long"),
    "int64_t": ("prim", "long long"),
    "u8": ("prim", "unsigned char"), "s8": ("prim", "char"),
    "u16": ("prim", "unsigned short"), "s16": ("prim", "short"),
    "u32": ("prim", "unsigned int"), "s32": ("prim", "int"),
    "u64": ("prim", "unsigned long long"), "s64": ("prim", "long long"),
}


# ---------------------------------------------------------------- parser
def _eval_const_int(toks):
    """Evaluate a constant integer expression over literal tokens
    (array bounds in canon declarations: 0x2c - 0x1c, (4 + 2) * 3).
    Only numeric literals, parentheses and integer operators are
    accepted; anything else raises ParseError."""
    pos = [0]

    def peek():
        return toks[pos[0]] if pos[0] < len(toks) else None

    def parse_expr():
        v = parse_term()
        while peek() is not None and peek().text in (
                "+", "-", "<<", ">>", "&", "|", "^"):
            op = toks[pos[0]].text
            pos[0] += 1
            r = parse_term()
            if op == "+":
                v = v + r
            elif op == "-":
                v = v - r
            elif op == "<<":
                v = v << r
            elif op == ">>":
                v = v >> r
            elif op == "&":
                v = v & r
            elif op == "|":
                v = v | r
            else:
                v = v ^ r
        return v

    def parse_term():
        v = parse_factor()
        while peek() is not None and peek().text in ("*", "/", "%"):
            op = toks[pos[0]].text
            pos[0] += 1
            r = parse_factor()
            if op == "*":
                v = v * r
            elif op == "/":
                if r == 0:
                    raise ParseError("array size not constant")
                v = int(v / r) if (v < 0) != (r < 0) and v % r else v // r
            else:
                if r == 0:
                    raise ParseError("array size not constant")
                v = v % r
        return v

    def parse_factor():
        t = peek()
        if t is None:
            raise ParseError("array size not constant")
        if t.text == "(":
            pos[0] += 1
            v = parse_expr()
            if peek() is None or peek().text != ")":
                raise ParseError("array size not constant")
            pos[0] += 1
            return v
        if t.text in ("-", "+"):
            pos[0] += 1
            v = parse_factor()
            return -v if t.text == "-" else v
        if t.kind != "num":
            raise ParseError("array size not constant")
        pos[0] += 1
        text = t.text.rstrip("uUlL")
        try:
            return int(text, 0)
        except ValueError:
            raise ParseError("array size not constant")

    v = parse_expr()
    if pos[0] != len(toks):
        raise ParseError("array size not constant")
    return v


class Parser:
    def __init__(self, toks):
        self.toks = toks
        self.i = 0

    def peek(self, k=0):
        return self.toks[min(self.i + k, len(self.toks) - 1)]

    def next(self):
        if self.i >= len(self.toks):
            raise ParseError("unexpected end of tokens")
        t = self.toks[self.i]
        self.i += 1
        return t

    def at(self, text):
        return self.peek().text == text

    def eat(self, text):
        if self.at(text):
            self.next()
            return True
        return False

    def expect(self, text):
        if not self.eat(text):
            raise ParseError("expected %r got %r" % (text, self.peek().text))

    def at_id(self, text=None):
        t = self.peek()
        return t.kind == "id" and (text is None or t.text == text)

    # ---------- types ----------
    def _skip_template_args(self):
        # at '<': consume a balanced <...> span ('>>' closes two levels)
        depth = 0
        while True:
            t = self.next()
            if t.kind == "eof":
                raise ParseError("unterminated template args")
            if t.text == "<":
                depth += 1
            elif t.text == ">":
                depth -= 1
            elif t.text == ">>":
                depth -= 2
            elif t.text == "<<":
                depth += 2
            if depth <= 0:
                return

    def _array_bound(self):
        """Consume a constant integer array bound (the tokens up to
        the closing ']') and return its value.  Canon declarations
        spell bounds as arithmetic on literals (char pad2[0x2c -
        0x1c]); anything non-constant raises ParseError, as a bare
        non-numeric token did before."""
        toks = []
        depth = 0
        while True:
            t = self.peek()
            if t.kind == "eof":
                raise ParseError("unterminated array bound")
            if t.text == "]" and depth == 0:
                break
            if t.text == "[":
                depth += 1
            elif t.text == "]":
                depth -= 1
            toks.append(self.next())
        return _eval_const_int(toks)

    def parse_type(self, structs):
        """Parse a type; returns (Type, name|None). Consumes declarator name
        and abstract/array/pointer suffixes as needed by context."""
        const = False
        while self.at_id("const") or self.at_id("volatile"):
            self.next()
            const = True
        # base
        parts = []
        if self.at_id("struct") or self.at_id("class") or self.at_id("union"):
            kw = self.next().text
            nm = self.next()
            if nm.kind != "id":
                raise ParseError("struct name expected")
            base = ("struct", nm.text)
            if kw == "union":
                raise ParseError("union type")
            if self.at("<"):
                self._skip_template_args()
        elif self.at_id("enum"):
            self.next()
            nm = self.next()
            base = ("prim", "int")
            _ = nm
        else:
            # primitive multi-word
            while self.peek().kind == "id" and self.peek().text in (
                    "unsigned", "signed", "long", "short", "int", "char",
                    "float", "double", "bool", "void", "wchar_t", "size_t",
                    "intptr_t", "uintptr_t", "const", "volatile"):
                w = self.next().text
                if w in ("const", "volatile"):
                    const = True
                    continue
                parts.append(w)
            name = " ".join(parts)
            if name in ("",):
                # could be a struct name used bare, or a typedef'd name,
                # or a scope-qualified name A::B::C (last component is the
                # type; earlier components are namespaces/classes)
                t = self.peek()
                if t.kind == "id" and self.peek(1).text == "::":
                    last = None
                    while self.peek().kind == "id" and self.peek(1).text == "::":
                        self.next()  # scope component
                        self.next()  # '::'
                        nt = self.next()
                        if nt.kind != "id":
                            raise ParseError("qualified type name part")
                        last = nt.text
                    if last in PRIMS:
                        base = ("prim", last)
                    else:
                        base = ("struct", last)
                    if self.at("<"):
                        self._skip_template_args()
                elif t.kind == "id" and t.text in structs:
                    base = ("struct", t.text)
                    self.next()
                    if self.at("<"):
                        self._skip_template_args()
                elif t.kind == "id" and t.text in TYPEDEFS:
                    # a pointer typedef (PVOID & friends) yields a
                    # ready-made tuple; the declarator chain below wraps
                    # it like any other base type
                    base = TYPEDEFS[t.text]
                    self.next()
                    if self.at("<"):
                        self._skip_template_args()
                elif t.kind == "id":
                    # A named type this unit never declares (it is
                    # defined in another unit): keep it as an opaque
                    # struct reference instead of dropping the whole
                    # declaration on the floor.  The qualified-name
                    # branch above already treats unknown names this
                    # way.  Uses that need the layout fail downstream
                    # as unresolved-struct, where they belong; pointer
                    # and reference uses -- the common case in
                    # signatures -- proceed.
                    base = ("struct", t.text)
                    self.next()
                    if self.at("<"):
                        self._skip_template_args()
                else:
                    raise ParseError("unknown type at %r" % t.text)
            else:
                if name == "unsigned":
                    name = "unsigned int"
                if name == "long":
                    name = "long int" if False else "long"
                if name not in PRIMS:
                    raise ParseError("unknown prim type %r" % name)
                base = ("prim", name)
        # pointer/reference chain (prefix declarator)
        t = base
        while True:
            if self.at("*"):
                self.next()
                while self.at_id("const") or self.at_id("volatile"):
                    self.next()
                t = ("ptr", t)
            elif self.at("&"):
                self.next()
                t = ("ref", t)
            else:
                break
        # function-pointer declarator: '(' '*' name? ')' '(' params ')'
        # (also the plain parenthesized declarator '(' '*' name ')')
        nm = None
        have_name = False
        _cc = ("__cdecl", "__stdcall", "__fastcall", "__thiscall", "__clrcall")
        if self.at("(") and (self.peek(1).text in ("*", "&")
                             or self.peek(1).text in _cc):
            save = self.i
            self.next()
            # calling-convention words may sit inside the parens:
            # 'void (__stdcall* DAT_x)(void*)'
            while self.peek().text in _cc:
                self.next()
            stars = 0
            while self.at("*") or self.at("&"):
                self.next()
                stars += 1
            while self.peek().text in _cc:
                self.next()
            nm2 = None
            if self.peek().kind == "id":
                nm2 = self.next().text
            if self.eat(")"):
                if self.at("("):
                    self.next()
                    params = []
                    if not self.at(")"):
                        while True:
                            pty, _pn = self.parse_type(structs)
                            params.append(pty)
                            if self.eat(","):
                                continue
                            break
                    self.expect(")")
                    t = ("ptr", ("func", t, params))
                    while self.at("["):
                        self.next()
                        n = None
                        if not self.at("]"):
                            n = self._array_bound()
                        self.expect("]")
                        t = ("array", t, n)
                    return t, nm2
                # plain parenthesized declarator (*name)
                for _ in range(stars):
                    t = ("ptr", t)
                nm = nm2
                have_name = True
            else:
                self.i = save
        # declarator name
        if not have_name and self.peek().kind == "id":
            nm = self.next().text
        # array suffix
        while self.at("["):
            self.next()
            n = None
            if not self.at("]"):
                n = self._array_bound()
            self.expect("]")
            t = ("array", t, n)
        return t, nm

    # ---------- expressions ----------
    def parse_expr(self):
        return self.parse_assign()

    def parse_assign(self):
        lhs = self.parse_cond()
        if self.peek().text in ("=", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>="):
            op = self.next().text
            rhs = self.parse_assign()
            return ("assign", op, lhs, rhs)
        return lhs

    def parse_cond(self):
        c = self.parse_bin(0)
        if self.at("?"):
            self.next()
            a = self.parse_expr()
            self.expect(":")
            b = self.parse_cond()
            return ("ternary", c, a, b)
        return c

    BIN_LEVELS = [
        ["||"], ["&&"], ["|"], ["^"], ["&"], ["==", "!="],
        ["<", ">", "<=", ">="], ["<<", ">>"], ["+", "-"], ["*", "/", "%"],
    ]

    def parse_bin(self, lvl):
        if lvl >= len(self.BIN_LEVELS):
            return self.parse_unary()
        lhs = self.parse_bin(lvl + 1)
        while self.peek().text in self.BIN_LEVELS[lvl]:
            op = self.next().text
            rhs = self.parse_bin(lvl + 1)
            lhs = ("bin", op, lhs, rhs)
        return lhs

    def parse_unary(self):
        t = self.peek()
        if t.text in ("-", "+", "!", "~", "*", "&"):
            op = self.next().text
            e = self.parse_unary()
            return ("un", op, e)
        if t.text in ("++", "--"):
            op = self.next().text
            e = self.parse_unary()
            return ("pre", op, e)
        if t.kind == "id" and t.text == "sizeof":
            self.next()
            if self.at("("):
                save = self.i
                try:
                    self.next()
                    ty, nm = self.parse_type(self._structs)
                    if nm is not None:
                        raise ParseError("sizeof named type")
                    self.expect(")")
                    return ("sizeof_ty", ty)
                except ParseError:
                    self.i = save
            e = self.parse_unary()
            return ("sizeof_expr", e)
        if t.kind == "id" and t.text == "delete":
            # delete / delete[]: a keyword unary operator whose node
            # form matches the clang adapter's ("delete", operand,
            # is_array), consumed by emit's _delete model.  Without
            # this, token-parsed bodies (destructors: `{ delete this;
            # }`) died with "expected ';' got 'this'".
            self.next()
            is_array = False
            if self.at("["):
                self.next()
                self.expect("]")
                is_array = True
            e = self.parse_unary()
            return ("delete", e, is_array)
        # C-style cast: '(' type ')'
        if t.text == "(" :
            save = self.i
            try:
                self.next()
                ty, nm = self.parse_type(self._structs)
                if nm is not None:
                    raise ParseError("cast with name")
                self.expect(")")
                if self.at("{"):
                    # compound literal (Type){...}
                    lst = self.parse_init_list()
                    return ("initlist", ty, lst[2])
                e = self.parse_unary()
                return ("cast", ty, e)
            except ParseError:
                self.i = save
        return self.parse_postfix()

    def parse_postfix(self):
        e = self.parse_primary()
        while True:
            if self.at("{") and e[0] in ("ident", "qident"):
                # direct list initialization Type{...}
                nm = e[1] if e[0] == "ident" else e[2]
                if nm not in self._structs:
                    break
                lst = self.parse_init_list()
                e = ("initlist", ("struct", nm), lst[2])
            elif self.at("("):
                args, vaargs = self.parse_args()
                e = ("call", e, args, vaargs)
            elif self.at("["):
                self.next()
                idx = self.parse_expr()
                self.expect("]")
                e = ("index", e, idx)
            elif self.at(".") or self.at("->"):
                op = self.next().text
                nm = self.next()
                if nm.kind != "id":
                    raise ParseError("member name expected")
                e = ("member", e, nm.text, op == "->")
            elif self.peek().text in ("++", "--"):
                op = self.next().text
                e = ("post", op, e)
            else:
                break
        return e

    def parse_init_list(self):
        """Parse an initializer list; the current token is '{'.
        Returns ("initlist", None, elems): the target type is not
        known at this level and is supplied by the context (a
        declaration's type, or a cast's type, which rewrites the
        None). Elements are assignment expressions; a nested '{'
        recurses. A `.name =` / `[expr] =` designator is kept on its
        element as ("desig", key, elem). A trailing comma is allowed.
        """
        self.expect("{")
        elems = []
        if self.at("}"):
            self.next()
            return ("initlist", None, elems)
        while True:
            key = None
            if self.at("."):
                save = self.i
                self.next()
                nt = self.next()
                if nt.kind == "id" and self.at("="):
                    self.next()
                    key = nt.text
                else:
                    self.i = save
            elif self.at("["):
                save = self.i
                self.next()
                try:
                    kexpr = self.parse_expr()
                    self.expect("]")
                    if not self.at("="):
                        raise ParseError("designator without =")
                    self.next()
                    key = kexpr
                except ParseError:
                    self.i = save
                    key = None
            if self.at("{"):
                e = self.parse_init_list()
            else:
                e = self.parse_assign()
            if key is not None:
                e = ("desig", key, e)
            elems.append(e)
            if self.eat(","):
                if self.at("}"):
                    break
                continue
            break
        self.expect("}")
        return ("initlist", None, elems)

    def parse_args(self):
        self.expect("(")
        args = []
        vaargs = False
        if self.at(")"):
            self.next()
            return args, vaargs
        while True:
            if self.at("..."):
                self.next()
                vaargs = True
                self.expect(")")
                break
            args.append(self.parse_assign())
            if self.eat(","):
                continue
            self.expect(")")
            break
        return args, vaargs

    def _operator_name(self):
        # 'operator' already consumed: compose 'operator new', 'operator==',
        # 'operator()', 'operator[]' etc.
        t = self.peek()
        if t.kind == "id":
            return "operator " + self.next().text
        if t.text in ("(", "["):
            open_t = self.next().text
            close = ")" if open_t == "(" else "]"
            self.expect(close)
            return "operator" + open_t + close
        return "operator" + self.next().text

    def parse_primary(self):
        t = self.next()
        if t.kind == "num":
            return ("num", t.text)
        if t.kind == "str":
            return ("str", t.text)
        if t.kind == "chr":
            return ("chr", t.text)
        if t.text == "(":
            e = self.parse_assign()
            if self.at(","):
                exprs = [e]
                while self.eat(","):
                    exprs.append(self.parse_assign())
                self.expect(")")
                return ("comma", exprs)
            self.expect(")")
            return e
        if t.text == "{":
            # bare list in expression position (return / argument /
            # assignment right-hand side): the target type comes
            # from the context at emit time.
            self.i -= 1
            return self.parse_init_list()
        if t.text == "::":
            # global-scope-qualified name ::a::b
            nt = self.next()
            if nt.kind != "id":
                raise ParseError("scoped name part")
            name = nt.text
            quals = []
            while self.at("::"):
                self.next()
                nt = self.next()
                if nt.kind != "id":
                    raise ParseError("scoped name part")
                quals.append(name)
                name = nt.text
            if quals:
                return ("qident", tuple(quals), name)
            return ("ident", name)
        if t.kind == "id":
            if t.text in ("true", "false"):
                return ("bool", t.text == "true")
            if t.text == "this":
                return ("this",)
            if t.text == "nullptr" or t.text == "NULL":
                return ("null",)
            if t.text == "new":
                placement = None
                if self.at("("):
                    save = self.i
                    try:
                        args, _ = self.parse_args()
                        placement = args
                    except ParseError:
                        self.i = save
                try:
                    ty, nm = self.parse_type(self._structs)
                    if nm is not None:
                        raise ParseError("new with name")
                except ParseError:
                    if placement is None:
                        raise
                    # 'new (Type)' parenthesized type form
                    self.i = save
                    self.expect("(")
                    ty, nm = self.parse_type(self._structs)
                    if nm is not None:
                        raise ParseError("new with name")
                    self.expect(")")
                    placement = None
                count = None
                args = None
                if self.at("["):
                    self.next()
                    count = self.parse_expr()
                    self.expect("]")
                elif self.at("("):
                    args, _ = self.parse_args()
                return ("new", ty, placement, args, count)
            if t.text == "operator":
                return ("ident", self._operator_name())
            # C++ cast expressions: static_cast<T>(e) and friends.
            # Unparsed, the '<' degraded into a comparison against an
            # unknown identifier of the same name.
            if t.text in ("static_cast", "reinterpret_cast", "const_cast",
                          "dynamic_cast") and self.at("<"):
                self.next()
                ty, _nm = self.parse_type(self._structs)
                self.expect(">")
                self.expect("(")
                e = self.parse_expr()
                self.expect(")")
                if t.text == "dynamic_cast":
                    return ("dyncast", ty, e)
                return ("cast", ty, e)
            # scoped name a::b::c -- the qualifier decides qualified
            # member calls (Base::Method(...) in a derived method), so
            # it is kept on the node; plain value uses read the last
            # component via the ident paths.
            name = t.text
            quals = []
            while self.at("::"):
                self.next()
                if self.at_id("operator"):
                    self.next()
                    name = self._operator_name()
                    break
                nt = self.next()
                if nt.kind != "id":
                    raise ParseError("scoped name part")
                quals.append(name)
                name = nt.text
            if quals:
                return ("qident", tuple(quals), name)
            # functional cast: Type(args) where Type is a prim/struct name
            return ("ident", name)
        raise ParseError("unexpected token %r" % t.text)

    # ---------- statements ----------
    def parse_stmt(self):
        t = self.peek()
        if t.text == "{":
            self.next()
            body = []
            while not self.at("}"):
                body.append(self.parse_stmt())
            self.expect("}")
            return ("block", body)
        if t.kind == "id":
            if t.text == "if":
                self.next()
                self.expect("(")
                c = self.parse_expr()
                self.expect(")")
                a = self.parse_stmt()
                b = None
                if self.at_id("else"):
                    self.next()
                    b = self.parse_stmt()
                return ("if", c, a, b)
            if t.text == "while":
                self.next()
                self.expect("(")
                c = self.parse_expr()
                self.expect(")")
                body = self.parse_stmt()
                return ("while", c, body)
            if t.text == "do":
                self.next()
                body = self.parse_stmt()
                if not self.at_id("while"):
                    raise ParseError("do-while")
                self.next()
                self.expect("(")
                c = self.parse_expr()
                self.expect(")")
                self.expect(";")
                return ("dowhile", body, c)
            if t.text == "for":
                self.next()
                self.expect("(")
                init = None
                if not self.at(";"):
                    init = self.parse_stmt()
                else:
                    self.next()
                cond = None
                if not self.at(";"):
                    cond = self.parse_expr()
                self.expect(";")
                inc = None
                if not self.at(")"):
                    inc = self.parse_expr()
                self.expect(")")
                body = self.parse_stmt()
                return ("for", init, cond, inc, body)
            if t.text == "return":
                self.next()
                if self.at(";"):
                    self.next()
                    return ("return", None)
                e = self.parse_expr()
                self.expect(";")
                return ("return", e)
            if t.text == "break":
                self.next()
                self.expect(";")
                return ("break",)
            if t.text == "continue":
                self.next()
                self.expect(";")
                return ("continue",)
            if t.text == "switch":
                self.next()
                self.expect("(")
                d = self.parse_expr()
                self.expect(")")
                self.expect("{")
                stmts = []
                while not self.at("}"):
                    if self.at_id("case"):
                        self.next()
                        e = self.parse_expr()
                        self.expect(":")
                        stmts.append(("case", e))
                    elif self.at_id("default"):
                        self.next()
                        self.expect(":")
                        stmts.append(("default",))
                    else:
                        stmts.append(self.parse_stmt())
                self.expect("}")
                return ("switch", d, stmts)
            if t.text == "goto":
                self.next()
                nm = self.next()
                if nm.kind != "id":
                    raise ParseError("goto label expected")
                self.expect(";")
                return ("goto", nm.text)
            if t.text == "try":
                self.next()
                body = self.parse_stmt()
                catches = []
                while self.at_id("catch"):
                    self.next()
                    self.expect("(")
                    depth = 1
                    while depth:
                        tk = self.next()
                        if tk.kind == "eof":
                            raise ParseError("catch params")
                        if tk.text == "(":
                            depth += 1
                        elif tk.text == ")":
                            depth -= 1
                    catches.append(self.parse_stmt())
                if not catches:
                    raise ParseError("try without catch")
                return ("try", body, catches)
            if t.text == "__try":
                self.next()
                body = self.parse_stmt()
                if self.at_id("__finally"):
                    self.next()
                    fin = self.parse_stmt()
                    return ("seh_finally", body, fin)
                if self.at_id("__except"):
                    self.next()
                    self.expect("(")
                    filt = self.parse_expr()
                    self.expect(")")
                    handler = self.parse_stmt()
                    return ("seh_except", body, filt, handler)
                raise ParseError("__try without __finally/__except")
            if t.text == "using":
                # using-directive/declaration: no-op for the model (names
                # are already resolved to their last component)
                while not self.at(";"):
                    if self.peek().kind == "eof":
                        raise ParseError("using statement")
                    self.next()
                self.next()
                return ("block", [])
            if t.text in ("case", "default", "throw"):
                raise ParseError("unsupported statement %s" % t.text)
            # label: IDENT ':' (but not '::')
            if self.peek(1).text == ":" and self.peek(2).text != ":":
                name = self.next().text
                self.next()
                return ("label", name)
        # declaration or expression statement: try declaration first
        save = self.i
        try:
            decl = self.try_parse_decl()
            if decl is not None:
                return decl
        except ParseError:
            self.i = save
        e = self.parse_expr()
        self.expect(";")
        return ("expr", e)

    def try_parse_decl(self):
        """Parse a local declaration statement; None if not a declaration."""
        save = self.i
        # must start with a type-ish token
        t = self.peek()
        starts = t.kind == "id" and (t.text in (
            "const", "volatile", "unsigned", "signed", "long", "short",
            "int", "char", "float", "double", "bool", "void", "struct",
            "static", "enum") or False)
        if not starts and not (t.kind == "id" and t.text in self._structs) \
                and not (t.kind == "id" and t.text in TYPEDEFS) \
                and not (t.kind == "id" and self.peek(1).text == "::"):
            return None
        if self.at_id("static"):
            self.next()
        if self.at_id("auto"):
            # single-declarator auto with a mandatory initializer; the
            # emitter infers the type from the initializer expression
            self.next()
            nt = self.next()
            if nt.kind != "id":
                self.i = save
                return None
            nm = nt.text
            init = None
            if self.at("="):
                self.next()
                init = self.parse_assign()
            elif self.at("("):
                args, _ = self.parse_args()
                init = ("ctorinit", args)
            else:
                self.i = save
                return None
            if self.at(","):
                self.i = save
                return None
            self.expect(";")
            return ("decl", [(nm, ("auto",), init)])
        ty, nm = self.parse_type(self._structs)
        if nm is None:
            self.i = save
            return None
        # `Type name(...)` inside a body is either a function
        # declaration (no computation-trace effect) or a ctor-
        # initialized local. For struct types, take the ctorinit
        # reading and let the item loop parse it: the emitter
        # validates it (the named ctor must exist and the arguments
        # must be value expressions -- a bare type name is not one),
        # so a misread function declaration still fails instead of
        # generating wrong code. Empty parens and all-type arguments
        # stay declarations.
        if self.at("(") and ty[0] != "struct":
            self.i = save
            return None
        if self.at("("):
            save2 = self.i
            args, _ = self.parse_args()

            def type_like(a):
                return a[0] == "ident" and (a[1] in self._structs
                                            or a[1] in PRIMS)
            if not args or all(type_like(a) for a in args):
                self.i = save
                return None
            self.i = save2
        items = []
        while True:
            init = None
            if self.at("="):
                self.next()
                if self.at("{"):
                    init = self.parse_init_list()
                else:
                    init = self.parse_assign()
            elif self.at("("):
                # constructor-style init Type name(args)
                args, _ = self.parse_args()
                init = ("ctorinit", args)
            items.append((nm, ty, init))
            if self.eat(","):
                ty2, nm = self.parse_type_tail(ty)
                if nm is None:
                    raise ParseError("decl list name")
                ty = ty2
                continue
            break
        self.expect(";")
        return ("decl", items)

    def parse_type_tail(self, base):
        t = base
        while True:
            if self.at("*"):
                self.next()
                t = ("ptr", t)
            elif self.at("&"):
                self.next()
                t = ("ref", t)
            else:
                break
        nm = None
        if self.peek().kind == "id":
            nm = self.next().text
        while self.at("["):
            self.next()
            n = None
            if not self.at("]"):
                n = self._array_bound()
            self.expect("]")
            t = ("array", t, n)
        return t, nm

    _structs = {}


def parse_body(src, structs):
    """Parse a function body (text including braces) into stmt list."""
    p = Parser(lex(src))
    p._structs = structs
    p.expect("{")
    body = []
    while not p.at("}"):
        body.append(p.parse_stmt())
    p.expect("}")
    if p.peek().kind != "eof":
        raise ParseError("trailing tokens in body")
    return body
