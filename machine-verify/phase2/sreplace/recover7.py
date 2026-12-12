#!/usr/bin/env python3
"""Canon-identity recovery for the 7 sweep-unexecuted ca rows.

The production sweep could not resolve the setting cell for these rows
(ambiguous stub symbols / exe read failures), so identity+vtbl were
unobserved even though the canon execution shape was observed. Here the
cell is identified from the canon source thunk body itself (the body's
own DAT_ reference), and the canon statics (vtbl/value/name) are read
from the original exe image at that cell address.
"""
import re
import struct
import sys

sys.path.insert(0, "/home/hatch/workspace/openfallout3/machine-verify/phase2/prod")
from exe_data import ExeData  # noqa: E402

SRC = "/home/hatch/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_00ca0000_o2.cpp"
ROWS = ["00ca6b70", "00cab040", "00cb8d10", "00cb9cd0",
        "00cbaf90", "00cbb050", "00cbedd0"]

src = open(SRC, encoding="utf-8", errors="replace").read()
exe = ExeData("/home/hatch/workspace/openfallout3/playercam-work/Fallout3.exe")

for va in ROWS:
    fun = "FUN_" + va
    i = src.find(fun)
    if i < 0:
        print(va, "THUNK-NOT-FOUND")
        continue
    # thunk bodies are tiny; take a window and cut at the first closing brace
    win = src[i:i + 1200]
    m = re.search(r"\{(.*?)\n\}", win, re.S)
    body = m.group(1) if m else win
    dm = re.search(r"DAT_([0-9a-f]{8})", body)
    if not dm:
        print(va, "NO-DAT-IN-BODY body=", body.strip()[:200])
        continue
    cva = int(dm.group(1), 16)
    raw = exe.read(cva, 12)
    if not raw or len(raw) < 12:
        print(va, "cell=%08x EXE-READ-FAIL" % cva)
        continue
    vtbl, value, nptr = struct.unpack("<III", raw)
    name = None
    if nptr:
        try:
            name = exe.cstring(nptr)
        except Exception as e:  # noqa: BLE001
            name = "CSTRING-EXC %s" % e
    print("%s cell=%08x vtbl=%08x value=%08x nameptr=%08x name=%r" %
          (va, cva, vtbl, value, nptr, name))
    print("   body:", " ".join(body.split())[:220])
