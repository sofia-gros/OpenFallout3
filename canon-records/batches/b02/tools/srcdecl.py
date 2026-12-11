#!/usr/bin/env python3
"""Resolve stub callee-clean byte counts from canon source declarations.

Builds an index of function declarations/definitions over the f3_decomp
source tree (basename -> declaration records with file, enclosing
namespace/class chains and the raw declaration text), then resolves a
mangled symbol by matching its basename / class / namespace components
against the index and computing stack bytes from the declared signature.

This is the second stage of the production cascade (after demangle2):
the mangled names it must handle are exactly those whose signatures the
mangling decoder cannot size (by-value class args, member-function
pointers, templates in odd positions, ...).
"""
import os
import re
import sys

_ROOTS = ("src", "include")
_NS_OPEN = re.compile(r"\bnamespace\s+([A-Za-z_]\w*)\s*\{")
_NAME_PAREN = re.compile(r"(FUN_[0-9a-fA-F]{8}|[A-Za-z_]\w*)\s*\(")


def _iter_decls(text):
    """Yield (pos, decl_text) for declaration-like statements.

    Cheap linear scan: find `name(` occurrences, expand back to the
    statement boundary and forward to the closing paren, and keep the
    statement when it is terminated by ';' or '{' (a declaration or a
    definition header, as opposed to a call site, which is followed by
    operators / ')' / ',' etc.). Call sites inside expressions are
    filtered by requiring the backward expansion to start right after a
    boundary with only type-ish characters in between.
    """
    n = len(text)
    for m in _NAME_PAREN.finditer(text):
        name_end = m.end(1)
        # backward: statement start
        j = m.start(1)
        back = max(0, j - 500)
        seg = text[back:j]
        cut = max(seg.rfind(";"), seg.rfind("{"), seg.rfind("}"),
                  seg.rfind("\n\n"))
        head = seg[cut + 1:] if cut >= 0 else seg
        if "(" in head or ")" in head or "=" in head.split("::")[-1]:
            # looks like a call inside an expression, not a declaration
            if "=" in head or "(" in head:
                continue
        # forward: matching close paren of the parameter list
        i = text.find("(", m.start(1))
        if i < 0:
            continue
        depth = 0
        k = i
        while k < n:
            if text[k] == "(":
                depth += 1
            elif text[k] == ")":
                depth -= 1
                if depth == 0:
                    break
            k += 1
        if k >= n:
            continue
        tail = text[k + 1:k + 16].lstrip()
        if tail.startswith(";") or tail.startswith("{") or \
                tail.startswith("const") or tail.startswith(":"):
            start = back + (cut + 1 if cut >= 0 else 0)
            # trim leading whitespace/newlines of the statement
            decl = text[start:k + 1]
            decl = decl.lstrip()
            start += len(text[start:k + 1]) - len(decl)
            yield start, decl


_TOKEN_RE = re.compile(r"\b(?:class|struct|namespace)\s+([A-Za-z_]\w*)|[{};]")


def _scopes_for_positions(text, positions):
    """One-pass scope computation: for each position (sorted), return the
    (namespaces, classes) enclosing it."""
    out = {}
    if not positions:
        return out
    positions = sorted(positions)
    pi = 0
    stack = []  # (kind, name); kind in namespace/class/struct/block
    pending = None  # (kind, name) awaiting its '{'
    i = 0
    n = len(text)
    while pi < len(positions):
        m = _TOKEN_RE.search(text, i)
        if not m:
            break
        if m.start() >= positions[pi]:
            ns = [nm for k, nm in stack if k == "namespace"]
            cls = [nm for k, nm in stack if k in ("class", "struct")]
            out[positions[pi]] = (ns, cls)
            pi += 1
            continue
        tok = m.group(0)
        if tok == "{":
            if pending is not None:
                stack.append(pending)
                pending = None
            else:
                stack.append(("block", None))
        elif tok == "}":
            if stack:
                stack.pop()
            pending = None
        elif tok == ";":
            pending = None
        else:
            kind = tok.split()[0]
            pending = (kind, m.group(1))
        i = m.end()
    while pi < len(positions):
        ns = [nm for k, nm in stack if k == "namespace"]
        cls = [nm for k, nm in stack if k in ("class", "struct")]
        out[positions[pi]] = (ns, cls)
        pi += 1
    return out


