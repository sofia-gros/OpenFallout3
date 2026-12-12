#!/usr/bin/env python3
"""gen8 adapter: clang(libclang) front-end -> gen2 cpp.py tuple AST.

Built on the gen6 spike adapter with the thin rules from the spike's
failure classification:
  - COMPOUND_ASSIGNMENT_OPERATOR -> ("assign", op, lhs, rhs)
  - UNEXPOSED_EXPR generalization: constructor-referenced wrappers become
    ctor calls; wrappers with exactly one expression child are unwrapped
  - TYPE_REF children are filtered out of cast paths; a bare TYPE_REF in
    expression position becomes ("ident", type-name) (cpp.py's treatment
    of type names in functional casts)
  - DECL_STMT skips declaration-only children (using directives,
    typedefs, local type declarations)
  - sizeof with no children falls back to token inspection
delete expressions and function types still fail with distinct reasons:
they are semantic-model decisions, not adapter rules.
"""
import json, os, re, sys, glob as _glob

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import cpp as cppmod  # noqa: E402

from clang import cindex as C  # noqa: E402
for _cand in _glob.glob(os.path.join(
        os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
        "venv", "lib", "python3*", "site-packages", "clang", "native",
        "libclang.so")) + _glob.glob(os.path.join(
        os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
        "venv", "Lib", "site-packages", "clang", "native",
        "libclang.dll")):
    if os.path.exists(_cand):
        C.Config.set_library_file(_cand)
        break

BASE = "A:/Project/openfo3-gen8"
DECOMP = os.path.join(BASE, "f3_decomp")
HEADERS = os.path.join(BASE, "machine-verify/gen8/headers")


def parse_args(unit_path):
    return ["-x", "c++", "--target=i686-pc-windows-msvc", "-fms-extensions",
            "-fms-compatibility", "-fms-compatibility-version=14.0",
            "-fdelayed-template-parsing", "-w",
            "-I", HEADERS, "-I", os.path.join(DECOMP, "include"),
            "-I", os.path.join(DECOMP, "include", "havok"),
            "-I", os.path.dirname(unit_path)]


PRIM = {C.TypeKind.VOID: "void", C.TypeKind.BOOL: "bool",
        C.TypeKind.CHAR_S: "char", C.TypeKind.CHAR_U: "unsigned char",
        C.TypeKind.UCHAR: "unsigned char", C.TypeKind.SCHAR: "char",
        C.TypeKind.SHORT: "short", C.TypeKind.USHORT: "unsigned short",
        C.TypeKind.INT: "int", C.TypeKind.UINT: "unsigned int",
        C.TypeKind.LONG: "long", C.TypeKind.ULONG: "unsigned long",
        C.TypeKind.LONGLONG: "long long", C.TypeKind.ULONGLONG: "unsigned long long",
        C.TypeKind.FLOAT: "float", C.TypeKind.DOUBLE: "double",
        C.TypeKind.WCHAR: "wchar_t", C.TypeKind.ENUM: "int",
        C.TypeKind.NULLPTR: "int", C.TypeKind.CHAR16: "short",
        C.TypeKind.CHAR32: "int"}


class Fail(Exception):
    def __init__(self, reason):
        self.reason = reason


