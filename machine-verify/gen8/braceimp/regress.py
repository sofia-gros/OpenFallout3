#!/usr/bin/env python3
"""Regression check: for production-ok rows, the patched adapter must
produce byte-identical conversion tuples to the baseline adapter.

Usage: regress.py <rows.jsonl> <out.txt>
Compares repr() of the convert dict (ret/params/stmts/init) per row.
"""
import importlib.util
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
GEN8 = os.path.dirname(HERE)
sys.path.insert(0, GEN8)
sys.path.insert(0, os.path.join(GEN8, "work"))
import driver  # noqa: E402


def load_adapter(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


def main():
    rows = [json.loads(l) for l in open(sys.argv[1], encoding="utf-8")]
    out = open(sys.argv[2], "w", encoding="utf-8")
    base = load_adapter(os.path.join(GEN8, "convertimp", "work", "adapter.py"), "ad_base")
    pat = load_adapter(os.path.join(os.path.dirname(HERE), "braceimp", "work", "adapter.py"), "ad_pat")
    import gen
    import xindex
    units = {}

    def get_unit(mod, u):
        key = (mod.__name__, u)
        if key not in units:
            try:
                units[key] = mod.ClangUnit(u)
            except Exception:  # noqa: BLE001
                units[key] = None
        return units[key]

    def locate(mod, row):
        va = row["va"].lower()
        nominal = row["unit"]
        try:
            unit_rel, dem = gen.resolve_target(nominal, va)
        except Exception:  # noqa: BLE001
            return None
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
        cands = xindex.candidate_units(va, nominal, owner, name)
        if unit_rel and unit_rel not in cands:
            cands.insert(0, unit_rel)
        for u in cands:
            c = get_unit(mod, u)
            if c is None:
                continue
            cur = c.locate_va(va)
            if cur is None and name:
                if dkind in ("method", "ctor", "dtor") and owner:
                    cur = c.methods.get((owner, name))
                elif dkind == "free":
                    cur = c.free.get(name)
            if cur is not None:
                return c, cur
        return None

    same = diff = fail = 0
    for row in rows:
        res = []
        for mod in (base, pat):
            loc = locate(mod, row)
            if loc is None:
                res.append("NOLOC")
                continue
            cu, cur = loc
            try:
                r = cu.convert(cur)
                res.append(repr((r["ret"], r["params"], r["stmts"],
                                 r["init"])))
            except Exception as e:  # noqa: BLE001
                res.append("FAIL %s" % getattr(e, "reason", e))
        if res[0].startswith("FAIL") or res[1].startswith("FAIL"):
            verdict = "FAIL"
            fail += 1
        elif res[0] == res[1]:
            verdict = "SAME"
            same += 1
        else:
            verdict = "DIFF"
            diff += 1
        out.write("%s %s %s\n" % (row["va"], row["unit"], verdict))
        out.flush()
        print("%s %s" % (row["va"], verdict), flush=True)
    print("SAME=%d DIFF=%d FAIL=%d" % (same, diff, fail), flush=True)
    out.close()


if __name__ == "__main__":
    main()
