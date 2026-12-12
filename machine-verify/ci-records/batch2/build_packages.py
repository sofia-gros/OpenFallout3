#!/usr/bin/env python3
"""Assemble per-batch CI packages for canon-record batch 2.

Layout produced under packages/<batch>/ (pushed to the repo as
canon-records/batches/<batch>/):
  va_list.txt
  job/units.tsv, job/casemeta.json, job/gb_tables.json
  job/cases/<tag>.cases.txt          (free rows)
  job/cases_m/<tag>.cases.txt        (method rows)
  job/drivers/driver2_calib_<tag>.cpp
  job/drivers_m/driver_m_<tag>.cpp   (GB table patched for the stage)
  job/units.cmd, stubs.cmd, drivers.cmd, run.cmd
  tools/ (from the batch-1 package, plus mirror.py)

Stage 1 packages ship method drivers patched with an all-unresolved
gb_tables (dummy GB table -> drivers compile, records lack GB dims)
and free drivers generated against the same placeholder.  Stage 2
packages ship the same tree with drivers regenerated/patched from
the stage-1 run's real gb_tables.json (retrieved/<batch>-s1/).

Usage: build_packages.py <stage:1|2>
"""
import json
import os
import re
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CALIB = os.path.join(HERE, "calib")
TOOLS_SRC = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/ci-records/prep/package/"
    "canon-records/tools")
MIRROR = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/ci-records/prep/mirror.py")
HDR = """@echo off
set JOB=%~dp0
set JOB=%JOB:~0,-1%
for %%I in ("%JOB%\\..\\..") do set ROOT=%%~fI
set PATH=%ROOT%\\vs2005\\VC\\bin;%PATH%
if not defined INCLUDE set INCLUDE=%ROOT%\\vs2005\\VC\\include;%ROOT%\\vs2005\\SDK\\Include
if not defined LIB set LIB=%ROOT%\\vs2005\\VC\\lib;%ROOT%\\vs2005\\SDK\\Lib
cd /d "%JOB%"
"""
SDK = ("kernel32.lib user32.lib gdi32.lib advapi32.lib shell32.lib "
       "ole32.lib uuid.lib winmm.lib ws2_32.lib")
LIBDIRS = r'"%ROOT%\vs2005\VC\lib,%ROOT%\vs2005\SDK\Lib"'


def tag_of(unit):
    return re.sub(r"[^A-Za-z0-9]+", "_", unit).strip("_")


def win(path):
    return path.replace("/", "\\")


def units_cmd(units):
    lines = [HDR]
    for unit in units:
        tag = tag_of(unit)
        lines.append('py -3 ..\\tools\\mirror.py "%ROOT%\\f3_decomp" '
                     '"%JOB%\\mirror" "' + win(unit) + '"')
        lines.append("echo MIRROR_%s=%%ERRORLEVEL%%" % tag)
    lines.append("if not exist obj mkdir obj")
    for unit in units:
        tag = tag_of(unit)
        lines.append("echo COMPILE " + tag)
        lines.append(
            'cl /nologo /c /MT /O2 /GS /EHsc /Gy '
            '/I"%ROOT%\\f3_decomp\\include" "%JOB%\\mirror\\'
            + win(unit) + '" /Fo"%JOB%\\obj\\' + tag + '.obj"')
        lines.append("echo EXIT_%s=%%ERRORLEVEL%%" % tag)
    lines.append("exit /b 0")
    return "\r\n".join(lines) + "\r\n"


def stubs_cmd():
    lines = [HDR]
    base = ('py -3 ..\\tools\\mkstubs2.py --units units.tsv '
            '--libdirs %s --decl-root "%%ROOT%%\\f3_decomp"' % LIBDIRS)
    lines.append(base + ' --outdir stubs --watch-base 0x20000000 '
                        '--emit-undname-list stubs\\undname_needed.txt')
    lines.append("echo MKSTUBS1=%ERRORLEVEL%")
    lines.append("py -3 ..\\tools\\demangle_synth.py --no-type-backref "
                 "stubs\\undname_needed.txt > stubs\\undname_synth.tsv")
    lines.append("echo DEMANGLE=%ERRORLEVEL%")
    lines.append(base + ' --outdir stubs --watch-base 0x20000000 '
                        '--undname-file stubs\\undname_synth.tsv')
    lines.append("echo MKSTUBS2=%ERRORLEVEL%")
    lines.append(base + ' --outdir stubs_m '
                        '--undname-file stubs\\undname_synth.tsv')
    lines.append("echo MKSTUBS2M=%ERRORLEVEL%")
    lines.append("py -3 ..\\tools\\resolve_sets_tl.py .")
    lines.append("echo RESOLVE=%ERRORLEVEL%")
    lines.append("exit /b 0")
    return "\r\n".join(lines) + "\r\n"


