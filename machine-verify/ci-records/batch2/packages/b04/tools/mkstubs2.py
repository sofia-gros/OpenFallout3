#!/usr/bin/env python3
"""Production stub generator (batch).

For each unit .obj: classify undefined symbols (functions / data / TLS /
__imp_), resolve every function stub's callee-clean byte count through
the production cascade, and emit stubs.obj + stubmap.txt + a resolution
report.

Cascade: demangle2 (trusted only when no type back-reference was used)
-> undname text (dbghelp, precomputed on the PC) -> canon source
declarations (srcdecl + sizeof) -> unresolved '?'.

Usage:
  mkstubs2.py --units units.tsv --outdir DIR [options]
  units.tsv lines: <unit.obj path>\t<tag>
Options:
  --libs a.lib,b.lib,...   provided libraries (symbols left to the libs)
  --libdirs DIR,...        take every *.lib in these dirs except CRT libs
  --watch-base 0x20000000  emit data symbols as absolutes in a watch range
  --undname-file map.tsv   name<TAB>demangled text (from undname2.exe)
  --decl-root PATH         f3_decomp tree for the declaration cascade
  --init-mgr REGEX         data symbols to place in init-manager cells
  --force NAME             force a provided symbol to be stubbed
  --emit-undname-list PATH write all names that need undname (for pass 1)
"""
import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coffkit2
import demangle2

# CRT libraries ARE provided (their leaf routines -- __ftol2_sse, vector
# iterators, alloca probe -- have defined semantics the canon code relies
# on); only harness-controlled entry points are force-stubbed.
CRT_LIBS = set()
DEFAULT_FORCE = ["_atexit"]


class Resolver:
    def __init__(self, undname_file=None, decl_root=None):
        self.und = {}
        if undname_file:
            for line in open(undname_file, encoding="utf-8", errors="replace"):
                parts = line.rstrip("\n").split("\t")
                if len(parts) == 2:
                    self.und[parts[0]] = parts[1]
        self.decl_root = decl_root
        self._idx = None
        import undname_resolve
        self._und_rb = undname_resolve.retbytes_from_demangled

    def _decl_index(self):
        if self._idx is None:
            import srcdecl
            idx = srcdecl.DeclIndex(self.decl_root)
            idx.size_index = srcdecl.ClassSizeIndex(self.decl_root)
            self._idx = idx
        return self._idx

    def resolve(self, name):
        """(retbytes|None, stage)."""
        v, tainted = demangle2.decode_retbytes2_info(name)
        if v is not None and not tainted:
            return v, "demangle2"
        if name in self.und:
            rb, _c = self._und_rb(self.und[name])
            if rb is not None:
                return rb, "undname"
        if self.decl_root:
            idx = self._decl_index()
            base, cls_hint, ns_hints = demangle2.symbol_hints(name)
            rb, _rec = idx.resolve(base, cls_hint=cls_hint,
                                   ns_hints=ns_hints, mangled=name)
            if rb is not None:
                return rb, "srcdecl"
        if v is not None:
            return v, "demangle2-tainted"
        return None, "unresolved"

    def needs_undname(self, name):
        v, tainted = demangle2.decode_retbytes2_info(name)
        return v is None or tainted


def collect_libs(libdirs, libs):
    out = list(libs or [])
    for d in libdirs or []:
        for fn in sorted(os.listdir(d)):
            if fn.lower().endswith(".lib") and fn.lower() not in CRT_LIBS:
                out.append(os.path.join(d, fn))
    return out


