#!/usr/bin/env python3
"""Generate the .cmd build/run scripts for the calibration harness.

units.tsv (obj path <TAB> tag) and casemeta.json drive units.cmd
(compile every missing unit obj from the mirror). After gendriver,
drivers.cmd compiles+links every driver2_calib_<tag>.cpp and run.cmd
executes all drivers and the Rust harness.
Usage: py gen_cmds.py <calib_dir> units|drivers|run
"""
import glob
import json
import os
import re
import sys

CALIB = sys.argv[1]
MODE = sys.argv[2]
HARNESS = r"A:\Project\openfo3-harness"
SRC = r"A:\Project\OpenFallout3-source"

ENV = """@echo off
set ROOT=A:\\Project\\openfo3-harness
set PATH=%ROOT%\\vs2005\\VC\\bin;%PATH%
set INCLUDE=%ROOT%\\vs2005\\VC\\include;%ROOT%\\vs2005\\SDK\\Include
set LIB=%ROOT%\\vs2005\\VC\\lib;%ROOT%\\vs2005\\SDK\\Lib
"""

meta = json.load(open(os.path.join(CALIB, "casemeta.json"), encoding="utf-8"))
unit_of_tag = {}
for m in meta.values():
    tag = re.sub(r"[^A-Za-z0-9]+", "_", m["unit"]).strip("_")
    unit_of_tag[tag] = m["unit"]

units = []
for line in open(os.path.join(CALIB, "units.tsv")):
    path, tag = line.rstrip("\n").split("\t")
    units.append((tag, path))

if MODE == "units":
    lines = [ENV]
    for tag, obj in units:
        unit = unit_of_tag[tag]
        cpp = os.path.join(HARNESS, "mirror", unit.replace("/", "\\"))
        lines.append('if not exist "%s" (' % obj)
        lines.append('  echo COMPILE %s' % tag)
        lines.append('  cl /nologo /c /MT /O2 /GS /EHsc /Gy /I%s\\include '
                     '"%s" /Fo"%s"' % (SRC, cpp, obj))
        lines.append('  echo EXIT_%s=%%ERRORLEVEL%%' % tag)
        lines.append(')')
    open(os.path.join(CALIB, "units.cmd"), "w").write("\r\n".join(lines) + "\r\n")
    print("units.cmd written:", len(units))
elif MODE == "sf":
    lines = [ENV]
    for line in open(os.path.join(CALIB, "sf_units.tsv")):
        obj, tag = line.rstrip("\n").split("\t")
        cpp = os.path.join(CALIB, "units_sf", os.path.basename(
            unit_of_tag[tag]).replace("/", "\\"))
        mdir = os.path.join(HARNESS, "mirror",
                            os.path.dirname(unit_of_tag[tag]).replace("/", "\\"))
        lines.append('if not exist "%s" (' % obj)
        lines.append('  echo COMPILE_SF %s' % tag)
        lines.append('  cl /nologo /c /MT /O2 /GS /EHsc /Gy /I%s\\include '
                     '/I"%s" "%s" /Fo"%s"' % (SRC, mdir, cpp, obj))
        lines.append('  echo SEXIT_%s=%%ERRORLEVEL%%' % tag)
        lines.append(')')
    open(os.path.join(CALIB, "sf.cmd"), "w").write("\r\n".join(lines) + "\r\n")
    print("sf.cmd written")
elif MODE == "drivers":
    sf_obj = {}
    sf_path = os.path.join(CALIB, "sf_units.tsv")
    if os.path.exists(sf_path):
        for line in open(sf_path):
            o, t = line.rstrip("\n").split("\t")
            sf_obj[t] = o
    lines = [ENV, "cd /d " + CALIB]
    SDK = ("kernel32.lib user32.lib gdi32.lib advapi32.lib shell32.lib "
           "ole32.lib uuid.lib winmm.lib ws2_32.lib")
    for cpp in sorted(glob.glob(os.path.join(CALIB, "drivers",
                                             "driver2_calib_*.cpp"))):
        tag = os.path.basename(cpp)[len("driver2_calib_"):-len(".cpp")]
        obj = sf_obj.get(tag, dict(units)[tag])
        base = os.path.join(CALIB, "drivers", "driver2_calib_%s" % tag)
        stubs = os.path.join(CALIB, "stubs", "stubs_%s.obj" % tag)
        objs = '"%s.obj" "%s" "%s"' % (base, obj, stubs)
        lines.append("echo BUILDDRV %s" % tag)
        lines.append('cl /nologo /c /MT /O2 /EHsc "%s" /Fo"%s.obj"' % (cpp, base))
        lines.append("echo CEXIT_%s=%%ERRORLEVEL%%" % tag)
        lines.append('if exist "%s.exe" del "%s.exe"' % (base, base))
        for extra in (SDK, SDK + " libcpmt.lib",
                      SDK + " libcpmt.lib libcmt.lib"):
            lines.append('if not exist "%s.exe" link /nologo '
                         '/ENTRY:harness_entry /MAP:"%s.map" /OUT:"%s.exe" '
                         '%s %s >nul 2>&1' % (base, base, base, objs, extra))
        lines.append('if not exist "%s.exe" link /nologo /FORCE:MULTIPLE '
                     '/ENTRY:harness_entry /MAP:"%s.map" /OUT:"%s.exe" '
                     '%s %s libcpmt.lib libcmt.lib' %
                     (base, base, base, objs, SDK))
        lines.append("echo LEXIT_%s=%%ERRORLEVEL%%" % tag)
    open(os.path.join(CALIB, "drivers.cmd"), "w").write("\r\n".join(lines) + "\r\n")
    print("drivers.cmd written")
elif MODE == "run":
    sf_obj = {}
    sf_path = os.path.join(CALIB, "sf_units.tsv")
    if os.path.exists(sf_path):
        for line in open(sf_path):
            o, t = line.rstrip("\n").split("\t")
            sf_obj[t] = o
    lines = [ENV, "cd /d " + CALIB,
             "if not exist results mkdir results"]
    for exe in sorted(glob.glob(os.path.join(CALIB, "drivers",
                                             "driver2_calib_*.exe"))):
        tag = os.path.basename(exe)[len("driver2_calib_"):-len(".exe")]
        obj = sf_obj.get(tag, dict(units)[tag])
        lines.append("echo RUN %s" % tag)
        lines.append('"%s" stubs\\stubmap_%s.txt cases_resolved\\%s.cases.txt '
                     'results\\results_canon_%s.txt '
                     'drivers\\driver2_calib_%s.map "%s" '
                     '2> results\\err_%s.txt' % (exe, tag, tag, tag, tag, obj, tag))
        lines.append("echo REXIT_%s=%%ERRORLEVEL%%" % tag)
    open(os.path.join(CALIB, "run.cmd"), "w").write("\r\n".join(lines) + "\r\n")
    print("run.cmd written")