def drivers_cmd(free_tags, method_tags):
    lines = [HDR, "set SDK=%s" % SDK]
    for tag in free_tags:
        b = "driver2_calib_%s" % tag
        lines.append("echo BUILDDRV %s" % tag)
        lines.append('cl /nologo /c /MT /O2 /EHsc "drivers\\%s.cpp" '
                     '/Fo"drivers\\%s.obj"' % (b, b))
        lines.append("echo CEXIT_%s=%%ERRORLEVEL%%" % tag)
        lines.append('if exist "drivers\\%s.exe" del "drivers\\%s.exe"'
                     % (b, b))
        for extra in ("", " libcpmt.lib", " libcpmt.lib libcmt.lib"):
            lines.append(
                'if not exist "drivers\\%s.exe" link /nologo '
                '/ENTRY:harness_entry /MAP:"drivers\\%s.map" '
                '/OUT:"drivers\\%s.exe" "drivers\\%s.obj" '
                '"obj\\%s.obj" "stubs\\stubs_%s.obj" %%SDK%%%s >nul 2>&1'
                % (b, b, b, b, tag, tag, extra))
        lines.append(
            'if not exist "drivers\\%s.exe" link /nologo /FORCE:MULTIPLE '
            '/ENTRY:harness_entry /MAP:"drivers\\%s.map" '
            '/OUT:"drivers\\%s.exe" "drivers\\%s.obj" "obj\\%s.obj" '
            '"stubs\\stubs_%s.obj" %%SDK%% libcpmt.lib libcmt.lib'
            % (b, b, b, b, tag, tag))
        lines.append("echo LEXIT_%s=%%ERRORLEVEL%%" % tag)
    for tag in method_tags:
        b = "driver_m_%s" % tag
        lines.append("echo BUILDDRV_M %s" % tag)
        lines.append('cl /nologo /c /MT /O2 /GS /EHsc '
                     '"drivers_m\\%s.cpp" /Fo"drivers_m\\%s.obj"' % (b, b))
        lines.append("echo CEXIT_M_%s=%%ERRORLEVEL%%" % tag)
        lines.append('if exist "drivers_m\\%s.exe" del '
                     '"drivers_m\\%s.exe"' % (b, b))
        lines.append(
            'if not exist "drivers_m\\%s.exe" link /nologo '
            '/OUT:"drivers_m\\%s.exe" "drivers_m\\%s.obj" '
            '"obj\\%s.obj" "stubs_m\\stubs_%s.obj" %%SDK%% >nul 2>&1'
            % (b, b, b, tag, tag))
        lines.append(
            'if not exist "drivers_m\\%s.exe" link /nologo '
            '/FORCE:MULTIPLE /OUT:"drivers_m\\%s.exe" '
            '"drivers_m\\%s.obj" "obj\\%s.obj" '
            '"stubs_m\\stubs_%s.obj" %%SDK%%'
            % (b, b, b, tag, tag))
        lines.append("echo LEXIT_M_%s=%%ERRORLEVEL%%" % tag)
    lines.append("exit /b 0")
    return "\r\n".join(lines) + "\r\n"


def run_cmd(free_tags, method_tags):
    lines = [HDR]
    for tag in free_tags:
        b = "driver2_calib_%s" % tag
        lines.append("echo RUN %s" % tag)
        lines.append(
            'powershell -NoProfile -ExecutionPolicy Bypass -File '
            '"..\\tools\\run_guard.ps1" -Exe "drivers\\%s.exe" '
            '-Err "err_%s.txt" -Rest "stubs\\stubmap_%s.txt '
            'cases_resolved\\%s.cases.txt results_canon_%s.txt '
            'drivers\\%s.map obj\\%s.obj"'
            % (b, tag, tag, tag, tag, b, tag))
        lines.append("echo REXIT_%s=%%ERRORLEVEL%%" % tag)
    for tag in method_tags:
        b = "driver_m_%s" % tag
        lines.append("echo RUN_M %s" % tag)
        lines.append(
            'powershell -NoProfile -ExecutionPolicy Bypass -File '
            '"..\\tools\\run_guard.ps1" -Exe "drivers_m\\%s.exe" '
            '-Err "err_m_%s.txt" -Rest "stubs_m\\stubmap_%s.txt '
            'cases_m_resolved\\%s.cases.txt results_canon_m_%s.txt"'
            % (b, tag, tag, tag, tag))
        lines.append("echo REXIT_M_%s=%%ERRORLEVEL%%" % tag)
    lines.append("exit /b 0")
    return "\r\n".join(lines) + "\r\n"


