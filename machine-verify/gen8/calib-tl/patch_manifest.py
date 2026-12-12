#!/usr/bin/env python3
"""Patch regen manifest records with symbols recovered by findsym.

For every va in rowsyms_patch.json (fetched back from the PC), append
an updated manifest record whose driver_data carries the symbol and
its demangle_lite dict. Consumers read the manifest into a dict keyed
by va, so the appended record wins.
Run under the gen8 venv python.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
BUNDLE = os.path.join(HERE, "work", "machine-verify", "gen8")
sys.path.insert(0, BUNDLE)
import demangle  # noqa: E402


def main():
    patch = {}
    if os.path.exists(os.path.join(HERE, "rowsyms_patch.json")):
        patch.update(json.load(open(os.path.join(HERE, "rowsyms_patch.json"))))
    rowsyms = json.load(open(os.path.join(HERE, "rowsyms.json")))
    man_path = os.path.join(HERE, "regen", "manifest.jsonl")
    recs = {}
    for l in open(man_path):
        r = json.loads(l)
        recs[r["va"]] = r
    for va, r in recs.items():
        dd = r.get("driver_data")
        if dd is not None and dd.get("dem") is None and va in rowsyms and rowsyms[va].get("mangled"):
            patch.setdefault(va, {"symbol": rowsyms[va]["mangled"]})
    n = 0
    with open(man_path, "a") as f:
        for va, ent in patch.items():
            r = recs.get(va)
            if r is None or r.get("driver_data") is None:
                continue
            if r["driver_data"].get("dem") is not None:
                continue
            sym = ent["symbol"]
            dem = demangle.demangle_lite(sym) if sym else None
            if dem is None:
                print("demangle failed:", va, sym)
                continue
            r["driver_data"]["symbol"] = sym
            r["driver_data"]["dem"] = dem
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
            n += 1
    print("patched manifest records:", n)


if __name__ == "__main__":
    main()
