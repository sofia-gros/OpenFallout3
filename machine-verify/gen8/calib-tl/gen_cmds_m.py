#!/usr/bin/env python3
"""Build/run .cmd generation for the method-row drivers (driver_m).

Mirrors gen/out/m phaseA/phaseB: compile drivers_m/driver_m_<tag>.cpp,
link with the unit obj + stubs obj, run over cases_m_resolved.
Usage: py gen_cmds_m.py <calib_dir> build|run
"""
import glob
import json
import os
import re
import sys

CALIB = sys.argv[1]
MODE = sys.argv[2]
HARNESS = r"A:\Project\openfo3-harness"

ENV = """@echo off
set ROOT=A:\\Project\\openfo3-harness
set PATH=%ROOT%\\vs2005\\VC\\bin;%PATH%
set INCLUDE=%ROOT%\\vs2005\\VC\\include;%ROOT%\\vs2005\\SDK\\Include
set LIB=%ROOT%\\vs2005\\VC\\lib;%ROOT%\\vs2005\\SDK\\Lib
"""

meta = json.load(open(os.path.join(CALIB, "casemeta.json"), encoding="utf-8"))
units = {}
for line in open(os.path.join(CALIB, "units.tsv")):
    path, tag = line.rstrip("\n").split("\t")
    units[tag] = path

if MODE == "build":
    lines = [ENV, "cd /d " + CALIB]
    SDK = ("kernel32.lib user32.lib gdi32.lib advapi32.lib shell32.lib "
           "ole32.lib uuid.lib winmm.lib ws2_32.lib")
    for cpp in sorted(glob.glob(os.path.join(CALIB, "drivers_m",
                                             "driver_m_*.cpp"))):
        tag = os.path.basename(cpp)[len("driver_m_"):-len(".cpp")]
        base = os.path.join(CALIB, "drivers_m", "driver_m_%s" % tag)
        obj = units[tag]
        stubs = os.path.join(CALIB, "stubs_m", "stubs_%s.obj" % tag)
        lines.append("echo BUILDDRV_M %s" % tag)
        lines.append('cl /nologo /c /MT /O2 /GS /EHsc "%s" /Fo"%s.obj"'
                     % (cpp, base))
        lines.append("echo CEXIT_M_%s=%%ERRORLEVEL%%" % tag)
        lines.append('if exist "%s.exe" del "%s.exe"' % (base, base))
        lines.append('if not exist "%s.exe" link /nologo /OUT:"%s.exe" '
                     '"%s.obj" "%s" "%s" %s >nul 2>&1'
                     % (base, base, base, obj, stubs, SDK))
        lines.append('if not exist "%s.exe" link /nologo /FORCE:MULTIPLE '
                     '/OUT:"%s.exe" "%s.obj" "%s" "%s" %s'
                     % (base, base, base, obj, stubs, SDK))
        lines.append("echo LEXIT_M_%s=%%ERRORLEVEL%%" % tag)
    open(os.path.join(CALIB, "drivers_m.cmd"), "w").write(
        "\r\n".join(lines) + "\r\n")
    print("drivers_m.cmd written")
elif MODE == "run":
    lines = [ENV, "cd /d " + CALIB, "if not exist results mkdir results"]
    for exe in sorted(glob.glob(os.path.join(CALIB, "drivers_m",
                                             "driver_m_*.exe"))):
        tag = os.path.basename(exe)[len("driver_m_"):-len(".exe")]
        stubmap = os.path.join(CALIB, "stubs_m", "stubmap_%s.txt" % tag)
        cases = os.path.join(CALIB, "cases_m_resolved", tag + ".cases.txt")
        out = os.path.join(CALIB, "results", "results_canon_m_%s.txt" % tag)
        lines.append('"%s" "%s" "%s" "%s" 2> "%s.err"'
                     % (exe, stubmap, cases, out, out))
        lines.append("echo RUN_M_%s=%%ERRORLEVEL%%" % tag)
    open(os.path.join(CALIB, "run_m.cmd"), "w").write(
        "\r\n".join(lines) + "\r\n")
    print("run_m.cmd written")
