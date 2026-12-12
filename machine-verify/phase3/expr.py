#!/usr/bin/env python3
"""Arithmetic expression trees and type/width conversion chains.

Expression grammar (C-like subset shared by canon traces and Rust):
precedence climbing over || && | ^ & ==/!= rel shift add mul, unary,
postfix calls / indexing / field access, C casts `(type) x`, Rust `x as T`.

Canonical form: commutative ops (+ * & | ^ == !=) are flattened and their
children sorted, so operand order does not matter there; all other ops
keep order.  Leaves are name-independent: plain identifiers collapse to
('var',), numeric literals keep their engine.norm_num key, calls keep a
lowercased name key ('?' for opaque FUN_/DAT_ names).
"""
import re
import sys
import os
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import engine  # noqa: E402

# ------------------------------------------------------------------ types

WIDTH_CLASS = {
    "float": "f32", "double": "f64",
    "char": "i8", "signed char": "i8", "unsigned char": "u8",
    "short": "i16", "unsigned short": "u16", "short int": "i16",
    "int": "i32", "unsigned": "u32", "unsigned int": "u32",
    "long": "i32", "unsigned long": "u32",          # MSVC 32-bit: long=4B
    "long long": "i64", "unsigned long long": "u64",
    "__int64": "i64", "int64_t": "i64", "int32_t": "i32",
    "int16_t": "i16", "int8_t": "i8", "uint64_t": "u64",
    "uint32_t": "u32", "uint16_t": "u16", "uint8_t": "u8",
    "size_t": "u32", "bool": "bool",
    "f32": "f32", "f64": "f64",
    "i8": "i8", "i16": "i16", "i32": "i32", "i64": "i64", "i128": "i128",
    "u8": "u8", "u16": "u16", "u32": "u32", "u64": "u64", "u128": "u128",
    "isize": "i32", "usize": "u32",
}
CAST_TYPES = sorted(WIDTH_CLASS, key=len, reverse=True)
CAST_RE = re.compile(r"\(\s*(" + "|".join(re.escape(t) for t in CAST_TYPES) +
                     r")\s*\*?\s*\)")
DECL_RE = re.compile(
    r"^(?:ASN|VAR)\s+(?:static\s+|const\s+|unsigned\s+)?"
    r"(float|double|int|long long|long|short|char|__int64)\b")

# ------------------------------------------------------------------ lexer

TOK_RE = re.compile(r"""
    (?P<num>0x[0-9a-fA-F_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?)
  | (?P<str>"(?:\\.|[^"\\])*"|'(?:\\.|[^\\'])')
  | (?P<ident>[A-Za-z_][A-Za-z0-9_]*)
  | (?P<op><<|>>|<=|>=|==|!=|&&|\|\||\+=|-=|\*=|/=|%=|->|::|\+\+|--|[-+*/%<>&|^!~?:.,()\[\]=])
  | (?P<ws>\s+)
  | (?P<other>.)
""", re.VERBOSE)


def lex(text):
    out = []
    for m in TOK_RE.finditer(text):
        kind = m.lastgroup
        if kind == "ws":
            continue
        out.append((kind, m.group(0)))
    return out


OPAQUE_RE = re.compile(r"(fun|dat|unk|sub|loc|off)_[0-9a-fx]+$")


def _leaf_name(name):
    n = name.lower()
    if OPAQUE_RE.match(n):
        return "?"
    return n


class ParseError(Exception):
    pass


