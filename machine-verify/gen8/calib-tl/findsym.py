#!/usr/bin/env python3
"""Recover mangled symbols for rows missing from the units index.

For each row in rowsyms_missing.json, scan the DEFINED symbols of its
definition unit's compiled obj and pick the function symbol whose
mangled name embeds the row's identity:
  free   ?FUN_<va>@@...            (or ?<name>@@... with name match)
  method ?FUN_<va>@<owner>@@...   (or ?<name>@<owner>@@...)
  ctor   ??0<owner>@@... / ??0FUN_<va>...
  dtor   ??1<owner>@@... / ??1FUN_<va>...
Exactly one candidate must match, else the row stays missing.
Usage: py findsym.py <calib_dir>   (needs coffkit2.py alongside)
"""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coffkit2  # noqa: E402

CALIB = sys.argv[1]


def tag_of(unit):
    return re.sub(r"[^A-Za-z0-9]+", "_", unit).strip("_")


def candidates(symbols, row):
    va, kind = row["va"], row["kind"]
    name, owner = row.get("name") or "", row.get("owner") or ""
    out = []
    for s in symbols:
        if kind == "free":
            if s.startswith("?FUN_%s@@" % va) or \
                    (name and s.startswith("?%s@@" % name)):
                out.append(s)
        elif kind == "method":
            if s.startswith("?FUN_%s@" % va) or \
                    (name and owner and
                     s.startswith("?%s@%s@@" % (name, owner))):
                out.append(s)
        elif kind == "ctor":
            if s.startswith("??0FUN_%s" % va) or \
                    (owner and s.startswith("??0%s@@" % owner)):
                out.append(s)
        elif kind == "dtor":
            if s.startswith("??1FUN_%s" % va) or \
                    (owner and s.startswith("??1%s@@" % owner)):
                out.append(s)
    return sorted(set(out))


def main():
    missing = json.load(open(os.path.join(CALIB, "rowsyms_missing.json"),
                             encoding="utf-8"))
    by_unit = {}
    for row in missing:
        by_unit.setdefault(row["def_unit"], []).append(row)
    found, still = {}, []
    for unit, rows in sorted(by_unit.items()):
        obj = os.path.join(CALIB, "objs", tag_of(unit) + ".obj")
        if not os.path.exists(obj):
            for row in rows:
                still.append({**row, "why": "unit obj missing"})
            continue
        defined, _undef = coffkit2.obj_symbols(obj)
        for row in rows:
            cands = candidates(defined, row)
            if len(cands) == 1:
                found[row["va"]] = {"unit": row["unit"], "symbol": cands[0]}
            else:
                still.append({**row, "why": "candidates=%d %s"
                              % (len(cands), cands[:4])})
    json.dump(found, open(os.path.join(CALIB, "rowsyms_patch.json"), "w"),
              indent=0)
    json.dump(still, open(os.path.join(CALIB, "rowsyms_still.json"), "w"),
              indent=1, ensure_ascii=False)
    print("findsym: found", len(found), "still missing", len(still))


if __name__ == "__main__":
    main()
