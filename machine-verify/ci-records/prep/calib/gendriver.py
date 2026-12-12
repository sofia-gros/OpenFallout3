#!/usr/bin/env python3
"""Generate per-unit calibration drivers from prod driver2.cpp.

For each unit tag: take the rows verified by symcheck, parse their
undname (dbghelp) declarations, and emit driver2_calib_<tag>.cpp with
  - namespace forward declarations + the canon declarations,
  - a typed call wrapper per row (ArgTok conversion + return capture
    + out64 readback + GB global readbacks),
  - driver2 patches: ArgTok f64 field + 16 args, f64 in RET lines,
    calib_call dispatch replacing the pilot target chain, calib_gb
    hook after emit_events().
Rows that cannot be wrapped (thiscall/static members, unparseable
undname text, arg-count mismatch, struct params) are recorded in
driver_problems.json and left out of the dispatch table.
Usage: py gendriver.py <calib_dir>
"""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from undname_resolve import _split_args  # noqa: E402

CALIB = sys.argv[1]
meta = json.load(open(os.path.join(CALIB, "casemeta.json"), encoding="utf-8"))
unit_syms = json.load(open(os.path.join(CALIB, "unit_syms.json")))
gb_tables = json.load(open(os.path.join(CALIB, "gb_tables.json")))
und = {}
for line in open(os.path.join(CALIB, "undname_all.tsv"), encoding="utf-8"):
    parts = line.rstrip("\n").split("\t")
    if len(parts) == 2:
        und[parts[0]] = parts[1]

BASE = open(os.path.join(CALIB, "driver2.cpp"), encoding="utf-8").read()

CONV_RE = re.compile(r"__(cdecl|stdcall|fastcall|thiscall)\b")
TYPE_RE = re.compile(r"\b(struct|class|union|enum)\s+"
                     r"([A-Za-z_][\w]*(?:\s*::\s*[A-Za-z_][\w]*"
                     r"(?:\s*<[^<>]*(?:<[^<>]*>[^<>]*)*>)?)*)")


def tag_of(unit):
    return re.sub(r"[^A-Za-z0-9]+", "_", unit).strip("_")


def parse_decl(text):
    """undname text -> (ret, conv, qname, [arg types]) or raises."""
    t = text.strip()
    for pre in ("public: ", "private: ", "protected: "):
        if t.startswith(pre):
            t = t[len(pre):]
    if t.startswith("static "):
        raise ValueError("static member")
    m = CONV_RE.search(t)
    if not m:
        raise ValueError("no calling convention in %r" % t[:60])
    conv = m.group(1)
    if conv == "thiscall":
        raise ValueError("thiscall (member)")
    ret = t[:m.start()].strip()
    rest = t[m.end():].strip()
    i = rest.find("(")
    if i < 0:
        raise ValueError("no arg list")
    qname = rest[:i].strip()
    args_text = rest[i + 1:rest.rfind(")")]
    args = _split_args(args_text)
    return ret, conv, qname, args


def split_qname(qname):
    parts, depth, cur = [], 0, ""
    i = 0
    while i < len(qname):
        if qname[i] == "<":
            depth += 1
        elif qname[i] == ">":
            depth -= 1
        if depth == 0 and qname[i:i + 2] == "::":
            parts.append(cur.strip())
            cur = ""
            i += 2
            continue
        cur += qname[i]
        i += 1
    parts.append(cur.strip())
    return parts


class ScopeTree:
    """Forward declarations: namespaces + named types by scope path."""

    def __init__(self):
        self.types = {}   # scope tuple -> {name: kind or ('template', nparams)}
        self.ns_scopes = set()

    def add_qname_scope(self, scope_parts):
        for i in range(len(scope_parts)):
            self.ns_scopes.add(tuple(scope_parts[:i + 1]))

    def add_type(self, kind, qname):
        parts = split_qname(qname)
        if len(parts) > 1:
            self.add_qname_scope(parts[:-1])
        name = parts[-1]
        scope = tuple(parts[:-1])
        if "<" in name:
            base = name[:name.index("<")].strip()
            inner = name[name.index("<") + 1:name.rindex(">")]
            npar = len(_split_args(inner)) if inner.strip() else 0
            self.types.setdefault(scope, {})[base] = ("template", max(npar, 1), kind)
        else:
            self.types.setdefault(scope, {})[name] = kind

    def emit(self):
        lines = []
        scopes = sorted(self.ns_scopes | set(self.types.keys()),
                        key=lambda s: (len(s), s))
        for scope in scopes:
            indent = ""
            for comp in scope:
                lines.append("%snamespace %s {" % (indent, comp))
                indent += "    "
            for name, kind in sorted(self.types.get(scope, {}).items()):
                if isinstance(kind, tuple):
                    params = ", ".join("typename T%d" % j for j in range(kind[1]))
                    lines.append("%stemplate <%s> %s %s;" % (indent, params, kind[2], name))
                else:
                    lines.append("%s%s %s;" % (indent, kind, name))
            for _ in scope:
                indent = indent[:-4]
                lines.append("%s}" % indent)
        return lines