class ExprParser:
    def __init__(self, toks):
        self.t = toks
        self.i = 0

    def peek(self, k=0):
        j = self.i + k
        return self.t[j] if j < len(self.t) else (None, "")

    def next(self):
        tok = self.peek()
        self.i += 1
        return tok

    def expect_op(self, op):
        k, v = self.next()
        if v != op:
            raise ParseError(f"expected {op}, got {v}")

    # precedence levels, low -> high
    LEVELS = [
        ("||",),
        ("&&",),
        ("|",),
        ("^",),
        ("&",),
        ("==", "!="),
        ("<", "<=", ">", ">="),
        ("<<", ">>"),
        ("+", "-"),
        ("*", "/", "%"),
    ]

    def parse(self):
        node = self.parse_level(0)
        if self.peek()[1] == "?":
            # ternary `cond ? a : b` (postfix `?` is eaten in parse_postfix
            # only when no top-level ':' follows; see _is_ternary_ahead)
            self.next()
            a = self.parse_level(0)
            self.expect_op(":")
            b = self.parse_level(0)
            node = ("cond3", node, a, b)
        return node

    def _is_ternary_ahead(self):
        """At a '?' token: True if a top-level ':' follows before a
        statement boundary (then it is a C ternary, not Rust postfix ?)."""
        nest = 0
        j = self.i + 1
        while j < len(self.t):
            v = self.t[j][1]
            if v in ("(", "[", "{"):
                nest += 1
            elif v in (")", "]", "}"):
                if nest == 0:
                    return False
                nest -= 1
            elif nest == 0 and v == ":":
                return True
            elif nest == 0 and v in (";", ","):
                return False
            j += 1
        return False

    def parse_level(self, lvl):
        if lvl >= len(self.LEVELS):
            return self.parse_unary()
        node = self.parse_level(lvl + 1)
        while True:
            k, v = self.peek()
            if k == "op" and v in self.LEVELS[lvl]:
                self.next()
                rhs = self.parse_level(lvl + 1)
                node = ("op", v, node, rhs)
            elif lvl == 0 and v == "as" and k == "ident":
                # Rust `expr as Type` (lowest precedence)
                self.next()
                tk, tv = self.next()
                if tk != "ident":
                    raise ParseError("as without type")
                cls = WIDTH_CLASS.get(tv, tv)
                node = ("cast", cls, node)
            else:
                return node

    def parse_unary(self):
        k, v = self.peek()
        if k == "op" and v in ("-", "!", "~", "&", "*", "+", "++", "--"):
            self.next()
            child = self.parse_unary()
            return ("un", v, child)
        # C cast: '(' TYPE ')' unary  /  '(' TYPE '*' ')'
        if k == "op" and v == "(":
            save = self.i
            j = self.i + 1
            words = []
            while j < len(self.t) and self.t[j][0] == "ident":
                words.append(self.t[j][1])
                j += 1
            star = False
            if j < len(self.t) and self.t[j][1] == "*":
                star = True
                j += 1
            if j < len(self.t) and self.t[j][1] == ")" and words:
                tname = " ".join(words)
                if tname in WIDTH_CLASS and not star:
                    self.i = j + 1
                    child = self.parse_unary()
                    return ("cast", WIDTH_CLASS[tname], child)
            self.i = save
        return self.parse_postfix()

    def parse_postfix(self):
        node = self.parse_primary()
        while True:
            k, v = self.peek()
            if v == "(":
                self.next()
                args = []
                if self.peek()[1] != ")":
                    while True:
                        args.append(self.parse_level(0))
                        if self.peek()[1] == ",":
                            self.next()
                            continue
                        break
                self.expect_op(")")
                if node[0] == "name":
                    node = ("call", node[1], tuple(args))
                else:
                    node = ("callx", node, tuple(args))
                continue
            if v == "[":
                self.next()
                idx = self.parse_level(0)
                self.expect_op("]")
                node = ("idx", node, idx)
                continue
            if v in (".", "->", "::"):
                self.next()
                k2, name = self.next()
                if k2 != "ident":
                    raise ParseError("member without name")
                if self.peek()[1] == "(":
                    continue  # method call: handled by '(' branch next loop
                node = ("field", node, name.lower())
                continue
            if v in ("++", "--"):
                self.next()
                node = ("un", "post" + v, node)
                continue
            if v == "?" and not self._is_ternary_ahead():
                self.next()
                node = ("un", "?", node)
                continue
            return node

    def parse_primary(self):
        k, v = self.next()
        if k == "num":
            key = engine.norm_num(v)
            return ("num", key if key else ("i", 0))
        if k == "str":
            return ("str",)
        if k == "ident":
            return ("name", _leaf_name(v))
        if v == "(":
            node = self.parse_level(0)
            self.expect_op(")")
            return node
        raise ParseError(f"unexpected token {v!r}")


def parse_expr(text):
    """Parse an expression string; returns canonical tree or None."""
    if not text or not text.strip():
        return None
    toks = lex(text)
    if not toks:
        return None
    p = ExprParser(toks)
    try:
        node = p.parse()
    except (ParseError, IndexError, RecursionError):
        return None
    return canonical(node)


