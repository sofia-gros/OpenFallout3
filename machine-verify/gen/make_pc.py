#!/usr/bin/env python3
"""Prepare the PC-side judgment run for the method sample.

Reads out/m/sample.json and writes into out/m/pc/:
  mirror/<unit path>   BOM-prefixed copies of the sample units
  phaseA.cmd           compile every unit -> obj\\<base>.obj
  phaseB.cmd           compile drivers, link, run -> results_canon_<tag>.txt
PC layout: A:\\Project\\openfo3-genpilot\\genm\\ (own subfolder; the
genpilot root is used by other lanes). VS2005 is borrowed from
A:\\Project\\openfo3-harness\\vs2005.
"""
import json
import os

GEN_DIR = os.path.dirname(os.path.abspath(__file__))
M = os.path.join(GEN_DIR, "out", "m")
PC = os.path.join(M, "pc")
SRC_ROOT = os.path.expanduser("~/workspace/openfallout3/f3_decomp")
ROOT = r"A:\Project\openfo3-genpilot\genm"
VS = r"A:\Project\openfo3-harness\vs2005"
SRC = r"A:\Project\OpenFallout3-source"

ENV = """@echo off
set ROOT=%s
set VS=%s
set SRC=%s
set PATH=%%VS%%\\VC\\bin;%%PATH%%
set INCLUDE=%%VS%%\\VC\\include;%%VS%%\\SDK\\Include
set LIB=%%VS%%\\VC\\lib;%%VS%%\\SDK\\Lib
cd /d %%ROOT%%
""" % (ROOT, VS, SRC)


def main():
    man = json.load(open(os.path.join(M, "sample.json")))
    units = {}
    for r in man["rows"]:
        units.setdefault(r["unit"], r["tag"])
    os.makedirs(PC, exist_ok=True)
    a = [ENV]
    for unit, tag in sorted(units.items()):
        base = os.path.basename(unit)
        rel = unit.replace("/", "\\")
        dst = os.path.join(PC, "mirror", unit)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        data = open(os.path.join(SRC_ROOT, unit), "rb").read()
        if not data.startswith(b"\xef\xbb\xbf"):
            data = b"\xef\xbb\xbf" + data
        open(dst, "wb").write(data)
        a.append("cl /nologo /c /MT /O2 /GS /EHsc /Gy /I%%SRC%%\\include "
                 "%%ROOT%%\\mirror\\%s /Fo%%ROOT%%\\obj\\%s"
                 % (rel, base.replace(".cpp", ".obj")))
        a.append("echo UNIT %s EXIT=%%ERRORLEVEL%%" % tag)
    open(os.path.join(PC, "phaseA.cmd"), "w", newline="\r\n").write(
        "\r\n".join(a) + "\r\n")
    b = [ENV]
    for unit, tag in sorted(units.items()):
        base = os.path.basename(unit).replace(".cpp", ".obj")
        b.append("cl /nologo /c /MT /O2 /EHsc driver_m_%s.cpp "
                 "/Fodriver_m_%s.obj" % (tag, tag))
        b.append("echo DRV %s EXIT=%%ERRORLEVEL%%" % tag)
        b.append("link /nologo /OUT:driver_m_%s.exe driver_m_%s.obj "
                 "obj\\%s stubs_%s.obj" % (tag, tag, base, tag))
        b.append("echo LINK %s EXIT=%%ERRORLEVEL%%" % tag)
        b.append("driver_m_%s.exe stubmap_%s.txt cases_m_%s.txt "
                 "results_canon_%s.txt 2> err_%s.txt"
                 % (tag, tag, tag, tag, tag))
        b.append("echo RUN %s EXIT=%%ERRORLEVEL%%" % tag)
    open(os.path.join(PC, "phaseB.cmd"), "w", newline="\r\n").write(
        "\r\n".join(b) + "\r\n")
    print("units:", len(units))
    for u, t in sorted(units.items()):
        print(t, u)


if __name__ == "__main__":
    main()