def conv_type(t, depth=0):
    if depth > 12:
        raise Fail("type too deep")
    k = t.kind
    if k in PRIM:
        return ("prim", PRIM[k])
    if k == C.TypeKind.POINTER:
        return ("ptr", conv_type(t.get_pointee(), depth + 1))
    if k == C.TypeKind.LVALUEREFERENCE or k == C.TypeKind.RVALUEREFERENCE:
        return ("ref", conv_type(t.get_pointee(), depth + 1))
    if k == C.TypeKind.CONSTANTARRAY:
        return ("array", conv_type(t.element_type, depth + 1), t.element_count)
    if k == C.TypeKind.INCOMPLETEARRAY:
        return ("array", conv_type(t.element_type, depth + 1), None)
    if k == C.TypeKind.RECORD:
        d = t.get_declaration()
        name = d.spelling.split("::")[-1] if d else ""
        if not name:
            raise Fail("anonymous record type")
        return ("struct", name)
    if k == C.TypeKind.TYPEDEF or k == C.TypeKind.ELABORATED:
        d = t.get_declaration()
        if d is not None and d.kind in (C.CursorKind.STRUCT_DECL,
                                        C.CursorKind.CLASS_DECL,
                                        C.CursorKind.UNION_DECL):
            return ("struct", d.spelling.split("::")[-1])
        return conv_type(t.get_canonical(), depth + 1)
    if k == C.TypeKind.FUNCTIONPROTO or k == C.TypeKind.FUNCTIONNOPROTO:
        raise Fail("function type")
    if k == C.TypeKind.MEMBERPOINTER:
        raise Fail("member pointer type")
    if k == C.TypeKind.UNEXPOSED:
        s = t.spelling
        m = re.match(r"^(?:class |struct )?([A-Za-z_][\w:]*)", s or "")
        if m:
            return ("struct", m.group(1).split("::")[-1])
        raise Fail("unexposed type %r" % (s,))
    raise Fail("type kind %s" % k)


BINOP = {"ADD": "+", "SUB": "-", "MUL": "*", "DIV": "/", "REM": "%",
         "SHL": "<<", "SHR": ">>", "LT": "<", "GT": ">", "LE": "<=",
         "GE": ">=", "EQ": "==", "NE": "!=", "AND": "&", "OR": "|",
         "XOR": "^", "LOGICAL_AND": "&&", "LOGICAL_OR": "||",
         "ASSIGN": "=", "ADD_ASSIGN": "+=", "SUB_ASSIGN": "-=",
         "MUL_ASSIGN": "*=", "DIV_ASSIGN": "/=", "REM_ASSIGN": "%=",
         "SHL_ASSIGN": "<<=", "SHR_ASSIGN": ">>=", "AND_ASSIGN": "&=",
         "OR_ASSIGN": "|=", "XOR_ASSIGN": "^=", "COMMA": ","}
ASSIGN_OPS = {v for k, v in BINOP.items() if k == "ASSIGN" or k.endswith("_ASSIGN")}

_TRANSPARENT = {getattr(C.CursorKind, n, None) for n in (
    "PAREN_EXPR", "UNEXPOSED_EXPR", "MATERIALIZE_TEMPORARY_EXPR",
    "CXX_BIND_TEMPORARY_EXPR", "EXPR_WITH_CLEANUPS", "OPAQUE_VALUE_EXPR")}
_TRANSPARENT.discard(None)

_SKIP_DECL_CHILD = {getattr(C.CursorKind, n, None) for n in (
    "USING_DIRECTIVE", "TYPEDEF_DECL", "STRUCT_DECL", "CLASS_DECL",
    "UNION_DECL", "ENUM_DECL", "USING_DECLARATION", "NAMESPACE_ALIAS")}
_SKIP_DECL_CHILD.discard(None)


def _last_comp(name):
    return (name or "").split("::")[-1]


