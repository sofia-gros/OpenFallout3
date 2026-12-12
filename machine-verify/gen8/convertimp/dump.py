#!/usr/bin/env python3
"""Dump the clang-AST context of the node where adapter conversion fails.

Usage: dump.py <va> <unit> [adapter_path]
Prints the failure reason, the cursor path to the failing node, and the
failing node's details (kind, spelling, type, referenced, children,
source slice). Used to design adapter thin rules from real shapes.
"""
import importlib.util
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
GEN8 = os.path.dirname(HERE)
sys.path.insert(0, GEN8)
sys.path.insert(0, os.path.join(GEN8, "work"))


def load_adapter(path):
    spec = importlib.util.spec_from_file_location("adapter_under_test", path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules["adapter_under_test"] = mod
    spec.loader.exec_module(mod)
    return mod


def main():
    va, unit = sys.argv[1].lower(), sys.argv[2]
    apath = sys.argv[3] if len(sys.argv) > 3 else os.path.join(
        GEN8, "work", "adapter.py")
    adapter = load_adapter(apath)
    import gen
    import xindex
    from clang import cindex as C

    unit_rel, dem = gen.resolve_target(unit, va)
    owner = name = None
    dkind = None
    if dem:
        dkind = dem["kind"]
        if dkind in ("method", "ctor", "dtor"):
            owner = dem["scopes"][0] if dem["scopes"] else None
            name = owner if dkind == "ctor" else (
                "~" + (owner or "") if dkind == "dtor" else dem["name"])
        else:
            name = dem["name"]
    cands = xindex.candidate_units(va, unit, owner, name)
    if unit_rel and unit_rel not in cands:
        cands.insert(0, unit_rel)
    cu = cur = None
    for u in cands:
        try:
            c = adapter.ClangUnit(u)
        except Exception:  # noqa: BLE001
            continue
        cand = c.locate_va(va)
        if cand is None and name:
            if dkind in ("method", "ctor", "dtor") and owner:
                cand = c.methods.get((owner, name))
            elif dkind == "free":
                cand = c.free.get(name)
        if cand is not None:
            cu, cur = c, cand
            print("def_unit:", u)
            break
    if cur is None:
        print("NOT LOCATED")
        return

    conv = cu.conv
    src = open(cu.path, encoding="utf-8", errors="replace").read()
    captured = {}

    def describe(c):
        ref = c.referenced
        return {
            "kind": str(c.kind).split(".")[-1],
            "spelling": c.spelling,
            "type": c.type.spelling if c.type else None,
            "typekind": str(c.type.kind).split(".")[-1] if c.type else None,
            "referenced": (str(ref.kind).split(".")[-1] + ":" +
                           (ref.spelling or "")) if ref is not None else None,
            "children": [str(x.kind).split(".")[-1]
                         for x in c.get_children()],
            "src": src[c.extent.start.offset:c.extent.end.offset][:300],
        }

    orig_expr = adapter.Conv.expr
    orig_stmt = adapter.Conv.stmt
    path = []

    def expr(self, c):
        path.append(("expr", c))
        try:
            return orig_expr(self, c)
        except adapter.Fail:
            if "fail" not in captured:
                captured["fail"] = (list(path), c)
            raise
        finally:
            path.pop()

    def stmt(self, c):
        path.append(("stmt", c))
        try:
            return orig_stmt(self, c)
        except adapter.Fail:
            if "fail" not in captured:
                captured["fail"] = (list(path), c)
            raise
        finally:
            path.pop()

    adapter.Conv.expr = expr
    adapter.Conv.stmt = stmt
    try:
        r = cu.convert(cur)
        print("CONVERT OK:", json.dumps(
            {"ret": r["ret"], "params": r["params"]}, default=str)[:400])
        return
    except adapter.Fail as e:
        print("FAIL reason:", e.reason)
    if "fail" in captured:
        pth, fc = captured["fail"]
        print("path (outermost..innermost):")
        for tag, c in pth:
            d = describe(c)
            print("  %s %s spell=%r type=%r" % (
                tag, d["kind"], d["spelling"][:60], d["type"]))
        print("failing node:")
        print(json.dumps(describe(fc), indent=1, ensure_ascii=False))
        # also dump children details of the failing node
        for ch in fc.get_children():
            print("  child:", json.dumps(describe(ch), ensure_ascii=False))
        # parent chain via semantic parents is not available for exprs;
        # show the function extent source for context
        print("function src head:", src[cur.extent.start.offset:
                                        cur.extent.start.offset + 200])


if __name__ == "__main__":
    main()