def process_unit(unit, tag, outdir, provided, resolver, watch_base,
                 init_mgr_re, force):
    defined, undefined = coffkit2.obj_symbols(unit)
    undefined = sorted(set(undefined) - set(defined))
    tls_refs = coffkit2.secrel_symbols(unit)
    funcs, datas, tls_datas, imps = [], [], [], []
    for name in undefined:
        if name in provided and name not in force:
            continue
        if name.startswith("__imp_"):
            imps.append(name)
        elif name in tls_refs:
            tls_datas.append(name)
        elif coffkit2.classify(name) == "data":
            datas.append(name)
        else:
            funcs.append(name)
    init_mgr = []
    if init_mgr_re is not None:
        init_mgr = [d for d in datas + imps if init_mgr_re.search(d)]
        datas = [d for d in datas if d not in init_mgr]
        imps = [d for d in imps if d not in init_mgr]
    retbytes = {}
    report = []
    for name in funcs:
        rb, stage = resolver.resolve(name)
        retbytes[name] = rb
        report.append((name, rb, stage))
    out_obj = os.path.join(outdir, "stubs_%s.obj" % tag)
    out_map = os.path.join(outdir, "stubmap_%s.txt" % tag)
    meta = coffkit2.write_stubs_obj2(
        out_obj, funcs, datas, tls_datas=tls_datas,
        init_mgr_datas=init_mgr, imps=imps, retbytes_map=retbytes,
        watch_base=watch_base)
    with open(out_map, "w") as fh:
        for m in meta:
            if m["kind"] in ("func", "vtbl"):
                rb = m["retbytes"]
                fh.write("F %d %s %s\n" % (m["id"], "?" if rb is None else rb,
                                           m["name"]))
            elif m["kind"] == "data":
                fh.write("D %d %s\n" % (m["offset"], m["name"]))
            elif m["kind"] == "imp":
                fh.write("I %d %s\n" % (m["offset"], m["name"]))
            elif m["kind"] == "initmgr":
                fh.write("M - %s\n" % m["name"])
            elif m["kind"] == "tls":
                fh.write("T %d %s\n" % (m["offset"], m["name"]))
            elif m["kind"] == "anchor":
                fh.write("A bss %d\n" % m["bss_size"])
            elif m["kind"] == "anchor_tls":
                fh.write("A tls %d\n" % m["tls_size"])
    with open(os.path.join(outdir, "resolution_%s.tsv" % tag), "w") as fh:
        for name, rb, stage in report:
            fh.write("%s\t%s\t%s\n" % (name, "?" if rb is None else rb, stage))
    from collections import Counter
    stages = Counter(s for _n, _r, s in report)
    unres = [n for n, r, _s in report if r is None]
    print("%s: funcs=%d datas=%d imps=%d tls=%d initmgr=%d stages=%s "
          "unresolved=%d" % (tag, len(funcs), len(datas), len(imps),
                             len(tls_datas), len(init_mgr), dict(stages),
                             len(unres)))
    return funcs


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--units", required=True)
    ap.add_argument("--outdir", required=True)
    ap.add_argument("--libs", default="")
    ap.add_argument("--libdirs", default="")
    ap.add_argument("--watch-base", default="")
    ap.add_argument("--undname-file", default="")
    ap.add_argument("--decl-root", default="")
    ap.add_argument("--init-mgr", default="")
    ap.add_argument("--force", action="append", default=[])
    ap.add_argument("--emit-undname-list", default="")
    args = ap.parse_args()

    os.makedirs(args.outdir, exist_ok=True)
    libdirs = [d for d in args.libdirs.split(",") if d]
    libs = [d for d in args.libs.split(",") if d]
    provided = set()
    for lib in collect_libs(libdirs, libs):
        with open(lib, "rb") as fh:
            if fh.read(8) != b"!<arch>\n":
                continue
        provided |= coffkit2.lib_symbols(lib)
    force = set(args.force) | set(DEFAULT_FORCE)
    provided -= force
    watch_base = int(args.watch_base, 0) if args.watch_base else None
    init_mgr_re = re.compile(args.init_mgr) if args.init_mgr else None
    resolver = Resolver(args.undname_file or None,
                        args.decl_root or None)
    units = []
    for line in open(args.units):
        line = line.rstrip("\n")
        if not line:
            continue
        path, tag = line.split("\t")
        units.append((path, tag))
    need_und = set()
    for path, tag in units:
        funcs = process_unit(path, tag, args.outdir, provided, resolver,
                             watch_base, init_mgr_re, force)
        if args.emit_undname_list:
            for n in funcs:
                if resolver.needs_undname(n) and n not in resolver.und:
                    need_und.add(n)
    if args.emit_undname_list:
        with open(args.emit_undname_list, "w") as fh:
            for n in sorted(need_und):
                fh.write(n + "\n")
        print("undname list: %d names" % len(need_und))


if __name__ == "__main__":
    main()
