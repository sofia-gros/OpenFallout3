#!/usr/bin/env python3
"""Pass-2 dem repair: recompute every driver_data dem with the gen
tree's full demangle_lite (the bundle's lite demangler misparses
multi-scope names: it drops namespace scopes and misreads the
virtual marker, which made the method drivers declare wrong
signatures and fail to link)."""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/gen"))
import demangle  # noqa: E402


def main():
    man_path = os.path.join(HERE, "regen", "manifest.jsonl")
    recs = {}
    for l in open(man_path):
        r = json.loads(l)
        recs[r["va"]] = r
    n = 0
    with open(man_path, "a") as f:
        for va, r in recs.items():
            dd = r.get("driver_data")
            if dd is None or not dd.get("symbol"):
                continue
            dem = demangle.demangle_lite(dd["symbol"])
            if dem is None or dem == dd.get("dem"):
                continue
            dd["dem"] = dem
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
            n += 1
    print("pass2 dem repairs:", n)


if __name__ == "__main__":
    main()