class Conv:
    def __init__(self, tu):
        self.tu = tu
        self._text = None

    def _tok_text(self, c):
        """Token text of a literal cursor; falls back to the source
        slice when libclang reports no tokens (implicit literals)."""
        toks = list(c.get_tokens())
        if toks:
            return "".join(t.spelling for t in toks)
        if self._text is None:
            try:
                with open(self.tu.spelling, encoding="utf-8",
                          errors="replace") as f:
                    self._text = f.read()
            except OSError:
                self._text = ""
        ext = c.extent
        if ext.start.file is not None and \
                ext.start.file.name == self.tu.spelling:
            return self._text[ext.start.offset:ext.end.offset]
        raise Fail("literal no tokens")

    # ---------- helpers ----------
    def _is_typeref(self, c):
        return c.kind == C.CursorKind.TYPE_REF

    def _expr_children(self, c):
        return [x for x in c.get_children() if not self._is_typeref(x)]

    def _ctor_call(self, ref, arg_cursors, tyname=None):
        nm = tyname
        if nm is None and ref is not None and ref.semantic_parent is not None:
            nm = _last_comp(ref.semantic_parent.spelling)
        if not nm:
            raise Fail("ctor call no type name")
        args = []
        for a in arg_cursors:
            if a.kind == C.CursorKind.UNEXPOSED_EXPR:
                args.extend(self._unwrap_args(a))
            else:
                args.append(self.expr(a))
        return ("call", ("ident", nm), args, False)

    def _unwrap_args(self, a):
        ch = list(a.get_children())
        if len(ch) == 1:
            return [self.expr(ch[0])]
        return [self.expr(a)]

    def _binop_token(self, c, ch):
        ops = set(BINOP.values()) | {"="}
        lo = ch[0].extent.end.offset
        hi = ch[1].extent.start.offset
        for t in c.get_tokens():
            if lo <= t.extent.start.offset and t.extent.end.offset <= hi + 1:
                if t.spelling in ops:
                    return t.spelling
        for t in c.get_tokens():
            if t.spelling in ops:
                return t.spelling
        return None

    # ---------- expressions ----------
    def expr(self, c):
        k = c.kind
        CK = C.CursorKind
        if k in _TRANSPARENT:
            return self._transparent(c)
        if k == CK.BINARY_OPERATOR or k == CK.COMPOUND_ASSIGNMENT_OPERATOR:
            ch = list(c.get_children())
            if len(ch) != 2:
                raise Fail("binop arity")
            op = self._binop_token(c, ch)
            if op is None:
                raise Fail("binop token")
            l, r = self.expr(ch[0]), self.expr(ch[1])
            if op == ",":
                return ("comma", [l, r])
            if op in ASSIGN_OPS:
                return ("assign", op, l, r)
            return ("bin", op, l, r)
        if k == CK.UNARY_OPERATOR:
            ch = list(c.get_children())
            if len(ch) != 1:
                raise Fail("unop arity")
            e = self.expr(ch[0])
            toks = list(c.get_tokens())
            if not toks:
                raise Fail("unop no tokens")
            first, last = toks[0].spelling, toks[-1].spelling
            child_start = ch[0].extent.start.offset
            if first in ("++", "--") and toks[0].extent.start.offset < child_start:
                return ("pre", first, e)
            if last in ("++", "--"):
                return ("post", last, e)
            op = {"-": "-", "+": "+", "!": "!", "~": "~",
                  "*": "*", "&": "&"}.get(first)
            if op is None:
                raise Fail("unop token %s" % first)
            return ("un", op, e)
        if k == CK.CALL_EXPR:
            return self.call(c)
        if k == CK.DECL_REF_EXPR:
            if c.referenced is None:
                raise Fail("unresolved declref %s" % c.spelling)
            if c.referenced.kind == C.CursorKind.ENUM_CONSTANT_DECL:
                return ("ident", c.spelling)
            return ("ident", _last_comp(c.spelling) if c.spelling
                    else _last_comp(c.referenced.spelling))
        if k == CK.TYPE_REF:
            nm = _last_comp(c.spelling) or _last_comp(
                c.type.spelling if c.type else "")
            if not nm:
                raise Fail("type ref no name")
            return ("ident", nm)
        if k == CK.MEMBER_REF_EXPR or k == CK.MEMBER_REF:
            return self.member(c)
        if k == CK.ARRAY_SUBSCRIPT_EXPR:
            ch = list(c.get_children())
            if len(ch) != 2:
                raise Fail("array subscript arity")
            return ("index", self.expr(ch[0]), self.expr(ch[1]))
        if k == CK.CONDITIONAL_OPERATOR:
            ch = list(c.get_children())
            return ("ternary", self.expr(ch[0]), self.expr(ch[1]),
                    self.expr(ch[2]))
        if k == CK.CXX_THIS_EXPR:
            return ("this",)
        if k == CK.INTEGER_LITERAL or k == CK.FLOATING_LITERAL:
            return ("num", self._tok_text(c))
        if k == CK.CHARACTER_LITERAL:
            return ("chr", self._tok_text(c))
        if k == CK.STRING_LITERAL:
            return ("str", self._tok_text(c))
        if k == CK.CXX_BOOL_LITERAL_EXPR:
            toks = list(c.get_tokens())
            return ("bool", bool(toks) and toks[0].spelling == "true")
        if k == CK.CXX_NULL_PTR_LITERAL_EXPR or k == CK.GNU_NULL_EXPR:
            return ("null",)
        if k in (CK.CSTYLE_CAST_EXPR, CK.CXX_STATIC_CAST_EXPR,
                 CK.CXX_REINTERPRET_CAST_EXPR, CK.CXX_CONST_CAST_EXPR,
                 CK.CXX_DYNAMIC_CAST_EXPR):
            ty = conv_type(c.type)
            ch = self._expr_children(c)
            if not ch:
                raise Fail("cast no operand")
            return ("cast", ty, self.expr(ch[-1]))
        if k == CK.CXX_FUNCTIONAL_CAST_EXPR:
            ch = self._expr_children(c)
            ty = conv_type(c.type)
            if len(ch) == 1:
                inner = ch[0]
                if inner.kind == CK.CALL_EXPR and \
                        inner.referenced is not None and \
                        inner.referenced.kind == CK.CONSTRUCTOR:
                    # Type(args) spelled as a cast around a ctor call:
                    # cpp.py reads it as the call itself
                    return self.expr(inner)
                return ("cast", ty, self.expr(ch[0]))
            nm = ty[1] if ty[0] == "struct" else "?"
            return ("call", ("ident", nm),
                    [self.expr(x) for x in ch], False)
        if k.name in ("UNARY_EXPR_OR_TYPE_TRAIT_EXPR", "CXX_UNARY_EXPR"):
            return self._uett(c)
        if k == CK.CXX_NEW_EXPR:
            pt = c.type
            if pt.kind != C.TypeKind.POINTER:
                raise Fail("new non-pointer")
            ty = conv_type(pt.get_pointee())
            ch = list(c.get_children())
            args = None
            if ch and ch[-1].kind == C.CursorKind.CALL_EXPR:
                sub = []
                for x in ch[-1].get_children():
                    r = x.referenced
                    if r is not None and r.kind == C.CursorKind.CONSTRUCTOR:
                        continue
                    sub.append(self.expr(x))
                args = sub
            return ("new", ty, None, args, None)
        if k == CK.CXX_DELETE_EXPR:
            raise Fail("delete expression")
        if k == CK.INIT_LIST_EXPR:
            raise Fail("brace init")
        if k == CK.LAMBDA_EXPR:
            raise Fail("lambda")
        if k == CK.COMPOUND_LITERAL_EXPR:
            ch = self._expr_children(c)
            return ("cast", conv_type(c.type), self.expr(ch[-1]))
        if k.name == "ADDR_LABEL_EXPR":
            raise Fail("gnu extension expr")
        if k.name == "CXX_PSEUDO_DESTRUCTOR_EXPR":
            raise Fail("pseudo destructor")
        if k == CK.PACK_EXPANSION_EXPR or \
                k.name == "SUBST_NON_TYPE_TEMPLATE_PARM_EXPR":
            raise Fail("dependent expr")
        if k.name in ("UNRESOLVED_LOOKUP_EXPR", "UNRESOLVED_MEMBER_EXPR",
                      "DEPENDENT_SCOPE_DECL_REF_EXPR",
                      "CXX_DEPENDENT_SCOPE_MEMBER_EXPR"):
            raise Fail("dependent/unresolved name")
        if k == CK.IMAGINARY_LITERAL:
            return ("num", self._tok_text(c))
        if k.name == "PREDEFINED_EXPR":
            return ("ident", "__func__")
        raise Fail("expr kind %s" % k)

    def _transparent(self, c):
        ch = list(c.get_children())
        if len(ch) == 1:
            return self.expr(ch[0])
        ref = c.referenced
        if ref is not None and ref.kind == C.CursorKind.CONSTRUCTOR:
            return self._ctor_call(ref, ch)
        exprs = [x for x in ch if x.kind.is_expression()]
        others = [x for x in ch if not x.kind.is_expression()]
        if len(exprs) == 1 and all(
                o.kind == C.CursorKind.TYPE_REF or
                o.kind == C.CursorKind.TEMPLATE_REF for o in others):
            return self.expr(exprs[0])
        raise Fail("transparent wrapper arity %s (children: %s)"
                   % (c.kind, ",".join(str(x.kind).split(".")[-1]
                                       for x in ch)))

    def _uett(self, c):
        toks = [t.spelling for t in c.get_tokens()]
        if toks and toks[0] == "sizeof":
            ch = list(c.get_children())
            if ch and ch[0].kind == C.CursorKind.TYPE_REF:
                return ("sizeof_ty", conv_type(ch[0].type))
            if ch:
                return ("sizeof_expr", self.expr(ch[0]))
            # no children: inspect the parenthesized token text
            inner = toks[1:]
            if inner and inner[0] == "(" and inner[-1] == ")":
                inner = inner[1:-1]
            name = " ".join(inner).strip()
            if name in cppmod.PRIMS:
                return ("sizeof_ty", ("prim", name))
            m = re.match(r"^(?:struct |class )?([A-Za-z_][\w:]*)$", name)
            if m:
                return ("sizeof_ty", ("struct", _last_comp(m.group(1))))
            raise Fail("sizeof type form")
        raise Fail("uett %s" % (toks[0] if toks else "?"))

    def member(self, c):
        ch = list(c.get_children())
        if not ch:
            name0 = c.spelling
            if not name0:
                raise Fail("member no name")
            ref0 = c.referenced
            if ref0 is None:
                raise Fail("unresolved member %s" % name0)
            return ("member", ("this",), name0, True)
        obj = self.expr(ch[0])
        name = c.spelling
        if not name:
            raise Fail("member no name")
        ref = c.referenced
        if ref is None:
            raise Fail("unresolved member %s" % name)
        parent = ref.semantic_parent
        if parent is not None and parent.kind in (C.CursorKind.STRUCT_DECL,
                                                  C.CursorKind.CLASS_DECL):
            if parent.get_definition() is None:
                raise Fail("incomplete struct %s" % parent.spelling)
        oty = ch[0].type
        arrow = oty is not None and oty.kind == C.TypeKind.POINTER
        return ("member", obj, name, arrow)

    def call(self, c):
        ch = list(c.get_children())
        if not ch:
            raise Fail("call no children")
        ref = c.referenced
        if ref is not None and ref.kind == C.CursorKind.CONSTRUCTOR:
            args = []
            for a in ch:
                if a.kind == C.CursorKind.UNEXPOSED_EXPR:
                    args.extend(self._unwrap_args(a))
                else:
                    args.append(self.expr(a))
            return ("call", ("ident", _last_comp(
                ref.semantic_parent.spelling)), args, False)
        callee_c = ch[0]
        args = ch[1:]
        CK = C.CursorKind
        if callee_c.kind in (CK.MEMBER_REF_EXPR, CK.MEMBER_REF):
            callee = self.member(callee_c)
        else:
            callee = self.expr(callee_c)
            if callee_c.kind == CK.DECL_REF_EXPR and callee_c.referenced is None:
                raise Fail("unresolved callee")
        return ("call", callee, [self.expr(a) for a in args], False)

    # ---------- statements ----------
    def stmt_list(self, compound):
        out = []
        for ch in compound.get_children():
            out.extend(self.stmt(ch))
        return out

    def stmt(self, c):
        k = c.kind
        CK = C.CursorKind
        if k == CK.COMPOUND_STMT:
            return [("block", self.stmt_list(c))]
        if k == CK.DECL_STMT:
            items = []
            for d in c.get_children():
                if d.kind in _SKIP_DECL_CHILD:
                    continue
                if d.kind != CK.VAR_DECL:
                    raise Fail("decl stmt non-var %s" % d.kind)
                ty = conv_type(d.type)
                init = None
                ch = list(d.get_children())
                cand = [x for x in ch if x.kind.is_expression()
                        and not (x.kind == CK.UNEXPOSED_EXPR
                                 and not list(x.get_children()))]
                if cand:
                    ie = cand[-1]
                    _ref = ie.referenced if ie.kind == CK.CALL_EXPR else None
                    if _ref is not None and _ref.kind == CK.CONSTRUCTOR:
                        init = ("ctorinit", [self.expr(x) for x
                                             in ie.get_children()])
                    elif ie.kind == CK.INIT_LIST_EXPR:
                        raise Fail("brace init")
                    else:
                        init = self.expr(ie)
                items.append((d.spelling, ty, init))
            if not items:
                return []
            return [("decl", items)]
        if k == CK.IF_STMT:
            ch = list(c.get_children())
            if ch and ch[0].kind == CK.DECL_STMT:
                raise Fail("if condition decl")
            cond = self.expr(ch[0])
            then = self.stmt(ch[1])
            els = self.stmt(ch[2]) if len(ch) > 2 else None
            t = then[0] if len(then) == 1 else ("block", then)
            e = (els[0] if len(els) == 1 else ("block", els)) if els else None
            return [("if", cond, t, e)]
        if k == CK.WHILE_STMT:
            ch = list(c.get_children())
            if ch and ch[0].kind == CK.DECL_STMT:
                raise Fail("while condition decl")
            body = self.stmt(ch[1])
            return [("while", self.expr(ch[0]),
                     body[0] if len(body) == 1 else ("block", body))]
        if k == CK.DO_STMT:
            ch = list(c.get_children())
            body = self.stmt(ch[0])
            return [("dowhile", body[0] if len(body) == 1 else ("block", body),
                     self.expr(ch[1]))]
        if k == CK.FOR_STMT:
            return [self.for_stmt(c)]
        if k == CK.RETURN_STMT:
            ch = list(c.get_children())
            return [("return", self.expr(ch[0]) if ch else None)]
        if k == CK.BREAK_STMT:
            return [("break",)]
        if k == CK.CONTINUE_STMT:
            return [("continue",)]
        if k == CK.GOTO_STMT:
            ref = c.referenced
            return [("goto", ref.spelling if ref else "?")]
        if k == CK.LABEL_STMT:
            ch = list(c.get_children())
            sub = self.stmt(ch[0]) if ch else []
            return [("label", c.spelling)] + sub
        if k == CK.SWITCH_STMT:
            ch = list(c.get_children())
            disc = self.expr(ch[0])
            body = ch[1]
            stmts = []
            for s in body.get_children():
                if s.kind == CK.CASE_STMT:
                    sch = list(s.get_children())
                    stmts.append(("case", self.expr(sch[0])))
                    stmts.extend(self.stmt(sch[1]))
                elif s.kind == CK.DEFAULT_STMT:
                    sch = list(s.get_children())
                    stmts.append(("default",))
                    if sch:
                        stmts.extend(self.stmt(sch[0]))
                else:
                    stmts.extend(self.stmt(s))
            return [("switch", disc, stmts)]
        if k == CK.CXX_TRY_STMT:
            ch = list(c.get_children())
            body = self.stmt(ch[0])
            catches = []
            for h in ch[1:]:
                if h.kind == CK.CXX_CATCH_STMT:
                    hch = list(h.get_children())
                    catches.append(("block", self.stmt_list(hch[-1])))
            return [("try", body[0] if len(body) == 1 else ("block", body),
                     catches)]
        if k in (CK.SEH_TRY_STMT, CK.SEH_EXCEPT_STMT, CK.SEH_FINALLY_STMT):
            raise Fail("seh statement")
        if k == CK.NULL_STMT:
            return []
        if k == CK.CXX_FOR_RANGE_STMT:
            raise Fail("range-for statement")
        if k == CK.ASM_STMT or str(k).endswith("ASM_STMT"):
            raise Fail("asm statement")
        if c.kind.is_expression():
            return [("expr", self.expr(c))]
        raise Fail("stmt kind %s" % k)

    def for_stmt(self, c):
        toks = list(c.get_tokens())
        semis = []
        depth = 0
        started = False
        for t in toks:
            if t.spelling == "(":
                depth += 1
                started = True
            elif t.spelling == ")":
                depth -= 1
                if depth == 0:
                    break
            elif t.spelling == ";" and depth == 1 and started:
                semis.append(t.extent.start.offset)
        ch = list(c.get_children())
        body = ch[-1]
        init = cond = inc = None
        for x in ch[:-1]:
            off = x.extent.start.offset
            if len(semis) >= 1 and off < semis[0]:
                init = self.stmt(x)
                init = init[0] if init else None
            elif len(semis) >= 2 and off < semis[1]:
                cond = self.expr(x) if x.kind.is_expression() else None
                if cond is None:
                    raise Fail("for condition decl")
            else:
                inc = self.expr(x)
        b = self.stmt(body)
        return ("for", init, cond, inc,
                b[0] if len(b) == 1 else ("block", b))


