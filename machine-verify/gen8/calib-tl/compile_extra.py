#!/usr/bin/env python3
"""Compile extra units needed by findsym (def units of rows that are
not in casemeta). Mirrors the source (UTF-8 BOM) and compiles with the
same flags as units.cmd.
Usage: py compile_extra.py <calib_dir> <units.txt>
"""
import os
import re
import subprocess
import sys

CALIB = sys.argv[1]
SRC = r"A:\Project\OpenFallout3-source"
MIRROR = r"A:\Project\openfo3-harness\mirror"
ROOT = r"A:\Project\openfo3-harness"
env = dict(os.environ)
env["PATH"] = os.path.join(ROOT, "vs2005", "VC", "bin") + ";" + env["PATH"]
env["INCLUDE"] = ";".join([os.path.join(ROOT, "vs2005", "VC", "include"),
                           os.path.join(ROOT, "vs2005", "SDK", "Include")])
env["LIB"] = ";".join([os.path.join(ROOT, "vs2005", "VC", "lib"),
                       os.path.join(ROOT, "vs2005", "SDK", "Lib")])


def tag_of(unit):
    return re.sub(r"[^A-Za-z0-9]+", "_", unit).strip("_")


def main():
    units = [l.strip() for l in open(sys.argv[2]) if l.strip()]
    for unit in units:
        rel = unit.replace("/", "\\")
        src = os.path.join(SRC, rel)
        dst = os.path.join(MIRROR, rel)
        if not os.path.exists(dst):
            data = open(src, "rb").read()
            if not data.startswith(b"\xef\xbb\xbf"):
                data = b"\xef\xbb\xbf" + data
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            open(dst, "wb").write(data)
        obj = os.path.join(CALIB, "objs", tag_of(unit) + ".obj")
        if os.path.exists(obj):
            print("HAVE", tag_of(unit))
            continue
        cl = os.path.join(ROOT, "vs2005", "VC", "bin", "cl.exe")
        cmd = [cl, "/nologo", "/c", "/MT", "/O2", "/GS", "/EHsc", "/Gy",
               "/I" + os.path.join(SRC, "include"), dst, "/Fo" + obj]
        rc = subprocess.call(cmd, env=env,
                             stdout=subprocess.DEVNULL,
                             stderr=subprocess.DEVNULL)
        print("COMPILE", tag_of(unit), "rc=", rc)


if __name__ == "__main__":
    main()
