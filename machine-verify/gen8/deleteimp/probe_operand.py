#!/usr/bin/env python3
"""Probe: for two rows failing with 'delete of non-pointer operand',
print every CXX_DELETE_EXPR operand's clang type and the tuple type
the adapter produces for it."""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
GEN8 = os.path.dirname(HERE)
sys.path.insert(0, GEN8)
sys.path.insert(0, os.path.join(HERE, "work", "pkg", "work"))
sys.path.insert(0, os.path.join(HERE, "work", "pkg"))

import adapter  # noqa: E402
import gen  # noqa: E402
import xindex  # noqa: E402
from clang import cindex as C  # noqa: E402

TARGETS = {"00bef620", "00634870"}


def locate(row):
    va = row["va"].lower()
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
    for u in cands:
        cu = adapter.ClangUnit(u)
        cur = cu.locate_va(va)
        if cur is None and name:
            if dkind in ("method", "ctor", "dtor") and owner:
                cur = cu.methods.get((owner, name))
            elif dkind == "free":
                cur = cu.free.get(name)
        if cur is not None:
            return cu, cur
    return None, None


def main():
    rows = [json.loads(l) for l in open(os.path.join(HERE, "data",
                                                     "delete_rows.jsonl"))]
    for row in rows:
        if row["va"].lower() not in TARGETS:
            continue
        cu, cur = locate(row)
        print("== %s %s" % (row["va"], row["unit"]))
        if cur is None:
            print("  not located")
            continue
        for node in cur.walk_preorder():
            if node.kind != C.CursorKind.CXX_DELETE_EXPR:
                continue
            ch = list(node.get_children())
            toks = [t.spelling for t in node.get_tokens()][:6]
            print("  delete toks=%s nch=%d" % (toks, len(ch)))
            if ch:
                op = ch[0]
                print("    operand kind=%s type=%r typekind=%s"
                      % (op.kind.name, op.type.spelling,
                         op.type.kind.name))
                try:
                    tup = cu.conv.expr(op)
                    print("    adapter tuple head=%r" % (tup[0],))
                    print("    adapter tuple=%s" % (repr(tup)[:200],))
                except Exception as e:  # noqa: BLE001
                    print("    adapter expr failed: %s" % (e,))


if __name__ == "__main__":
    main()
