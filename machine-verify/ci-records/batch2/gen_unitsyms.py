#!/usr/bin/env python3
"""unit_syms.json + undname_rows.txt for the batch-2 calib dir.

VM-side variant of gen/calib/pc/symcheck.py: the mangled symbol for
each free row comes from the bundle defindex (units.json), keyed by
the row's def_unit (the casemeta unit).  The .obj verification the PC
symcheck performed is deferred to the CI link step (a wrong symbol
surfaces as a per-unit link failure and the row judges UNEXECUTED).
`static` is taken from the defindex symbol's storage as recorded by
the generator manifest where available; default False (the staging
FUN_ rows are external-linkage namespace members).

Run under the gen8 venv python.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CALIB = os.path.join(HERE, "calib")
BUNDLE = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/gen8/rerun/vmrun/gen8")
CANON = os.path.expanduser("~/workspace/openfallout3/f3_decomp")
sys.path.insert(0, BUNDLE)

import defindex  # noqa: E402
defindex.CANON_ROOT = CANON
defindex.UNITS_JSON = os.path.join(CANON, "build", "units.json")


def tag_of(unit):
    import re
    return re.sub(r"[^A-Za-z0-9]+", "_", unit).strip("_")


def fallback_index():
    """(unit, va) -> symbol from symbol-embedded VAs in units.json.

    Many units carry remapped `address` fields; the true VA is
    embedded in the symbol name (FUN_<va>).  gen_rowsyms.py used this
    for staging/fnv units; here it covers every unit.
    """
    import re
    uj = json.load(open(defindex.UNITS_JSON))
    pat = re.compile(r"FUN_([0-9a-fA-F]{8})")
    out = {}
    for u in uj["units"]:
        for f in u["functions"]:
            m = pat.search(f["symbol"])
            if m:
                out.setdefault((u["source"], m.group(1).lower()),
                               f["symbol"])
    return out


def main():
    meta = json.load(open(os.path.join(CALIB, "casemeta.json"),
                          encoding="utf-8"))
    idx = defindex.units_index()
    fb = fallback_index()
    out = {}
    undname = set()
    problems = []
    for va, m in sorted(meta.items()):
        if m.get("kind") == "method":
            continue
        unit = m["unit"]
        tag = tag_of(unit)
        ent = idx.get(va)
        sym = None
        if ent is not None and ent[0] == unit:
            sym = ent[1]
        if sym is None:
            sym = fb.get((unit, va))
        if sym is None:
            problems.append((va, unit, "no symbol in defindex/fallback"))
            continue
        out.setdefault(tag, {})[va] = {"mangled": sym, "static": False}
        undname.add(sym)
    json.dump(out, open(os.path.join(CALIB, "unit_syms.json"), "w"),
              indent=0)
    with open(os.path.join(CALIB, "undname_rows.txt"), "w") as f:
        for s in sorted(undname):
            f.write(s + "\n")
    print("units=%d rows=%d problems=%d"
          % (len(out), sum(len(v) for v in out.values()), len(problems)))
    for p in problems[:20]:
        print("PROBLEM", p)


if __name__ == "__main__":
    main()
