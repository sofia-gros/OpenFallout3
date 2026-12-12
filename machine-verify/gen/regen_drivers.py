#!/usr/bin/env python3
"""Regenerate only the canon drivers for the current sample.

The sample's case files (out/m/cases_m_<tag>.txt) define the row set;
this script re-resolves each row, attaches its units.json symbol, and
rebuilds driver_m_<tag>.cpp with the current build_m code (MSVC
signature decoder declarations). Used to iterate on driver generation
without re-running the full sample selection.
"""
import glob
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build_m  # noqa: E402
import defindex  # noqa: E402
import gen  # noqa: E402
import extract  # noqa: E402

GEN_DIR = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(GEN_DIR, "out", "m")
img = extract.Image()


def main():
    only = set(sys.argv[1:])
    units = {}
    for path in sorted(glob.glob(os.path.join(OUT, "cases_m_*.txt"))):
        tag = os.path.basename(path)[len("cases_m_"):-len(".txt")]
        if only and tag not in only:
            continue
        for line in open(path):
            if line.startswith("ROW "):
                va = line.split()[1]
                units.setdefault(tag, []).append(va)
    idx = defindex.units_index()
    manifest = {"rows": []}
    for tag, vas in sorted(units.items()):
        tis = []
        for va in vas:
            unit, sym = idx.get(va, (None, ""))
            if unit is None:
                print("no unit for", va)
                continue
            _text, _em, ti = gen.transpile_target(unit, va, img)
            ti = dict(ti)
            ti["va"] = va
            if sym:
                ti["symbol"] = sym
            tis.append(ti)
            manifest["rows"].append({
                "va": va, "unit": unit, "kind": ti["kind"],
                "owner": ti["owner"], "name": ti["name"],
                "static": bool(ti["entry"].get("static")), "tag": tag})
        drv = build_m.build_driver(tis)
        open(os.path.join(OUT, "driver_m_%s.cpp" % tag), "w").write(drv)
        print("driver", tag, "rows", len(tis))
    if not only:
        json.dump(manifest, open(os.path.join(OUT, "sample.json"), "w"),
                  indent=1)
    print("manifest rows:", len(manifest["rows"]))


if __name__ == "__main__":
    main()