class DeclIndex:
    """Lazy declaration index over the f3_decomp tree.

    Pass 1 records, for every identifier used like a function name, the
    set of files it occurs in (cheap single regex per file). Full
    declaration parsing (with scopes) happens per file on demand and is
    cached, so resolving a handful of names never parses the whole tree.
    """

    _NAME_USE = re.compile(r"\b([A-Za-z_]\w*)\s*\(")
    _KEYWORDS = {"if", "for", "while", "switch", "return", "sizeof", "catch",
                 "and", "or", "not", "new", "delete", "static_cast",
                 "reinterpret_cast", "const_cast", "dynamic_cast", "typeof"}

    def __init__(self, root):
        self.root = root
        self.size_index = None
        self.name_files = {}
        self.file_namespaces = {}
        self._file_decls = {}
        self._build_pass1()

    def _iter_files(self):
        for sub in _ROOTS:
            base = os.path.join(self.root, sub)
            if not os.path.isdir(base):
                continue
            for dirpath, _dirs, files in os.walk(base):
                for fn in files:
                    if fn.endswith((".cpp", ".h", ".hpp", ".inl")):
                        yield os.path.join(dirpath, fn)

    def _build_pass1(self):
        for path in self._iter_files():
            try:
                text = open(path, encoding="utf-8", errors="replace").read()
            except OSError:
                continue
            rel = os.path.relpath(path, self.root)
            self.file_namespaces[rel] = set(
                m.group(1) for m in _NS_OPEN.finditer(text))
            seen = set()
            for m in self._NAME_USE.finditer(text):
                nm = m.group(1)
                if nm not in self._KEYWORDS:
                    seen.add(nm)
            for nm in seen:
                self.name_files.setdefault(nm, set()).add(rel)

    def _decls_in_file(self, rel):
        if rel in self._file_decls:
            return self._file_decls[rel]
        path = os.path.join(self.root, rel)
        try:
            text = open(path, encoding="utf-8", errors="replace").read()
        except OSError:
            text = ""
        decls = list(_iter_decls(text))
        scopes = _scopes_for_positions(text, [p for p, _d in decls])
        out = []
        for pos, decl in decls:
            name = _decl_name(decl)
            if not name:
                continue
            ns, cls = scopes.get(pos, ([], []))
            out.append({"file": rel, "decl": decl, "ns": ns, "cls": cls,
                        "name": name})
        self._file_decls[rel] = out
        return out

    def candidates(self, basename):
        out = []
        for rel in self.name_files.get(basename, ()):  # files mentioning it
            for rec in self._decls_in_file(rel):
                if rec["name"] != basename:
                    continue
                if _looks_like_call(rec):
                    continue
                out.append(rec)
        return out

    def resolve(self, basename, cls_hint=None, ns_hints=(), file_hint=None,
                mangled=None):
        """Return (retbytes, decl_record) or (None, None)."""
        cands = self.candidates(basename)
        if not cands:
            return None, None
        want_pmf = bool(mangled) and "P8" in mangled
        scored = []
        for rec in cands:
            score = 0
            if file_hint and rec["file"] == file_hint:
                score += 4
            if cls_hint and rec["cls"] and rec["cls"][-1] == cls_hint:
                score += 3
            if cls_hint and not rec["cls"]:
                score -= 1
            for h in ns_hints:
                if h in rec["ns"] or h in self.file_namespaces.get(rec["file"], ()):
                    score += 2
            if want_pmf:
                score += 3 if "::*" in rec["decl"] else -2
            scored.append((score, rec))
        scored.sort(key=lambda t: -t[0])
        if len(scored) > 1 and scored[0][0] == scored[1][0]:
            vals = set()
            for sc, rec in scored:
                if sc != scored[0][0]:
                    break
                vals.add(decl_retbytes(rec["decl"], in_class=bool(rec["cls"]),
                                       size_index=self.size_index,
                                       file_hint=rec["file"]))
            if len(vals) == 1 and None not in vals:
                return vals.pop(), scored[0][1]
            return None, None
        rec = scored[0][1]
        return decl_retbytes(rec["decl"], in_class=bool(rec["cls"]),
                             size_index=self.size_index,
                             file_hint=rec["file"]), rec


