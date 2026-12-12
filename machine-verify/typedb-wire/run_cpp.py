#!/usr/bin/env python3
"""Cpp2Rust conversion probe for the universe.h test.

Replicates gen7 prod's convert_job invocation exactly (same binary,
same flags, same include order); the only variation is the optional
force-included header:
  variant base : no extra flags (the gen7 prod baseline)
  variant uni  : --cxxflags=-include --cxxflags=<filtered header>
  variant full : --cxxflags=-include --cxxflags=<typedb/universe.h>

Usage: run_cpp.py <unit-rel> <variant> <out-tag>
Writes cpp/out/<tag>.unsafe.rs (+ .log). Success = non-empty .rs,
the same criterion as gen7 prod's convert phase.
"""
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gen7", "prod"))
import prodcfg as C  # noqa: E402

OUT = os.path.join(HERE, "cpp", "out")


def main():
    unit, variant, tag = sys.argv[1], sys.argv[2], sys.argv[3]
    os.makedirs(OUT, exist_ok=True)
    src = os.path.join(C.CANON2, "src", unit)
    rsp = os.path.join(OUT, tag + ".unsafe.rs")
    if os.path.exists(rsp):
        os.unlink(rsp)
    unitdir = os.path.dirname(src)
    flags = ["--target=i686-pc-windows-msvc", "-fms-extensions",
             "-fms-compatibility", "-fms-compatibility-version=14.0",
             "-fdelayed-template-parsing", "-Wno-address-of-temporary",
             "-w", "-I" + C.STUBS3, "-I" + C.CANON2 + "/include",
             "-I" + unitdir,
             "-I" + C.LLVM23 + "/usr/lib/llvm-23/lib/clang/23/include"]
    if variant == "uni":
        hdr = os.path.join(HERE, "cpp",
                           os.path.basename(unit) + ".universe.h")
        flags += ["-include", hdr]
    elif variant == "def":
        hdr = os.path.join(HERE, "cpp",
                           os.path.basename(unit) + ".def.h")
        flags += ["-include", hdr]
    elif variant == "full":
        flags += ["-include",
                  os.path.join(HERE, "..", "typedb", "universe.h")]
    cmd = [C.BIN, "--file=" + src, "-o=" + rsp, "--model=unsafe"] + \
        ["--cxxflags=" + f for f in flags]
    try:
        p = subprocess.run(cmd, capture_output=True, text=True,
                           timeout=600, cwd=C.CANON2, env=C.env())
        tail = ((p.stderr or "") + (p.stdout or ""))[-4000:]
        rc = p.returncode
    except subprocess.TimeoutExpired:
        tail, rc = "TIMEOUT", -1
    ok = os.path.exists(rsp) and os.path.getsize(rsp) > 0
    with open(rsp + ".log", "w") as f:
        f.write("variant=%s rc=%s ok=%s\n" % (variant, rc, ok))
        f.write(tail)
    print(json_line(unit, variant, ok, rc))


def json_line(unit, variant, ok, rc):
    import json
    return json.dumps({"unit": unit, "variant": variant,
                       "ok": ok, "rc": rc})


if __name__ == "__main__":
    main()