def main():
    stage = sys.argv[1]
    batches = json.load(open(os.path.join(HERE, "work", "batches.json")))
    meta = json.load(open(os.path.join(CALIB, "casemeta.json"),
                          encoding="utf-8"))
    for bname, b in sorted(batches.items()):
        units = b["units"]
        tags = [tag_of(u) for u in units]
        vas = [va for va, m in meta.items() if m["unit"] in units]
        free_tags = [t for t, u in zip(tags, units)
                     if os.path.exists(os.path.join(
                         CALIB, "drivers", "driver2_calib_%s.cpp" % t))]
        method_tags = [t for t, u in zip(tags, units)
                       if os.path.exists(os.path.join(
                           CALIB, "drivers_m_stage" + stage,
                           "driver_m_%s.cpp" % t))]
        root = os.path.join(HERE, "packages", bname)
        if os.path.exists(root):
            shutil.rmtree(root)
        job = os.path.join(root, "job")
        os.makedirs(job)
        with open(os.path.join(root, "va_list.txt"), "w") as f:
            f.write("# batch2 %s stage %s: %d rows, %d units\n"
                    % (bname, stage, len(vas), len(units)))
            for va in sorted(vas):
                f.write(va + "\n")
        with open(os.path.join(job, "units.tsv"), "w") as f:
            for t in tags:
                f.write("obj\\%s.obj\t%s\n" % (t, t))
        bmeta = {va: meta[va] for va in vas}
        json.dump(bmeta, open(os.path.join(job, "casemeta.json"), "w"),
                  indent=0)
        # gb_tables placeholder (stage 1) resp. real tables (stage 2
        # are regenerated in-job by resolve_sets_tl; the shipped file
        # is only the VM-side placeholder and is overwritten in-job)
        gbt_src = os.path.join(CALIB, "gb_tables.json")
        gbt = json.load(open(gbt_src)) if os.path.exists(gbt_src) else {}
        json.dump({va: gbt.get(va, []) for va in vas},
                  open(os.path.join(job, "gb_tables.json"), "w"), indent=0)
        for sub, pat in (("cases", "%s.cases.txt"),
                         ("cases_m", "%s.cases.txt")):
            src_dir = os.path.join(CALIB, sub)
            dst_dir = os.path.join(job, sub)
            for t in tags:
                p = os.path.join(src_dir, pat % t)
                if os.path.exists(p):
                    os.makedirs(dst_dir, exist_ok=True)
                    shutil.copy(p, os.path.join(dst_dir, pat % t))
        for t in free_tags:
            d = os.path.join(job, "drivers")
            os.makedirs(d, exist_ok=True)
            shutil.copy(os.path.join(
                CALIB, "drivers", "driver2_calib_%s.cpp" % t),
                os.path.join(d, "driver2_calib_%s.cpp" % t))
        for t in method_tags:
            d = os.path.join(job, "drivers_m")
            os.makedirs(d, exist_ok=True)
            shutil.copy(os.path.join(
                CALIB, "drivers_m_stage" + stage, "driver_m_%s.cpp" % t),
                os.path.join(d, "driver_m_%s.cpp" % t))
        for name, content in (("units.cmd", units_cmd(units)),
                              ("stubs.cmd", stubs_cmd()),
                              ("drivers.cmd",
                               drivers_cmd(free_tags, method_tags)),
                              ("run.cmd", run_cmd(free_tags, method_tags))):
            with open(os.path.join(job, name), "w", newline="") as f:
                f.write(content)
        tools_dst = os.path.join(root, "tools")
        shutil.copytree(TOOLS_SRC, tools_dst)
        shutil.copy(MIRROR, os.path.join(tools_dst, "mirror.py"))
        shutil.copy(os.path.join(HERE, "run_guard.ps1"),
                    os.path.join(tools_dst, "run_guard.ps1"))
        print("%s stage%s: rows=%d units=%d free_drivers=%d "
              "method_drivers=%d"
              % (bname, stage, len(vas), len(units), len(free_tags),
                 len(method_tags)))


if __name__ == "__main__":
    main()