def conv_arg(i, aclass, atype):
    """C++ expression converting ArgTok i to the declared arg type."""
    k = aclass["kind"]
    if k == "f32":
        return "bits_f32(c->args[%d].u)" % i
    if k == "f64":
        return "bits_f64(c->args[%d].d)" % i
    if k == "u16":
        return "(unsigned short)c->args[%d].u" % i
    if k == "bool":
        return "(c->args[%d].u != 0)" % i
    if k == "ptr":
        t = atype.strip()
        if t.endswith("&"):
            bt = t[:-1].strip()
            return ("*(%s)(g_arena + FIX_OFF + (c->args[%d].u == 0xFFFFFFFF "
                    "? %d : c->args[%d].u))" % (bt, i, 512 + 1024 * i, i))
        return ("c->args[%d].u == 0xFFFFFFFF ? (%s)0 : (%s)(g_arena + FIX_OFF "
                "+ c->args[%d].u)" % (i, t, t, i))
    return "(%s)c->args[%d].i" % (atype.strip(), i)


def gen_unit(tag, rows):
    """rows: {va: mangled}. Returns (cpp_text, problems)."""
    problems = []
    tree = ScopeTree()
    decls = []
    wrappers = []
    table = []
    gb_rows = []
    any_static = any(info["static"] for info in rows.values())
    for va, info in sorted(rows.items()):
        mangled = info["mangled"]
        m = meta[va]
        text = und.get(mangled)
        if text is None:
            problems.append((va, "no undname text"))
            continue
        try:
            ret, conv, qname, uargs = parse_decl(text)
        except ValueError as e:
            problems.append((va, str(e)))
            continue
        if len(uargs) != len(m["args"]):
            problems.append((va, "arg count undname=%d meta=%d" %
                             (len(uargs), len(m["args"]))))
            continue
        if any(a["kind"] == "struct" for a in m["args"]):
            problems.append((va, "struct by-value param"))
            continue
        parts = split_qname(qname)
        if any("<" in p for p in parts[:-1]):
            problems.append((va, "template scope (member?)"))
            continue
        tree.add_qname_scope(parts[:-1])
        for tm in TYPE_RE.finditer(ret + " " + " ".join(uargs)):
            tree.add_type(tm.group(1), tm.group(2))
        # declaration inside its namespace scope; type names in the
        # undname text are global-absolute, so prefix :: (a nested
        # namespace of the same name would otherwise shadow them).
        def absolutize(text):
            return TYPE_RE.sub(lambda tm: "%s ::%s" % (tm.group(1),
                                                       tm.group(2)), text)
        scope = parts[:-1]
        d = ""
        for s in scope:
            d += "namespace %s { " % s
        d += "%s __%s %s(%s);" % (absolutize(ret), conv, parts[-1],
                                  ", ".join(absolutize(a) for a in uargs))
        d += " }" * len(scope)
        decls.append(d)
        # wrapper
        call_args = ", ".join(conv_arg(i, a, uargs[i])
                              for i, a in enumerate(m["args"]))
        call = "::%s(%s)" % (qname, call_args)
        w = ["static int wrap_%s(CaseDef* c, CallRes* r) {" % va]
        rc = m["ret_class"]
        if rc == "void":
            w.append("    %s;" % call)
        elif rc == "f32":
            w.append("    float v = %s;" % call)
            w.append("    memcpy(&r->f32bits, &v, 4); r->has_f32 = 1;")
        elif rc == "f64":
            w.append("    double v = %s;" % call)
            w.append("    memcpy(&r->f64bits, &v, 8); r->has_f64 = 1;")
        elif rc == "ptr":
            w.append("    void* v = (void*)(%s);" % call)
            w.append("    r->eax_v = classify_ptr(v);")
        elif rc == "struct":
            if va != "00475140":
                problems.append((va, "struct return (unhandled)"))
                continue
            w.append("    ret_00475140_t v = %s;" % call)
            w.append("    memcpy(&r->out64bits, &v, 8); r->has_out64 = 1;")
        else:
            w.append("    %s v = %s;" % (ret, call))
            w.append("    r->eax_v = (unsigned)v;")
        if m["out64_args"]:
            k = max(m["out64_args"])
            w.append("    if (c->args[%d].u != 0xFFFFFFFF) {" % k)
            w.append("        memcpy(&r->out64bits, g_arena + FIX_OFF + "
                     "c->args[%d].u, 8);" % k)
            w.append("        r->has_out64 = 1;")
            w.append("    } else { r->out64bits = 0; r->has_out64 = 1; }")
        w.append("    return 1;")
        w.append("}")
        wrappers.append("\n".join(w))
        table.append('    {"%s", wrap_%s},' % (va, va))
        for g in gb_tables.get(va, []):
            if "sym" in g:
                gb_rows.append('    {"%s", "%s", "%s", %d, %d},' %
                               (va, g["name"], g["sym"],
                                1 if g["tls"] else 0, g["size"]))
    if not table:
        return None, problems
    decl_block = []
    decl_block.append("// ---- calibration declarations (generated)")
    # complete struct for the by-value return row
    if any(va == "00475140" for va, _ in rows.items()):
        decl_block.append("namespace f3m_00475140 { struct Calendar1232 { "
                          "unsigned int f0; unsigned short f4; "
                          "unsigned short f6; }; }")
        decl_block.append("typedef f3m_00475140::Calendar1232 "
                          "ret_00475140_t;")
    decl_block.extend(tree.emit())
    decl_block.extend(decls)
    gen = "\n".join(decl_block)
    wrap_block = ["// ---- calibration wrappers (generated)",
                  "static double bits_f64(unsigned long long u) { double d; "
                  "memcpy(&d, &u, 8); return d; }",
                  "static unsigned classify_ptr(const void* p) {",
                  "    unsigned v = (unsigned)(size_t)p;",
                  "    if (!p) return 0;",
                  "    if (p >= g_arena + FIX_OFF && p < g_arena + FIX_OFF "
                  "+ FIX_SIZE)",
                  "        return 0xF0000000u | (unsigned)((const char*)p - "
                  "(g_arena + FIX_OFF));",
                  "    if (v >= 0x20000000u && v < 0x20000000u + g_bss_size)",
                  "        return 0xE0000000u | (v - 0x20000000u);",
                  "    char* mb = (char*)GetModuleHandleA(NULL);",
                  "    unsigned lfanew = *(unsigned*)(mb + 0x3c);",
                  "    unsigned sz = *(unsigned*)(mb + lfanew + 24 + 56);",
                  "    if (p >= mb && p < mb + sz)",
                  "        return 0xD0000000u | (unsigned)((const char*)p - mb);",
                  "    return v;",
                  "}",
                  "struct WrapEnt { const char* target; "
                  "int (*fn)(CaseDef*, CallRes*); };"]
    wrap_block.extend(wrappers)
    wrap_block.append("static const WrapEnt kWraps[] = {")
    wrap_block.extend(table)
    wrap_block.append("};")
    wrap_block.append("static int calib_call(CaseDef* c, CallRes* r) {")
    wrap_block.append("    for (size_t i = 0; i < sizeof(kWraps) / "
                      "sizeof(kWraps[0]); i++)")
    wrap_block.append("        if (!strcmp(kWraps[i].target, c->target)) "
                      "return kWraps[i].fn(c, r);")
    wrap_block.append("    return 0;")
    wrap_block.append("}")
    wrap_block.append("struct GbEnt { const char* target; const char* base; "
                      "const char* sym; int tls; int size; };")
    wrap_block.append("static const GbEnt kGb[] = {")
    wrap_block.extend(gb_rows)
    if not gb_rows:
        wrap_block.append('    {"", "", "", 0, 0},')
    wrap_block.append("};")
    wrap_block.append("static void calib_gb(CaseDef* c) {")
    wrap_block.append("    for (size_t i = 0; i < sizeof(kGb) / "
                      "sizeof(kGb[0]); i++) {")
    wrap_block.append("        if (strcmp(kGb[i].target, c->target)) continue;")
    wrap_block.append("        DataEnt* e = find_data(kGb[i].sym, kGb[i].tls);")
    wrap_block.append("        if (!e) { fprintf(g_out, \"GBERR %s %s\\n\", "
                      "kGb[i].base, kGb[i].sym); continue; }")
    wrap_block.append("        const char* src = kGb[i].tls ? tls_addr(e) : "
                      "e->addr;")
    wrap_block.append("        fprintf(g_out, \"GB %s \", kGb[i].base);")
    wrap_block.append("        __try { for (int k = 0; k < kGb[i].size; k++) "
                      "fprintf(g_out, \"%02x\", (unsigned char)src[k]); } "
                      "__except (1) { }")
    wrap_block.append("        fprintf(g_out, \"\\n\");")
    wrap_block.append("    }")
    wrap_block.append("}")
    gen_wrap = "\n".join(wrap_block)

    src = BASE
    # targets section replacement
    a = src.index("// ---------------------------------------------------------------- targets")
    b = src.index("// ---------------------------------------------------------------- cases")
    src = src[:a] + gen + "\n\n" + src[b:]
    # ArgTok f64 + 16 args
    src = src.replace("struct ArgTok { char kind[8]; unsigned u; int i; };",
                      "struct ArgTok { char kind[8]; unsigned u; int i; "
                      "unsigned long long d; };")
    src = src.replace("ArgTok args[8]; int nargs;", "ArgTok args[16]; int nargs;")
    src = src.replace(
        'if (!strncmp(tok, "f32:", 4)) { strcpy(a->kind, "f32"); hexval(tok + 4, &a->u); }',
        'if (!strncmp(tok, "f64:", 4)) { strcpy(a->kind, "f64"); '
        'a->d = _strtoui64(tok + 4, 0, 16); a->u = (unsigned)a->d; }\n'
        '                else if (!strncmp(tok, "f32:", 4)) { '
        'strcpy(a->kind, "f32"); hexval(tok + 4, &a->u); }')
    # RET f64 print
    src = src.replace('if (r.has_f32) fprintf(g_out, " f32=%08x", r.f32bits);',
                      'if (r.has_f32) fprintf(g_out, " f32=%08x", r.f32bits);\n'
                      '                if (r.has_f64) fprintf(g_out, '
                      '" f64=%016I64x", r.f64bits);')
    # wrappers before call_target
    anchor = "static int call_target(CaseDef* c, CallRes* r) {"
    src = src.replace(anchor, gen_wrap + "\n\n" + anchor)
    # dispatch hook
    src = src.replace("        if (0) { }",
                      "        if (calib_call(c, r)) { } else if (0) { }")
    # GB hook
    src = src.replace("            emit_events();\n",
                      "            emit_events();\n            calib_gb(&cur);\n")
    # static rows are handled by make_staticfree.py (a unit variant
    # with `static` stripped from the row functions is linked instead).
    _ = any_static
    return src, problems


def main():
    os.makedirs(os.path.join(CALIB, "drivers"), exist_ok=True)
    all_problems = {}
    n_ok = 0
    for tag, rows in sorted(unit_syms.items()):
        cpp, problems = gen_unit(tag, rows)
        for va, why in problems:
            all_problems[va] = why
        if cpp is None:
            print("UNIT %s: no buildable rows" % tag)
            continue
        path = os.path.join(CALIB, "drivers", "driver2_calib_%s.cpp" % tag)
        open(path, "w", encoding="utf-8").write(cpp)
        n_ok += len(rows) - len(problems)
        print("UNIT %s: rows=%d problems=%d" % (tag, len(rows), len(problems)))
    json.dump(all_problems, open(os.path.join(CALIB, "driver_problems.json"),
                                 "w"), indent=0)
    print("gendriver: buildable rows=%d problems=%d" % (n_ok, len(all_problems)))


if __name__ == "__main__":
    main()
