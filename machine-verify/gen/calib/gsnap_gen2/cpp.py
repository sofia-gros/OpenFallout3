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


# ---------------------------------------------------------------- parser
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
        if self.at("(") and self.peek(1).text in ("*", "&"):
            save = self.i
            self.next()
            stars = 0
            while self.at("*") or self.at("&"):
                self.next()
                stars += 1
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
                            ntok = self.next()
                            if ntok.kind != "num":
                                raise ParseError("array size not constant")
                            n = int(ntok.text, 0)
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
                ntok = self.next()
                if ntok.kind != "num":
                    raise ParseError("array size not constant")
                n = int(ntok.text, 0)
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
            raise ParseError("sizeof unsupported")
        # C-style cast: '(' type ')'
        if t.text == "(" :
            save = self.i
            try:
                self.next()
                ty, nm = self.parse_type({})
                if nm is not None:
                    raise ParseError("cast with name")
                self.expect(")")
                e = self.parse_unary()
                return ("cast", ty, e)
            except ParseError:
                self.i = save
        return self.parse_postfix()

    def parse_postfix(self):
        e = self.parse_primary()
        while True:
            if self.at("("):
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

    def parse_primary(self):
        t = self.next()
        if t.kind == "num":
            return ("num", t.text)
        if t.kind == "str":
            return ("str", t.text)
        if t.kind == "chr":
            return ("chr", t.text)
        if t.text == "(":
            e = self.parse_expr()
            self.expect(")")
            return e
        if t.kind == "id":
            if t.text in ("true", "false"):
                return ("bool", t.text == "true")
            if t.text == "this":
                return ("this",)
            if t.text == "nullptr" or t.text == "NULL":
                return ("null",)
            # scoped name a::b::c
            name = t.text
            while self.at("::"):
                self.next()
                nt = self.next()
                if nt.kind != "id":
                    raise ParseError("scoped name part")
                name = nt.text  # keep last component (namespace-local)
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
            if t.text in ("switch", "goto", "case", "default", "try", "throw"):
                raise ParseError("unsupported statement %s" % t.text)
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
            "const", "unsigned", "signed", "long", "short", "int", "char",
            "float", "double", "bool", "struct", "static") or False)
        if not starts and not (t.kind == "id" and t.text in self._structs) \
                and not (t.kind == "id" and self.peek(1).text == "::"):
            return None
        if self.at_id("static"):
            self.next()
        ty, nm = self.parse_type(self._structs)
        if nm is None:
            self.i = save
            return None
        # function declaration inside body -> not a local var
        if self.at("("):
            self.i = save
            return None
        items = []
        while True:
            init = None
            if self.at("="):
                self.next()
                if self.at("{"):
                    raise ParseError("brace init unsupported")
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
                ntok = self.next()
                n = int(ntok.text, 0)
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
