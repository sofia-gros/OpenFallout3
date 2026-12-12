#!/usr/bin/env python3
"""Synthesize dbghelp-style undecorated declarations from MSVC x86
mangled names, for the subset of the mangling grammar that appears in
the f3_decomp staging units (free functions and simple members over
primitive / pointer / reference / named struct-class-union-enum types,
with name and type back-references).

This replaces the PC-built undname2.exe (dbghelp UnDecorateSymbolName)
for CI-side production: gendriver.py consumes the text to emit typed
driver wrappers, and mkstubs2.py's resolver consumes it for callee
stack-byte counts.  Symbols outside the supported grammar yield no
output line (the production cascades fall through to the canon-source
declaration pass, exactly as they do for a missing undname entry).

Output text follows UnDecorateSymbolName conventions:
  int __cdecl f3m_00464e20::FUN_00464e20(struct Ns::Entry const *, ...)
i.e. the const qualifier of a pointee is printed after the pointee
type ("float const *"), scopes outermost-first.

Usage:
  demangle_synth.py names.txt > undname.tsv     (names: one per line)
  demangle_synth.py --check name1 name2 ...     (print demangled text)
"""
import sys

PRIM = {
    "X": "void", "D": "char", "C": "signed char", "E": "unsigned char",
    "F": "short", "G": "unsigned short", "H": "int", "I": "unsigned int",
    "J": "long", "K": "unsigned long", "M": "float", "N": "double",
    "O": "long double",
}
PRIM2 = {
    "_N": "bool", "_J": "__int64", "_K": "unsigned __int64",
    "_W": "wchar_t",
}
CONV = {
    "A": "__cdecl", "B": "__cdecl", "C": "__pascal", "D": "__pascal",
    "E": "__thiscall", "F": "__thiscall", "G": "__stdcall",
    "H": "__stdcall", "I": "__fastcall", "J": "__fastcall",
    "K": "__vectorcall", "M": "__clrcall",
}
CV = {"A": "", "B": " const", "C": " volatile", "D": " const volatile"}
PTR_OWN_CV = {"P": "", "Q": " const", "R": " volatile",
              "S": " const volatile"}


class Fail(Exception):
    pass


