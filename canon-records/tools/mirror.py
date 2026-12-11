#!/usr/bin/env python3
"""CI variant of gen/calib/pc/mirror_units.py for a single unit:
copy the unit source and its sibling files from the f3_decomp
checkout into a mirror tree, prepending a UTF-8 BOM where missing
(the transformation the pilot mirror used; VS2005 cl.exe reads
BOM-less sources in the system codepage, which mangles the canon
sources' non-ASCII comments).

Usage: mirror.py <f3_decomp_root> <mirror_root> <unit relpath>
  e.g. mirror.py C:\\ws\\f3_decomp .\\mirror src\\f3staging\\f3blk_00460000_o2.cpp
"""
import os
import sys


def mirror_file(src, dst):
    data = open(src, "rb").read()
    if not data.startswith(b"\xef\xbb\xbf"):
        data = b"\xef\xbb\xbf" + data
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    open(dst, "wb").write(data)


def main():
    decomp, mirror_root, rel = sys.argv[1], sys.argv[2], sys.argv[3]
    src = os.path.join(decomp, rel)
    if not os.path.exists(src):
        print("MISSING-SOURCE", rel)
        return 1
    n = 0
    mirror_file(src, os.path.join(mirror_root, rel))
    n += 1
    sdir = os.path.dirname(src)
    ddir = os.path.dirname(os.path.join(mirror_root, rel))
    for name in os.listdir(sdir):
        s2 = os.path.join(sdir, name)
        d2 = os.path.join(ddir, name)
        if os.path.isfile(s2) and not os.path.exists(d2):
            mirror_file(s2, d2)
            n += 1
    # Canon units include headers by paths relative to their own
    # location (e.g. "../../include/layout_support.h" from
    # src/f3staging/), which land in <mirror>/include/.  Mirror the
    # whole include tree so those resolve inside the mirror.
    inc_src = os.path.join(decomp, "include")
    if os.path.isdir(inc_src):
        for root, _dirs, names in os.walk(inc_src):
            for name in names:
                s2 = os.path.join(root, name)
                d2 = os.path.join(mirror_root,
                                  os.path.relpath(s2, decomp))
                if not os.path.exists(d2):
                    mirror_file(s2, d2)
                    n += 1
    print("mirror: copied=%d" % n)
    return 0


if __name__ == "__main__":
    sys.exit(main())
