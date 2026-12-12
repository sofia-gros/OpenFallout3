#!/usr/bin/env python3
"""Ensure every needed unit source exists in the harness mirror tree
(A:\\Project\\openfo3-harness\\mirror), copying from OpenFallout3-source
with a UTF-8 BOM prepended (the transformation the pilot mirror used).
Run on the PC. Usage: py mirror_units.py <calib_dir>
"""
import json
import os
import sys

CALIB = sys.argv[1]
SRC_ROOT = r"A:\Project\OpenFallout3-source"
MIRROR_ROOT = r"A:\Project\openfo3-harness\mirror"

meta = json.load(open(os.path.join(CALIB, "casemeta.json"), encoding="utf-8"))
units = sorted({m["unit"] for m in meta.values()})


def mirror_file(src, dst):
    data = open(src, "rb").read()
    if not data.startswith(b"\xef\xbb\xbf"):
        data = b"\xef\xbb\xbf" + data
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    open(dst, "wb").write(data)


n_copy = n_have = n_missing = 0
for u in units:
    rel = u.replace("/", "\\")
    src = os.path.join(SRC_ROOT, rel)
    dst = os.path.join(MIRROR_ROOT, rel)
    if not os.path.exists(src):
        print("MISSING-SOURCE", u)
        n_missing += 1
        continue
    if os.path.exists(dst):
        n_have += 1
    else:
        mirror_file(src, dst)
        n_copy += 1
    # sibling files (headers the unit includes by bare name)
    sdir = os.path.dirname(src)
    ddir = os.path.dirname(dst)
    for name in os.listdir(sdir):
        s2 = os.path.join(sdir, name)
        d2 = os.path.join(ddir, name)
        if os.path.isfile(s2) and not os.path.exists(d2):
            mirror_file(s2, d2)
            n_copy += 1
print("mirror: have=%d copied=%d missing=%d" % (n_have, n_copy, n_missing))