COMMUTATIVE = {"+", "*", "&", "|", "^", "==", "!="}


def canonical(node):
    if node[0] == "op":
        op = node[1]
        kids = [canonical(node[2]), canonical(node[3])]
        if op in COMMUTATIVE:
            flat = []
            for c in kids:
                if c[0] == "op" and c[1] == op:
                    flat.extend(c[2:])
                else:
                    flat.append(c)
            flat.sort(key=repr)
            return ("op", op, *flat)
        return ("op", op, *kids)
    if node[0] == "cond3":
        return ("cond3", canonical(node[1]), canonical(node[2]),
                canonical(node[3]))
    if node[0] == "call":
        return ("call", node[1], tuple(canonical(a) for a in node[2]))
    if node[0] == "callx":
        return ("callx", canonical(node[1]),
                tuple(canonical(a) for a in node[2]))
    if node[0] == "cast":
        return ("cast", node[1], canonical(node[2]))
    if node[0] == "un":
        return ("un", node[1], canonical(node[2]))
    if node[0] == "idx":
        return ("idx", canonical(node[1]), canonical(node[2]))
    if node[0] == "field":
        return ("field", canonical(node[1]), node[2])
    if node[0] == "name":
        return ("var",)
    return node


def tree_features(tree):
    """(operator Counter, num-leaf Counter, call-name Counter, n_ops)."""
    ops, nums, calls = Counter(), Counter(), Counter()

    def rec(nd):
        if nd[0] == "op":
            ops[nd[1]] += 1
            for c in nd[2:]:
                rec(c)
        elif nd[0] == "num":
            nums[nd[1]] += 1
        elif nd[0] == "call":
            calls[nd[1]] += 1
            for a in nd[2]:
                rec(a)
        elif nd[0] in ("cast", "un"):
            if nd[0] == "cast":
                ops["cast:" + str(nd[1])] += 1
            rec(nd[2])
        elif nd[0] == "cond3":
            ops["?:"] += 1
            rec(nd[1])
            rec(nd[2])
            rec(nd[3])
        elif nd[0] == "callx":
            rec(nd[1])
            for a in nd[2]:
                rec(a)
        elif nd[0] == "idx":
            rec(nd[1])
            rec(nd[2])
        elif nd[0] == "field":
            rec(nd[1])

    rec(tree)
    return ops, nums, calls, sum(ops.values())


REVERSE_WIDTH = {}
for _k, _v in WIDTH_CLASS.items():
    REVERSE_WIDTH.setdefault(_v, _k)


def tree_to_text(node):
    """Serialize a canonical expression tree back to parseable text
    (fully parenthesized; identifiers collapse to 'x')."""
    k = node[0]
    if k == "op":
        return "(" + f" {node[1]} ".join(tree_to_text(c)
                                         for c in node[2:]) + ")"
    if k == "num":
        key = node[1]
        if key and key[0] == "f":
            return repr(key[1])
        if key and key[0] == "i":
            return str(key[1])
        return "0"
    if k == "var":
        return "x"
    if k == "str":
        return '""'
    if k == "call":
        name = node[1] if node[1] != "?" else "FUN_00000000"
        return name + "(" + ", ".join(tree_to_text(a)
                                      for a in node[2]) + ")"
    if k == "callx":
        return tree_to_text(node[1]) + "(" + \
            ", ".join(tree_to_text(a) for a in node[2]) + ")"
    if k == "cast":
        return f"({REVERSE_WIDTH.get(node[1], 'int')}) " + \
            tree_to_text(node[2])
    if k == "un":
        if node[1].startswith("post"):
            return tree_to_text(node[2]) + node[1][4:]
        if node[1] == "?":
            return tree_to_text(node[2]) + "?"
        return node[1] + " " + tree_to_text(node[2])
    if k == "idx":
        return tree_to_text(node[1]) + "[" + tree_to_text(node[2]) + "]"
    if k == "field":
        return tree_to_text(node[1]) + "." + node[2]
    if k == "cond3":
        return "(" + tree_to_text(node[1]) + " ? " + \
            tree_to_text(node[2]) + " : " + tree_to_text(node[3]) + ")"
    return "x"


# ------------------------------------------------------- extraction: canon

