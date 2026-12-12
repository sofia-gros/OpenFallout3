#!/usr/bin/env python3
"""Validation for the extract.py zero-fill-tail fix.

Checks, all against the real Fallout3.exe:
 1. The 6 S-REPLACE mismatch rows' value cells read 00000000 with the
    patched Image (and garbage with the original, reproducing the bug).
 2. Boundary behaviour at the .data raw/virtual seam.
 3. Equivalence with the independent ExeData reader (phase2/prod) on a
    broad VA sample across all sections, incl. zero-fill tails.
 4. No regression on raw-backed VAs: patched == original everywhere the
    original was well-defined (offset < rawsize), sampled exhaustively
    per section at stride 997 plus all pilot-row cells.
 5. Pilot ca rows (phase2/harness/s_rows.json) still extract correctly.
"""
import importlib.util
import json
import random
import struct
import sys

HERE = "/home/hatch/workspace/openfallout3/machine-verify/gen/extract-fix"
MV = "/home/hatch/workspace/openfallout3/machine-verify"


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


orig = load("extract_orig", HERE + "/extract_orig.py")
new = load("extract_new", HERE + "/extract.py")
sys.path.insert(0, MV + "/phase2/prod")
from exe_data import ExeData  # noqa: E402

EXE = "/home/hatch/workspace/openfallout3/playercam-work/Fallout3.exe"
oi, ni = orig.Image(), new.Image()
xd = ExeData(EXE)

fails = []


def check(label, cond, detail=""):
    print("%-58s %s %s" % (label, "OK" if cond else "FAIL", detail))
    if not cond:
        fails.append(label)


# --- 1. the 6 rows -------------------------------------------------------
SIX = {  # row VA -> value-cell VA (from phase2/prod/cases_sweep_f4.txt)
    "00c8d120": 0x0106F970, "00c8d210": 0x0106F7A0, "00c8d300": 0x0106F9B8,
    "00c97b50": 0x010717F0, "00ce60d0": 0x010758CC, "00ce6190": 0x01075924,
}
for row, cell in SIX.items():
    ov, nv, xv = oi.u32(cell), ni.u32(cell), xd.u32(cell)
    check("row %s cell %08x patched==0" % (row, cell), nv == 0,
          "orig=%08x patched=%08x exedata=%08x" % (ov, nv, xv))

# --- 2. boundary behaviour (.data seam) ----------------------------------
# .data: VA 0x00f46000, rawsize 0x126800 -> raw end VA 0x0106c800,
# vsize 0x23579c -> virtual end VA 0x0116b79c.
raw_end = 0x0106C800
last_raw = oi.u32(raw_end - 4)
check("last raw dword unchanged", ni.u32(raw_end - 4) == last_raw,
      "%08x" % last_raw)
span_o = oi.read(raw_end - 2, 4)
span_n = ni.read(raw_end - 2, 4)
check("spanning read zero-fills tail", span_n[:2] == span_o[:2] and span_n[2:] == b"\0\0",
      "orig=%s patched=%s" % (span_o.hex(), span_n.hex()))
check("cstr in zero tail is empty", ni.cstr(raw_end + 0x100) == "")
try:
    ni.va_to_off(raw_end + 4)
    check("va_to_off(zero tail) raises", False)
except KeyError:
    check("va_to_off(zero tail) raises", True)
try:
    ni.u32(0x02000000)
    check("u32 outside sections raises", False)
except KeyError:
    check("u32 outside sections raises", True)

# --- 3+4. broad equivalence ----------------------------------------------
random.seed(20261210)
n_tail = n_raw = n_diff_raw = n_diff_xd = 0
for _name, vaddr, vsize, rawoff, rawsize in ni.sections:
    base = ni.image_base + vaddr
    extent = max(vsize, rawsize)
    vas = set()
    for off in range(0, extent - 4, 997):
        vas.add(base + off)
    vas.add(base + extent - 4)
    if rawsize < extent:  # zero tail: sample its start/middle/end
        vas.update([base + rawsize, base + (rawsize + extent) // 2,
                    base + extent - 4])
    for va in vas:
        nv = ni.u32(va)
        xv = xd.u32(va)
        if xv is not None and nv != xv:
            n_diff_xd += 1
            if n_diff_xd <= 3:
                print("   XD-DIFF va=%08x patched=%08x exedata=%08x" % (va, nv, xv))
        rva = va - ni.image_base
        within = rva - vaddr
        if within + 4 <= rawsize:
            n_raw += 1
            if oi.u32(va) != nv:
                n_diff_raw += 1
        elif within >= rawsize:
            n_tail += 1
check("patched == ExeData on sampled VAs", n_diff_xd == 0,
      "diffs=%d" % n_diff_xd)
check("patched == orig on raw-backed VAs", n_diff_raw == 0,
      "sampled_raw=%d diffs=%d" % (n_raw, n_diff_raw))
print("zero-tail VAs sampled (patched reads all-zero dwords there "
      "unless spanning): %d" % n_tail)
tail_nonzero = 0
for _name, vaddr, vsize, rawoff, rawsize in ni.sections:
    if rawsize >= vsize:
        continue
    base = ni.image_base + vaddr
    for off in range(rawsize, vsize - 4, 4999):
        if ni.u32(base + off) != 0:
            tail_nonzero += 1
check("patched reads 0 throughout zero tails", tail_nonzero == 0,
      "nonzero=%d" % tail_nonzero)

# --- 5. pilot ca rows ------------------------------------------------------
rows = json.load(open(MV + "/phase2/harness/s_rows.json"))
ok_o = ok_n = 0
for r in rows:
    if r["unit"] != "ca":
        continue
    ova = int(r["setting_va"].replace("DAT_", ""), 16)
    for img, acc in ((oi, "o"), (ni, "n")):
        good = (img.u32(ova) == int(r["exe_vtbl"], 16)
                and img.u32(ova + 4) == int(r["exe_value"], 16)
                and img.cstr(img.u32(ova + 8)) == r["exe_name"])
        if acc == "o":
            ok_o += good
        else:
            ok_n += good
check("pilot ca rows extract correctly (9 rows)", ok_o == 9 and ok_n == 9,
      "orig ok=%d patched ok=%d" % (ok_o, ok_n))

print("\nRESULT: %s (%d failures)" % ("ALL OK" if not fails else "FAILURES", len(fails)))
sys.exit(1 if fails else 0)
