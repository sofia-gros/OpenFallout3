#!/usr/bin/env python3
"""Verify each row's mangled symbol is defined in its unit .obj.

Inputs (in calib dir): rowsyms.json, casemeta.json, units.tsv
(obj path <TAB> tag; casemeta unit -> tag via the case-file key rule).
For rows missing from defindex (rowsyms mangled=null), fall back to a
unique defined symbol whose base name is FUN_<va>.
Outputs: unit_syms.json {tag: {va: mangled}}, undname_rows.txt.
Run on the PC (needs the .obj files). Usage: py symcheck.py <calib_dir>
"""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import struct  # noqa: E402

import coffkit2  # noqa: E402


def all_defined(path):
    """All defined symbols {name: storage class} (static functions
    included — several canon rows are `static` in their unit).
    IMAGE_SYM_CLASS_STATIC == 3."""
    data = open(path, "rb").read()
    _m, _n, _ts, sym_off, n_syms, _o, _c = struct.unpack_from(
        "<HHIIIHH", data, 0)
    strtab_off = sym_off + n_syms * 18
    out = {}
    for name, _value, section, _typ, sclass in coffkit2._coff_names(
            data, sym_off, n_syms, strtab_off):
        if section != 0:  # IMAGE_SYM_UNDEFINED == 0
            out[name] = sclass
    return out

CALIB = sys.argv[1]
rowsyms = json.load(open(os.path.join(CALIB, "rowsyms.json")))
meta = json.load(open(os.path.join(CALIB, "casemeta.json")))


def unit_key(unit):
    return re.sub(r"[^A-Za-z0-9]+", "_", unit).strip("_")


tag_of_unit = {}
for line in open(os.path.join(CALIB, "units.tsv")):
    path, tag = line.rstrip("\n").split("\t")
    tag_of_unit[tag] = path

unit_of_tag = {}
for m in meta.values():
    unit_of_tag[unit_key(m["unit"])] = m["unit"]

out = {}
problems = []
undname = set()
for tag, obj in sorted(tag_of_unit.items()):
    defined = all_defined(obj)
    rows = {}
    for va, m in meta.items():
        if unit_key(m["unit"]) != tag:
            continue
        mangled = rowsyms[va]["mangled"]
        if mangled:
            if mangled in defined:
                rows[va] = {"mangled": mangled,
                            "static": defined[mangled] == 3}
            else:
                problems.append((va, tag, "defindex symbol not defined in obj"))
                continue
        else:
            cands = [s for s in defined
                     if s.lstrip("?").split("@")[0] == "FUN_" + va]
            if len(cands) == 1:
                rows[va] = {"mangled": cands[0],
                            "static": defined[cands[0]] == 3}
            else:
                problems.append((va, tag, "fallback candidates=%d" % len(cands)))
                continue
        undname.add(rows[va]["mangled"])
    out[tag] = rows

json.dump(out, open(os.path.join(CALIB, "unit_syms.json"), "w"), indent=0)
with open(os.path.join(CALIB, "undname_rows.txt"), "w") as f:
    for s in sorted(undname):
        f.write(s + "\n")
print("units=%d rows-verified=%d problems=%d" %
      (len(out), sum(len(v) for v in out.values()), len(problems)))
for p in problems:
    print("PROBLEM", p[0], p[1], p[2])
