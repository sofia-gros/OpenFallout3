#!/usr/bin/env python3
"""Generate stubs.obj + stubmap.txt for one canon unit .obj.

Usage: mkstubs.py <unit.obj> <out_stubs.obj> <out_stubmap.txt> [lib ...]

Symbols provided by the listed .lib files (CRT / system import libs) are left
to the real libraries. Everything else the unit references becomes a stub:
functions route to the driver's event handler, data gets a BSS cell, symbols
the unit references via SECREL relocations become TLS cells, and __imp_
pointers become BSS cells the driver patches to trap stubs.
"""
import re
import sys
import coffkit


def main():
    argv = sys.argv[1:]
    force = []
    init_mgr_re = None
    while argv and argv[0].startswith("--"):
        opt = argv.pop(0)
        if opt == "--force":
            force.append(argv.pop(0))
        elif opt == "--init-mgr":
            init_mgr_re = re.compile(argv.pop(0))
        else:
            raise SystemExit("unknown option " + opt)
    unit, out_obj, out_map = argv[0], argv[1], argv[2]
    provided = set()
    for lib in argv[3:]:
        provided |= coffkit.lib_symbols(lib)
    provided -= set(force)
    defined, undefined = coffkit.obj_symbols(unit)
    # A name can appear both as an undefined reference and as a COMDAT
    # definition in the same object; the definition wins.
    undefined = sorted(set(undefined) - set(defined))
    tls_refs = coffkit.secrel_symbols(unit)
    funcs, datas, tls_datas, imps = [], [], [], []
    for name in undefined:
        if name in provided:
            continue
        if name.startswith("__imp_"):
            imps.append(name)
        elif name in tls_refs:
            tls_datas.append(name)
        elif coffkit.classify(name) == "data":
            datas.append(name)
        else:
            funcs.append(name)
    # __imp_ cells live in the data area (driver patches them to trap stubs)
    all_datas = datas + imps
    init_mgr = []
    if init_mgr_re is not None:
        init_mgr = [d for d in all_datas if init_mgr_re.search(d)]
        all_datas = [d for d in all_datas if d not in init_mgr]
    meta = coffkit.write_stubs_obj(out_obj, funcs, all_datas, tls_datas=tls_datas,
                                   init_mgr_datas=init_mgr)
    with open(out_map, "w") as fh:
        for m in meta:
            if m["kind"] in ("func", "vtbl"):
                rb = m["retbytes"]
                fh.write("F %d %s %s\n" % (m["id"], "?" if rb is None else rb, m["name"]))
            elif m["kind"] == "data":
                kind = "I" if m["name"] in imps else "D"
                fh.write("%s %d %s\n" % (kind, m["offset"], m["name"]))
            elif m["kind"] == "initmgr":
                fh.write("M - %s\n" % m["name"])
            elif m["kind"] == "tls":
                fh.write("T %d %s\n" % (m["offset"], m["name"]))
            elif m["kind"] == "anchor":
                fh.write("A bss %d\n" % m["bss_size"])
            elif m["kind"] == "anchor_tls":
                fh.write("A tls %d\n" % m["tls_size"])
    unknown = [m["name"] for m in meta if m["kind"] == "func" and m["retbytes"] is None]
    print("funcs=%d datas=%d imps=%d tls=%d retbytes_unknown=%d" %
          (len(funcs), len(datas), len(imps), len(tls_datas), len(unknown)))
    for name in unknown[:20]:
        print("  retbytes? ", name)


if __name__ == "__main__":
    main()
