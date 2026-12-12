#!/usr/bin/env python3
"""rowsyms.json for the sampled rows: va -> {unit (nominal), symbol}.

The symbol comes from the bundle defindex (units.json), the unit from
the full-run row (the nominal unit the generator used). Consumed by
the PC free-row chain (gen_cmds.py / symcheck.py).
Run under the gen8 venv python.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
BUNDLE = os.path.join(HERE, "work", "machine-verify", "gen8")
BROOT = os.path.join(HERE, "work")
sys.path.insert(0, BUNDLE)
import defindex  # noqa: E402
defindex.CANON_ROOT = os.path.join(BROOT, "f3_decomp")
defindex.UNITS_JSON = os.path.join(BROOT, "f3_decomp", "build", "units.json")


def main():
    sample = json.load(open(os.path.join(HERE, "sample.json")))["rows"]
    idx = defindex.units_index()
    # Fallback index for the staging/fnv units: their units.json
    # function entries carry remapped addresses, but the mangled
    # symbol embeds the original VA in the function name
    # (?FUN_<va>@@... / ?FUN_<va>@<cls>@@...). Keyed by (unit, va).
    import re as _re
    uj = json.load(open(defindex.UNITS_JSON))
    emb = {}
    emb_by_va = {}
    for u in uj["units"]:
        for f in u["functions"]:
            sym = f.get("symbol") or ""
            m = _re.match(r"\?FUN_([0-9a-f]{8})@", sym)
            if m:
                emb.setdefault((u["source"], m.group(1)), sym)
                emb_by_va.setdefault(m.group(1), set()).add(sym)
    out = {}
    missing = []
    n_emb = 0
    for r in sample:
        ent = idx.get(r["va"])
        if ent is not None and ent[1]:
            out[r["va"]] = {"unit": r["unit"], "mangled": ent[1]}
            continue
        sym = emb.get((r["def_unit"], r["va"]))
        if not sym:
            cands = emb_by_va.get(r["va"], set())
            if len(cands) == 1:
                sym = next(iter(cands))
        if sym:
            out[r["va"]] = {"unit": r["unit"], "mangled": sym}
            n_emb += 1
            continue
        # symcheck.py falls back to a FUN_<va> name search in the obj
        out[r["va"]] = {"unit": r["unit"], "mangled": None}
        missing.append(r["va"])
    json.dump(out, open(os.path.join(HERE, "rowsyms.json"), "w"), indent=0)
    print("rowsyms:", len(out), "via embedded-va:", n_emb,
          "missing (obj fallback):", missing)


if __name__ == "__main__":
    main()