# ---------------------------------------------------------------- unit
def find_targets(unit_path):
    out = {}
    try:
        lines = open(unit_path, encoding="utf-8",
                     errors="replace").read().splitlines()
    except OSError:
        return out
    for i, ln in enumerate(lines, 1):
        m = re.search(r"@fnv\s+0x([0-9a-fA-F]{8})", ln)
        if m:
            out[m.group(1).lower()] = i
    return out


class ClangUnit:
    """One libclang parse of a canon unit, with lazy per-function
    conversion to cpp.py tuple ASTs."""

    def __init__(self, unit_rel):
        self.unit_rel = unit_rel
        self.path = os.path.join(DECOMP, unit_rel)
        idx = C.Index.create()
        self.tu = idx.parse(self.path, args=parse_args(self.path),
                            options=C.TranslationUnit.PARSE_INCOMPLETE)
        self.fatal = [d for d in self.tu.diagnostics
                      if d.severity >= C.Diagnostic.Error]
        self.conv = Conv(self.tu)
        self.free = {}        # name -> cursor (definitions)
        self.by_va = {}       # va -> cursor (FUN_<va> definitions)
        self.methods = {}     # (owner, name) -> cursor
        self.by_line = {}     # start line -> cursor
        CK = C.CursorKind
        for cur in self.tu.cursor.walk_preorder():
            if not cur.is_definition():
                continue
            if cur.location.file is None or \
                    cur.location.file.name != self.path:
                continue
            if cur.kind == CK.FUNCTION_DECL:
                self.free.setdefault(cur.spelling, cur)
                m = re.fullmatch(r"FUN_([0-9a-fA-F]{8})", cur.spelling or "")
                if m:
                    self.by_va[m.group(1).lower()] = cur
                self.by_line[cur.extent.start.line] = cur
            elif cur.kind in (CK.CXX_METHOD, CK.CONSTRUCTOR, CK.DESTRUCTOR):
                owner = _last_comp(cur.semantic_parent.spelling) \
                    if cur.semantic_parent else ""
                name = cur.spelling
                if cur.kind == CK.DESTRUCTOR:
                    name = "~" + owner
                elif cur.kind == CK.CONSTRUCTOR:
                    name = owner
                self.methods.setdefault((owner, _last_comp(name)), cur)
                m = re.fullmatch(r"FUN_([0-9a-fA-F]{8})", cur.spelling or "")
                if m:
                    self.by_va[m.group(1).lower()] = cur
                self.by_line[cur.extent.start.line] = cur
        self.fnv = find_targets(self.path)
        self._converted = {}
        self._text = None

    # ---- location ----
    def locate_va(self, va):
        va = va.lower()
        if va in self.by_va:
            return self.by_va[va]
        cline = self.fnv.get(va)
        if cline is not None:
            for ln in range(cline, cline + 4):
                if ln in self.by_line:
                    return self.by_line[ln]
        return None

    # ---- conversion ----
    def convert(self, cur):
        """Returns dict(ret, params, stmts, init) or raises Fail."""
        key = cur.hash
        if key in self._converted:
            r = self._converted[key]
            if isinstance(r, Fail):
                raise r
            return r
        try:
            r = self._convert(cur)
        except Fail as e:
            self._converted[key] = e
            raise
        self._converted[key] = r
        return r

    def _convert(self, cur):
        CK = C.CursorKind
        if cur.kind in (CK.CONSTRUCTOR, CK.DESTRUCTOR):
            ret = ("prim", "void")
        else:
            ret = conv_type(cur.result_type)
        params = [(conv_type(p.type), p.spelling)
                  for p in cur.get_arguments()]
        body = None
        init = None
        kids = list(cur.get_children())
        for ch in kids:
            if ch.kind == CK.COMPOUND_STMT:
                body = ch
        if cur.kind == CK.CONSTRUCTOR:
            init = self._init_items(kids)
        if body is None:
            raise Fail("no body compound")
        stmts = self.conv.stmt_list(body)
        return {"ret": ret, "params": params, "stmts": stmts,
                "init": init}

    def _init_items(self, kids):
        """Ctor member-initializer list from a CONSTRUCTOR cursor's
        children: libclang exposes each initializer as a ref cursor
        (TYPE_REF for a base, MEMBER_REF for a field) followed by its
        value expression(s), before the body compound. Returns the
        decl-style [(name, args)] with args as cpp token lists lexed
        from each argument's source text, [] for `name()`, or None
        when the ctor has no initializer list."""
        CK = C.CursorKind
        items = []
        cur_name = None
        cur_exprs = []

        def flush():
            if cur_name is None:
                return
            args = []
            for e in cur_exprs:
                if e.kind == CK.CALL_EXPR and e.referenced is not None \
                        and e.referenced.kind == CK.CONSTRUCTOR:
                    for a in e.get_children():
                        if a.referenced is not None and \
                                a.referenced.kind == CK.CONSTRUCTOR:
                            continue
                        if a.kind in (CK.DECL_REF_EXPR, CK.TYPE_REF,
                                      CK.MEMBER_REF):
                            continue
                        args.append(self._toklist(a))
                elif e.kind == CK.INIT_LIST_EXPR:
                    for a in e.get_children():
                        args.append(self._toklist(a))
                else:
                    args.append(self._toklist(e))
            items.append((cur_name, args))

        for ch in kids:
            if ch.kind == CK.COMPOUND_STMT:
                break
            if ch.kind == CK.PARM_DECL:
                continue
            if ch.kind in (CK.TYPE_REF, CK.MEMBER_REF):
                flush()
                nm = ch.spelling or ""
                nm = re.sub(r"^(struct|class|union)\s+", "", nm)
                cur_name = _last_comp(nm)
                cur_exprs = []
            elif cur_name is not None:
                cur_exprs.append(ch)
        flush()
        return items if items else None

    def _toklist(self, cur):
        src = self._src_text(cur)
        return [t for t in cppmod.lex(src) if t.kind != "eof"]

    def _src_text(self, cur):
        if self._text is None:
            with open(self.path, encoding="utf-8", errors="replace") as f:
                self._text = f.read()
        ext = cur.extent
        return self._text[ext.start.offset:ext.end.offset]
