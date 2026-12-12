#!/usr/bin/env python3
"""Patch the GB table into each generated method driver.

Reads gb_tables.json (from resolve_sets_tl.py) and the combined
casemeta.json in the PC calib dir, and for every method unit replaces
the // __CALIB_GB_TABLE__ marker in drivers_m/driver_m_<tag>.cpp with
the concrete GbEntM table (one entry per candidate stub cell).

Usage: py patch_gb.py <calib_dir>
"""
import json
import os
import re
import sys

CALIB = sys.argv[1]
meta = json.load(open(os.path.join(CALIB, "casemeta_m.json"), encoding="utf-8"))
gbt = json.load(open(os.path.join(CALIB, "gb_tables.json"), encoding="utf-8"))


def tag_of(unit):
    return re.sub(r"[^A-Za-z0-9]+", "_", unit).strip("_")


def main():
    by_tag = {}
    for va, m in meta.items():
        if m.get("kind") == "method":
            by_tag.setdefault(tag_of(m["unit"]), []).append(va)
    n = 0
    for tag, vas in sorted(by_tag.items()):
        path = os.path.join(CALIB, "drivers_m", "driver_m_%s.cpp" % tag)
        if not os.path.exists(path):
            continue
        src = open(path).read()
        if "__CALIB_GB_TABLE__" not in src:
            print("WARN no marker:", path)
            continue
        rows = []
        for va in vas:
            for ent in gbt.get(va, []):
                if "unresolved" in ent:
                    continue
                rows.append('    {"M%s", "%s", "%s", %d, %d},'
                            % (va, ent["sym"], ent["name"], ent["size"],
                               1 if ent["tls"] else 0))
        if not rows:
            rows = ['    {"", "", "", 0, 0},  // no resolved globals']
        table = ("struct GbEntM { const char* target; const char* sym; "
                 "const char* key; int size; int tls; };\n"
                 "static const GbEntM GB_TABLE_M[] = {\n"
                 + "\n".join(rows) + "\n};")
        src = src.replace("// __CALIB_GB_TABLE__", table)
        open(path, "w").write(src)
        n += 1
        print(tag, "entries:", len(rows))
    print("patched drivers:", n)


if __name__ == "__main__":
    main()