def canon_rhs(stmt):
    """RHS expression text of a canon ASN/RET/VAR statement, or None."""
    m = re.match(r"(ASN|VAR|RET)\b\s*(.*)$", stmt, re.S)
    if not m:
        return None
    tag, rest = m.group(1), m.group(2)
    if tag == "RET":
        rest = rest.strip()
        return rest or None
    # prefix ++/-- : `++index`
    mm = re.match(r"(\+\+|--)\s*([A-Za-z_][\w.>-]*)\s*$", rest)
    if mm:
        op = "+" if mm.group(1) == "++" else "-"
        return f"{mm.group(2)} {op} 1"
    # compound assignment
    mm = re.search(r"([+\-*/%])=(?!=)", rest)
    if mm:
        lhs = rest[:mm.start()].strip()
        rhs = rest[mm.end():].strip()
        return f"{lhs} {mm.group(1)} ({rhs})"
    # plain assignment: first '=' not part of ==, <=, >=, !=
    mm = re.search(r"(?<![<>=!])=(?!=)", rest)
    if mm:
        return rest[mm.end():].strip() or None
    return None


def canon_exprs(nodes):
    """All arithmetic-bearing expression trees of a canon tree, in order."""
    out = []

    def rec(ns):
        for nd in ns:
            if nd[0] == "leaf":
                if nd[1] in ("asn", "ret"):
                    rhs = canon_rhs(nd[2])
                    if rhs:
                        t = parse_expr(rhs)
                        if t is not None:
                            out.append(t)
            elif nd[0] == "seq":
                rec(nd[1])
            elif nd[0] == "if":
                for _, b in nd[1]:
                    rec(b)
                rec(nd[2])
            elif nd[0] == "loop":
                rec(nd[3])
            elif nd[0] == "switch":
                for _, b in nd[2]:
                    rec(b)

    rec(nodes)
    return out


# ------------------------------------------------------- extraction: rust

def rust_rhs(text):
    """RHS of a Rust leaf statement (let / assignment), or expr for return."""
    s = text.strip()
    m = re.match(r"return\b(.*)$", s, re.S)
    if m:
        return m.group(1).strip() or None
    mm = re.search(r"([+\-*/%])=(?!=)", s)
    if mm and not s.startswith("let"):
        lhs = s[:mm.start()].strip()
        rhs = s[mm.end():].strip()
        return f"{lhs} {mm.group(1)} ({rhs})"
    mm = re.search(r"(?<![<>=!])=(?!=)", s)
    if mm:
        return s[mm.end():].strip() or None
    return None


def rust_exprs(nodes):
    out = []

    def rec(ns):
        for nd in ns:
            if nd[0] == "leaf":
                if nd[1] in ("asn", "ret"):
                    rhs = rust_rhs(nd[2])
                    if rhs:
                        t = parse_expr(rhs)
                        if t is not None:
                            out.append(t)
            elif nd[0] == "seq":
                rec(nd[1])
            elif nd[0] == "if":
                for _, b in nd[1]:
                    rec(b)
                rec(nd[2])
            elif nd[0] == "loop":
                rec(nd[3])
            elif nd[0] == "switch":
                for _, b in nd[2]:
                    rec(b)

    rec(nodes)
    return out

# ------------------------------------------------------- conversion chains

def canon_conversions(trace):
    """Ordered width-class conversion events (explicit casts) of a trace."""
    out = []
    for stmt in (trace or "").split(" ; "):
        for m in CAST_RE.finditer(stmt):
            cls = WIDTH_CLASS.get(m.group(1))
            if cls:
                out.append(cls)
        for m in re.finditer(r"\b(float|double)\s*\(", stmt):
            out.append(WIDTH_CLASS[m.group(1)])
    return out


RUST_CAST_RE = re.compile(
    r"\bas\s+(f32|f64|i8|i16|i32|i64|i128|u8|u16|u32|u64|u128|isize|usize)\b")


def rust_conversions(fn_text):
    clean = engine.strip_rust(fn_text)
    out = []
    for m in RUST_CAST_RE.finditer(clean):
        out.append(WIDTH_CLASS[m.group(1)])
    for m in re.finditer(r"\b(f32|f64)::from\s*\(", clean):
        out.append(WIDTH_CLASS[m.group(1)])
    return out