class Demangler:
    def __init__(self, text):
        self.s = text
        self.i = 0
        self.names = []        # identifier back-reference table
        self.types = []        # non-primitive argument-type table (ASTs)
        self.used_type_backref = False

    # ---------- low level ----------
    def peek(self):
        return self.s[self.i] if self.i < len(self.s) else ""

    def take(self):
        c = self.peek()
        self.i += 1
        return c

    def expect(self, c):
        if self.take() != c:
            raise Fail("expected %r at %d in %s" % (c, self.i, self.s))

    # ---------- names ----------
    def _register(self, ident):
        if ident not in self.names:
            self.names.append(ident)
        return ident

    def parse_component(self):
        """One qualified-name component: identifier or back-reference.
        Returns the identifier text.  Assumes the caller handles the
        '@' separators (see parse_qname)."""
        c = self.peek()
        if c.isdigit():
            self.take()
            idx = int(c)
            if idx >= len(self.names):
                raise Fail("name backref out of range")
            return self.names[idx]
        if c == "?":
            raise Fail("template/special name component unsupported")
        start = self.i
        while self.i < len(self.s) and self.s[self.i] != "@":
            self.i += 1
        ident = self.s[start:self.i]
        if not ident:
            raise Fail("empty component")
        return self._register(ident)

    def parse_qname(self):
        """Qualified name after the leading '?' or after U/V/T/W.
        Components are written innermost-first.  Identifier components
        are followed by '@'; digit back-reference components follow
        each other with no separator.  The name ends with a final '@'
        (after an identifier it appears as a second '@', i.e. an empty
        component).  Returns components outermost-first."""
        comps = []
        while True:
            c = self.peek()
            if c == "@":
                self.take()
                break
            if c == "":
                raise Fail("eof in qname")
            digit = c.isdigit()
            comps.append(self.parse_component())
            if digit:
                if self.peek() == "@":
                    self.take()
                    break
                # another digit component follows directly
            else:
                self.expect("@")
                if self.peek() == "@":
                    self.take()
                    break
        comps.reverse()
        return comps

    # ---------- types ----------
    # AST: ("prim", text) ("named", kw, qname) ("ptr", own_cv, pointee_cv, inner)
    #      ("ref", cv, inner) ("funcptr", conv, ret, [args]) ("arr", inner)
    def parse_type(self, in_args=False):
        c = self.peek()
        if c.isdigit():
            self.take()
            self.used_type_backref = True
            idx = int(c)
            if idx >= len(self.types):
                raise Fail("type backref out of range")
            return self.types[idx]
        if c == "_":
            two = self.s[self.i:self.i + 2]
            if two in PRIM2:
                self.i += 2
                return ("prim", PRIM2[two])
            raise Fail("unknown _ type %r" % two)
        if c in PRIM:
            self.take()
            return ("prim", PRIM[c])
        if c in "PQRS":
            self.take()
            own_cv = PTR_OWN_CV[c]
            if self.peek() == "6":  # function pointer
                self.take()
                conv = CONV.get(self.take())
                if conv is None:
                    raise Fail("funcptr conv")
                ret = self.parse_type()
                args = self.parse_args()
                return ("funcptr", conv, ret, args)
            if self.peek() == "8":
                raise Fail("member function pointer unsupported")
            pointee_cv = CV.get(self.take())
            if pointee_cv is None:
                raise Fail("pointer cv")
            inner = self.parse_type()
            ast = ("ptr", own_cv, pointee_cv, inner)
            if in_args:
                self.types.append(ast)
            return ast
        if c == "A":  # lvalue reference: A + cv + type
            self.take()
            cv = CV.get(self.take())
            if cv is None:
                raise Fail("ref cv")
            inner = self.parse_type()
            ast = ("ref", cv, inner)
            if in_args:
                self.types.append(ast)
            return ast
        if c in "UVT":
            self.take()
            kw = {"U": "struct", "V": "class", "T": "union"}[c]
            qn = self.parse_qname()
            ast = ("named", kw, qn)
            if in_args:
                self.types.append(ast)
            return ast
        if c == "W":  # enum: W + underlying digit + qname
            self.take()
            self.take()
            qn = self.parse_qname()
            ast = ("named", "enum", qn)
            if in_args:
                self.types.append(ast)
            return ast
        if c == "Y":  # array in type position: Y dims... (rare in args)
            raise Fail("array type unsupported")
        raise Fail("unknown type code %r at %d" % (c, self.i))

    def parse_args(self):
        """Argument type list up to and including the terminator.
        '@' terminates a fixed list; 'Z' alone means varargs end;
        'X' alone means void."""
        args = []
        if self.peek() == "X":
            self.take()
            self.expect("Z")
            return args
        while True:
            c = self.peek()
            if c == "@":
                self.take()
                break
            if c == "Z":
                self.take()
                return args
            if c == "":
                raise Fail("eof in args")
            args.append(self.parse_type(in_args=True))
        # optional throw specification, then final Z
        while self.i < len(self.s) and self.s[self.i] != "Z":
            self.i += 1
        self.expect("Z")
        return args

    # ---------- printing ----------
    def tstr(self, ast):
        kind = ast[0]
        if kind == "prim":
            return ast[1]
        if kind == "named":
            return "%s %s" % (ast[1], "::".join(ast[2]))
        if kind == "ptr":
            _, own_cv, pointee_cv, inner = ast
            return self.tstr(inner) + pointee_cv + " *" + own_cv
        if kind == "ref":
            _, cv, inner = ast
            return self.tstr(inner) + cv + " &"
        if kind == "funcptr":
            _, conv, ret, args = ast
            return "%s (%s *)(%s)" % (
                self.tstr(ret), conv,
                ",".join(self.tstr(a) for a in args))
        raise Fail("print %r" % (ast,))

    # ---------- entry ----------
    def demangle_function(self):
        if self.take() != "?":
            raise Fail("no leading ?")
        qn = self.parse_qname()
        if not qn:
            raise Fail("empty name")
        name = qn[-1]
        scopes = qn[:-1]
        c = self.peek()
        if c == "Y":  # global function: Y + conv + ret + args
            self.take()
            conv = CONV.get(self.take())
            if conv is None:
                raise Fail("conv")
            ret = self.parse_type()
            args = self.parse_args()
            qname = "::".join(scopes + [name])
            return "%s %s %s(%s)" % (
                self.tstr(ret), conv, qname,
                ",".join(self.tstr(a) for a in args))
        # Member functions: the first letter is the function-class
        # code (near-model letters; far variants share the layout):
        #   instance (incl. virtual): A-D private, I-L protected,
        #     Q-T public  -> this-cv char, conv char, ret, args
        #   static: G/H private, O/P protected, W/X public
        #     -> conv char, ret, args
        #   thunk rows (E/F, M/N, U/V) carry an adjustment payload and
        #   are unsupported.  Constructors/destructors never reach
        #   here: their names start with '?' and parse_qname rejects
        #   them.
        first = self.take()
        if first in "ABCDIJKLQRST":
            if CV.get(self.take()) is None:
                raise Fail("this cv")
            conv = CONV.get(self.take())
            if conv is None:
                raise Fail("member conv")
            if self.peek() == "@":
                raise Fail("ctor/dtor form unsupported")
            ret = self.parse_type()
            args = self.parse_args()
            qname = "::".join(qn)
            return "%s %s %s(%s)" % (self.tstr(ret), conv, qname,
                                     ",".join(self.tstr(a)
                                              for a in args))
        if first in "GOPWHX":
            conv = CONV.get(self.take())
            if conv is None:
                raise Fail("static conv")
            ret = self.parse_type()
            args = self.parse_args()
            qname = "::".join(qn)
            return "%s %s %s(%s)" % (self.tstr(ret), conv, qname,
                                     ",".join(self.tstr(a)
                                              for a in args))
        raise Fail("unsupported function class %r" % first)


def demangle(sym):
    d = Demangler(sym)
    text = d.demangle_function()
    if d.i != len(sym):
        raise Fail("trailing garbage at %d" % d.i)
    return text, d.used_type_backref


def main():
    args = sys.argv[1:]
    no_backref = False
    if args and args[0] == "--no-type-backref":
        # Conservative mode for the mkstubs2 cascade: emit only
        # symbols whose demangling used no type back-reference (the
        # same trust rule the production cascade applies to
        # demangle2).  Back-referenced symbols fall through to the
        # canon-source declaration pass instead.
        no_backref = True
        args = args[1:]
    if args and args[0] == "--check":
        for sym in args[1:]:
            try:
                text, ubr = demangle(sym)
                print("%s\t%s\tbackref=%s" % (sym, text, ubr))
            except Fail as e:
                print("%s\tFAIL %s" % (sym, e))
        return
    names = []
    for path in args:
        for line in open(path, encoding="utf-8", errors="replace"):
            line = line.strip()
            if line:
                names.append(line)
    if not args:
        for line in sys.stdin:
            line = line.strip()
            if line:
                names.append(line)
    out = sys.stdout
    for sym in names:
        if not sym.startswith("?"):
            continue
        try:
            text, ubr = demangle(sym)
        except Fail:
            continue
        if no_backref and ubr:
            continue
        out.write("%s\t%s\n" % (sym, text))


if __name__ == "__main__":
    main()
