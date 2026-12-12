#!/usr/bin/env python3
"""Build static-free variants of units that contain `static` row
functions (internal linkage cannot be called from a separate driver
obj). For each such unit: copy the mirror source to units_sf/ with the
`static` keyword stripped from the row functions' declaration /
definition lines (linkage only; bodies byte-identical). Emits
sf_units.tsv (obj path <TAB> tag) for the sf compile + driver link.
Usage: py make_staticfree.py <calib_dir>
"""
import json
import os
import re
import sys

CALIB = sys.argv[1]
MIRROR = r"A:\Project\openfo3-harness\mirror"
meta = json.load(open(os.path.join(CALIB, "casemeta.json"), encoding="utf-8"))
unit_syms = json.load(open(os.path.join(CALIB, "unit_syms.json")))


def tag_of(unit):
    return re.sub(r"[^A-Za-z0-9]+", "_", unit).strip("_")


def main():
    os.makedirs(os.path.join(CALIB, "units_sf"), exist_ok=True)
    os.makedirs(os.path.join(CALIB, "obj_sf"), exist_ok=True)
    out = []
    for tag, rows in sorted(unit_syms.items()):
        statics = [va for va, i in rows.items() if i["static"]]
        if not statics:
            continue
        unit = meta[statics[0]]["unit"]
        src_path = os.path.join(MIRROR, unit.replace("/", "\\"))
        text = open(src_path, encoding="utf-8", errors="replace").read()
        n_stripped = 0
        for va in statics:
            # `static` may precede or follow __declspec on the line
            pat = re.compile(r"^([^\n]*?)\bstatic\s+"
                             r"(?=[^\n]*\bFUN_%s\s*\()" % va, re.M)
            text, n = pat.subn(r"\1", text)
            n_stripped += n
        dst = os.path.join(CALIB, "units_sf", os.path.basename(unit))
        open(dst, "w", encoding="utf-8").write(text)
        obj = os.path.join(CALIB, "obj_sf",
                           os.path.basename(unit)[:-4] + ".obj")
        out.append((obj, tag))
        print("staticfree %s: rows=%s stripped=%d" % (tag, statics, n_stripped))
    with open(os.path.join(CALIB, "sf_units.tsv"), "w") as f:
        for obj, tag in out:
            f.write("%s\t%s\n" % (obj, tag))
    print("staticfree units:", len(out))


if __name__ == "__main__":
    main()