def _decl_name(decl):
    m = re.search(r"(FUN_[0-9a-fA-F]{8}|[A-Za-z_]\w*)\s*\(", decl)
    return m.group(1) if m else None


_CONV_RE = re.compile(r"__(cdecl|stdcall|thiscall|fastcall)\b")


def _param_list(decl):
    i = decl.find("(")
    if i < 0:
        return None
    depth = 0
    for j in range(i, len(decl)):
        if decl[j] == "(":
            depth += 1
        elif decl[j] == ")":
            depth -= 1
            if depth == 0:
                return decl[i + 1:j]
    return None


def _split_params(text):
    out, depth, cur = [], 0, []
    for ch in text:
        if ch in "(<[":
            depth += 1
        elif ch in ")>]":
            depth -= 1
        if ch == "," and depth == 0:
            out.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    if cur:
        out.append("".join(cur))
    return [p.strip() for p in out if p.strip() and p.strip() != "void"]


_PRIM_SIZES = [
    (re.compile(r"\bdouble\b"), 8),
    (re.compile(r"\b__int64\b|\blong\s+long\b"), 8),
    (re.compile(r"\bfloat\b"), 4),
]


def _param_size(p, sizeof_resolver=None, pmf_resolver=None):
    """Stack bytes for one declared parameter, or None if unknown."""
    p = re.sub(r"=.*$", "", p).strip()
    if "::*" in p:  # pointer to member function: size from the class model
        m = re.search(r"([A-Za-z_]\w*)\s*::\s*\*", p)
        if m and pmf_resolver is not None:
            return pmf_resolver(m.group(1))
        return None
    if "(*" in p or "(&" in p:  # function pointer / reference-to-function
        return 4
    # strip trailing parameter name
    p = re.sub(r"\b[A-Za-z_]\w*\s*(\[[^\]]*\])?\s*$", "", p).strip()
    if "*" in p or "&" in p:
        return 4
    for rx, sz in _PRIM_SIZES:
        if rx.search(p):
            return sz
    if re.search(r"\b(struct|class|enum)\b", p) or re.match(
            r"^[A-Z_][\w:]*$", p or " "):
        # by-value class/struct/enum: enums are 4; classes need sizeof
        if re.search(r"\benum\b", p):
            return 4
        if sizeof_resolver is not None:
            nm = re.search(r"([A-Za-z_]\w*)\s*$", re.sub(
                r"^(struct|class|const)\s+", "", p))
            return sizeof_resolver(nm.group(1)) if nm else None
        return None
    return 4  # int/char/short/bool/long/unsigned/... all occupy a 4B slot


def decl_retbytes(decl, in_class=False, size_index=None, file_hint=None):
    """Callee-clean bytes from a declaration's text, or None.

    size_index (ClassSizeIndex) enables by-value class parameters,
    member-function pointers, and the hidden return-slot convention:
    when the return type is a by-value class C and the first declared
    parameter is also C, that parameter is the hidden return-value
    pointer and occupies 4 bytes.
    """
    m = _CONV_RE.search(decl)
    conv = m.group(1) if m else ("thiscall" if in_class else "cdecl")
    if conv == "cdecl":
        return 0
    params = _param_list(decl)
    if params is None:
        return None
    parts = _split_params(params)
    if any(p == "..." for p in parts):
        return None
    sizeof_resolver = None
    pmf_resolver = None
    if size_index is not None:
        def sizeof_resolver(nm):
            if nm in size_index.pmf_typedefs:
                return size_index.pmf_size(size_index.pmf_typedefs[nm])
            r = size_index.sizeof(nm, file_hint=file_hint)
            return r[0] if r else None

        def pmf_resolver(nm):
            return size_index.pmf_size(nm)
    # hidden return-slot detection
    slot_first = False
    nm = _decl_name(decl)
    if nm and parts:
        prefix = decl[:decl.index(nm)]
        prefix = _CONV_RE.sub("", prefix)
        prefix = re.sub(r"\b(virtual|static|public|private|protected|"
                        r"__forceinline|inline|explicit|friend)\b", "", prefix)
        prefix = prefix.strip().rstrip(":").strip()
        if prefix and "*" not in prefix and "&" not in prefix:
            ret_name = re.search(r"([A-Za-z_]\w*)\s*$", prefix)
            first = re.sub(r"=.*$", "", parts[0]).strip()
            first = re.sub(r"\b[A-Za-z_]\w*\s*$", "", first).strip()
            first = re.sub(r"^(struct|class|const)\s+", "", first)
            fm = re.search(r"([A-Za-z_]\w*)\s*$", first)
            if ret_name and fm and ret_name.group(1) == fm.group(1):
                slot_first = True
    sizes = []
    for k, p in enumerate(parts):
        if k == 0 and slot_first:
            sizes.append((4, p))
            continue
        sz = _param_size(p, sizeof_resolver, pmf_resolver)
        if sz is None:
            return None
        sizes.append((sz, p))
    total = 0
    nreg = 0
    for sz, p in sizes:
        eligible = sz <= 4 and not re.search(r"\bfloat\b|\bdouble\b", p)
        if conv == "fastcall" and eligible and nreg < 2:
            nreg += 1
            continue
        total += sz
    return total


