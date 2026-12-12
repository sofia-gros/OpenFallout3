#!/usr/bin/env python3
"""Run e2e.attempt for one row in-process and print the full traceback
of any exception escaping the emit stage."""
import json
import os
import sys
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
PKG = os.path.join(HERE, "work", "pkg")
sys.path.insert(0, os.path.join(PKG, "work"))
sys.path.insert(0, PKG)

import e2e  # noqa: E402
import gen  # noqa: E402
import adapter  # noqa: E402
from emit import GenFail  # noqa: E402


def main():
    va = sys.argv[1]
    rows = [json.loads(l) for l in open(os.path.join(HERE, "data",
                                                     "delete_rows.jsonl"))]
    row = [r for r in rows if r["va"].lower() == va][0]
    e2e._worker_init("cfg")
    # replicate attempt() but let exceptions propagate with traceback
    import xindex
    nominal = row["unit"]
    unit_rel, dem = gen.resolve_target(nominal, va)
    owner = name = dkind = None
    if dem:
        dkind = dem["kind"]
        if dkind in ("method", "ctor", "dtor"):
            owner = dem["scopes"][0] if dem["scopes"] else None
            name = owner if dkind == "ctor" else (
                "~" + (owner or "") if dkind == "dtor" else dem["name"])
        else:
            name = dem["name"]
    cands = xindex.candidate_units(va, nominal, owner, name)
    if unit_rel and unit_rel not in cands:
        cands.insert(0, unit_rel)
    cu = cur = def_unit = None
    for u in cands:
        c = e2e._clang_unit(u)
        cand_cur = c.locate_va(va)
        if cand_cur is None and name:
            if dkind in ("method", "ctor", "dtor") and owner:
                cand_cur = c.methods.get((owner, name))
            elif dkind == "free":
                cand_cur = c.free.get(name)
        if cand_cur is not None:
            cu, cur, def_unit = c, cand_cur, u
            break
    conv = cu.convert(cur)
    info = gen._whole_info(def_unit)
    try:
        entry, kind, owner2, name2, _i = gen._search_entry(
            info, va, dem, None) + (info,)
    except GenFail:
        kind, owner2, name2 = e2e._cursor_key(cur)
        entry = {"ret": conv["ret"], "params": conv["params"],
                 "body_toks": [], "static": False, "init": conv["init"]}
        if kind == "free":
            info.functions[name2] = entry
        else:
            info.methods[(owner2, name2)] = entry
    em = gen.prepare_emitter(info, def_unit, e2e._img)
    em.self_va = int(va, 16)
    em.name_prefix = "g" + va
    try:
        if kind == "free":
            em.ast_bodies[("free", name2)] = conv["stmts"]
            module = em.emit_target(name2)
        else:
            em.ast_bodies[("method", owner2, name2)] = conv["stmts"]
            module = em.emit_method_target(owner2, name2)
        print("EMIT OK, module %d chars" % len(module))
    except Exception:
        traceback.print_exc()


if __name__ == "__main__":
    main()