# ---------------------------------------------------------------------------
# sizeof estimator for by-value class parameters and member-function
# pointers, computed from class definitions in the canon source.

_CLASS_DEF = re.compile(
    r"\b(?:struct|class)\s+([A-Za-z_]\w*)\s*(?::\s*([^{;]*))?\{")
_PRIM_INFO = [
    (re.compile(r"\bdouble\b|\b__int64\b|\blong\s+long\b"), (8, 8)),
    (re.compile(r"\bfloat\b"), (4, 4)),
    (re.compile(r"\bint\b|\blong\b|\bunsigned\b|\bsize_t\b|\bBOOL\b"), (4, 4)),
    (re.compile(r"\bshort\b|\bwchar_t\b"), (2, 2)),
    (re.compile(r"\bchar\b|\bbool\b|\bunsigned\s+char\b|\bsigned\s+char\b"), (1, 1)),
]


class ClassSizeIndex:
    _PMF_TYPEDEF = re.compile(
        r"typedef\s+[\w\s]*\(\s*([A-Za-z_]\w*)\s*::\s*\*\s*([A-Za-z_]\w*)\s*\)\s*\(")

    def __init__(self, root):
        self.root = root
        self.defs = {}  # name -> [(file, bases_text, body_text)]
        self.pmf_typedefs = {}  # typedef name -> class name
        self._cache = {}
        self._build()

    def _build(self):
        for sub in _ROOTS:
            base = os.path.join(self.root, sub)
            if not os.path.isdir(base):
                continue
            for dirpath, _dirs, files in os.walk(base):
                for fn in files:
                    if not fn.endswith((".cpp", ".h", ".hpp", ".inl")):
                        continue
                    path = os.path.join(dirpath, fn)
                    try:
                        text = open(path, encoding="utf-8", errors="replace").read()
                    except OSError:
                        continue
                    rel = os.path.relpath(path, self.root)
                    for m in self._PMF_TYPEDEF.finditer(text):
                        self.pmf_typedefs.setdefault(m.group(2), m.group(1))
                    for m in _CLASS_DEF.finditer(text):
                        name = m.group(1)
                        depth = 0
                        k = m.end() - 1
                        start = k
                        while k < len(text):
                            if text[k] == "{":
                                depth += 1
                            elif text[k] == "}":
                                depth -= 1
                                if depth == 0:
                                    break
                            k += 1
                        self.defs.setdefault(name, []).append(
                            (rel, m.group(2) or "", text[start + 1:k]))

    def _member_size(self, decl, depth):
        decl = decl.strip()
        if not decl or decl.startswith(("public:", "private:", "protected:")):
            return (0, 1)
        if decl.strip("{}") == "":
            return (0, 1)
        if decl.startswith(("return", "if", "for", "while", "switch",
                            "case", "else", "do", "goto", "typedef")):
            return (0, 1)
        if "(" in decl:  # member function / ctor / dtor: no storage
            return (0, 1)
        if "{" in decl or "}" in decl or "=" in decl:
            return None  # polluted fragment (function body spill)
        if re.search(r"\bstatic\b", decl):
            return (0, 1)
        arr = re.search(r"\[\s*(\d+)\s*\]\s*$", decl)
        count = 1
        if arr:
            count = int(arr.group(1))
            decl = decl[:arr.start()]
        if "*" in decl or "&" in decl:
            return (4 * count, 4)
        # strip trailing member name(s)
        decl = re.sub(r"\b[A-Za-z_]\w*\s*(:\s*\d+)?\s*$", "", decl).strip()
        decl = re.sub(r"^(struct|class|enum)\s+", "", decl)
        for rx, info in _PRIM_INFO:
            if rx.search(decl):
                return (info[0] * count, info[1])
        if re.search(r"\benum\b", decl):
            return (4 * count, 4)
        # nested class type: last identifier is the type name
        m = re.search(r"([A-Za-z_]\w*)\s*$", decl)
        if m:
            sub = self.sizeof(m.group(1), depth + 1)
            if sub is not None:
                return (sub[0] * count, sub[1])
        return None

    def sizeof(self, name, depth=0, file_hint=None):
        """(size, align) or None. When several definitions of the name
        exist (each f3m unit defines its own), a definition in the
        hinted file wins; otherwise all must agree."""
        key = (name, file_hint)
        if key in self._cache:
            return self._cache[key]
        if depth > 6 or name not in self.defs:
            return None
        defs = self.defs[name]
        if file_hint:
            local = [d for d in defs if d[0] == file_hint]
            if local:
                result = self._sizeof_one(name, local[0][1], local[0][2], depth)
                self._cache[key] = result
                return result
        results = set()
        for _rel, bases, body in defs:
            results.add(self._sizeof_one(name, bases, body, depth))
        if len(results) == 1:
            result = results.pop()
            self._cache[key] = result
            return result
        self._cache[key] = None
        return None

    def _sizeof_one(self, name, bases, body, depth):
        total, align = 0, 1
        # bases (non-virtual only; virtual base -> give up)
        if bases:
            if re.search(r"\bvirtual\b", bases):
                return None
            for b in bases.split(","):
                b = re.sub(r"\b(public|private|protected|virtual)\b", "", b)
                bm = re.search(r"([A-Za-z_]\w*)\s*$", b.strip())
                if bm:
                    sub = self.sizeof(bm.group(1), depth + 1)
                    if sub is None:
                        return None
                    total = _align_up(total, sub[1]) + sub[0]
                    align = max(align, sub[1])
        for stmt in body.split(";"):
            r = self._member_size(stmt, depth)
            if r is None:
                return None
            sz, al = r
            if sz:
                total = _align_up(total, al) + sz
                align = max(align, al)
        return (_align_up(total, align), align) if total else (4, 4)

    def pmf_size(self, class_name):
        """Pointer-to-member-function size from the class's bases."""
        if class_name not in self.defs:
            return None
        defs = self.defs[class_name]
        bases = defs[0][1]
        if not bases.strip():
            return 8
        if re.search(r"\bvirtual\b", bases):
            return 16
        parts = [b for b in bases.split(",") if b.strip()]
        return 8 if len(parts) <= 1 else 12


def _align_up(v, a):
    return (v + a - 1) // a * a if a > 1 else v


_BARE_CALL_OK_CONV = re.compile(r"__(cdecl|stdcall|thiscall|fastcall)\b")


def _looks_like_call(rec):
    """True when the captured statement is a call site, not a declaration:
    a bare `NAME(args);` with no return type, no calling convention and
    no Class:: qualification, outside a class body (where it could be a
    constructor declaration)."""
    decl = rec["decl"].strip()
    name = rec["name"]
    i = decl.index(name)
    prefix = decl[:i].strip()
    if _BARE_CALL_OK_CONV.search(decl):
        return False
    if "::" in prefix:
        return False
    prefix = re.sub(r"\b(virtual|static|inline|__forceinline|explicit|"
                    r"friend|public:|private:|protected:)\b", "", prefix).strip()
    if prefix:
        return False  # has a return type
    # bare name: only plausible as a ctor/dtor declaration inside its class
    if rec["cls"] and rec["cls"][-1] == name:
        return False
    return True
