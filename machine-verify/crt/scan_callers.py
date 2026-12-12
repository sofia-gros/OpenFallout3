#!/usr/bin/env python3
"""Scan the 630 __CI* caller functions for actual call sites and classify how
the argument reaches ST(0) at each site (constant load / memory / register /
other). Also aggregates numeric literals from the ledger canon traces of the
same functions as a cross-reference. Output: caller_args.json + summary print.
"""
import json, re, struct, bisect, collections
import pefile
from capstone import Cs, CS_ARCH_X86, CS_MODE_32

EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"
UNITS = "/home/hatch/workspace/openfallout3/f3_decomp/build/units.json"
FINDEX = "/home/hatch/workspace/openfallout3/f3_decomp/build/function_index.json"
CALLERS = "/home/hatch/workspace/openfallout3/machine-verify/phase0/crt_callers.json"
DATASET = "/home/hatch/workspace/openfallout3/machine-verify/dataset.tsv"
OUT = "/home/hatch/workspace/openfallout3/machine-verify/crt/caller_args.json"

ENTRIES = {
    0x00BFF9A0: "__CIsqrt", 0x00C04090: "__CIcos", 0x00C041C0: "__CIsin",
    0x00C03980: "__CIpow", 0x00C042F0: "__CIacos", 0x00C0345A: "__CIfmod",
    0x00C0343A: "__CIatan2", 0x00C03350: "__CIatan", 0x00C046E0: "__CItan",
    0x00C03200: "__CIasin", 0x00C04E1C: "__CIexp", 0x00C057D0: "__CIlog10",
    0x00C04A60: "__CIlog",
}

pe = pefile.PE(EXE)
BASE = pe.OPTIONAL_HEADER.ImageBase
secs = [(BASE + s.VirtualAddress, s.Misc_VirtualSize, s.PointerToRawData,
         s.SizeOfRawData, s.Name.decode(errors="replace").strip("\x00"))
        for s in pe.sections]

def read(va, n):
    for lo, vs, praw, sraw, name in secs:
        if lo <= va < lo + vs:
            if va - lo >= sraw:
                return b"\x00" * n
            with open(EXE, "rb") as f:
                f.seek(praw + (va - lo))
                return f.read(n)
    return None

with open(UNITS) as f:
    U = json.load(f)
extents = {}
for u in U["units"]:
    for fn in u["functions"]:
        extents[int(fn["address"], 16)] = fn["size"]
with open(FINDEX) as f:
    starts = sorted(int(e["address"], 16) for e in json.load(f))

def extent(va):
    if va in extents:
        return extents[va]
    i = bisect.bisect_right(starts, va)
    return (starts[i] - va) if i < len(starts) else 0x400

with open(CALLERS) as f:
    callers = json.load(f)
caller_to_routines = collections.defaultdict(set)
for routine, vas in callers.items():
    for v in vas:
        caller_to_routines[int(v, 16)].add(routine)

md = Cs(CS_ARCH_X86, CS_MODE_32)
md.detail = True

def classify_arg(insns, call_idx):
    """Look back from the call for the nearest FLD that plausibly loads the arg."""
    for j in range(call_idx - 1, max(-1, call_idx - 17), -1):
        ins = insns[j]
        if ins.mnemonic == "fld":
            op = ins.operands[0]
            if op.type == 3:  # mem
                m = op.mem
                if m.base == 0 and m.index == 0 and m.disp:
                    d = m.disp & 0xFFFFFFFF
                    if op.size == 4:
                        return ("const_f32", struct.unpack("<f", read(d, 4))[0], d)
                    if op.size == 8:
                        return ("const_f64", struct.unpack("<d", read(d, 8))[0], d)
                    return ("const_other", None, d)
                return ("mem", None, None)
            return ("reg", None, None)  # fld st(i)
        if ins.mnemonic in ("fldz", "fld1", "fldpi", "fldlg2", "fldln2", "fldl2e", "fldl2t"):
            v = {"fldz": 0.0, "fld1": 1.0}.get(ins.mnemonic)
            return ("const_special", v, None)
        if ins.mnemonic == "fild":
            return ("int_conv", None, None)
        if ins.mnemonic.startswith("call") or ins.mnemonic == "ret":
            break
    return ("unknown", None, None)

per_routine = collections.defaultdict(lambda: {"sites": 0, "classes": collections.Counter(),
                                               "const_values": []})
site_count = 0
for va, routines in sorted(caller_to_routines.items()):
    size = extent(va)
    data = read(va, size)
    insns = list(md.disasm(data, va))
    for i, ins in enumerate(insns):
        if ins.mnemonic == "call" and ins.operands and ins.operands[0].type == 2:
            t = ins.operands[0].imm
            if t in ENTRIES:
                site_count += 1
                cls, val, addr = classify_arg(insns, i)
                r = per_routine[ENTRIES[t]]
                r["sites"] += 1
                r["classes"][cls] += 1
                if val is not None:
                    r["const_values"].append(val)

summary = {}
for name, r in sorted(per_routine.items()):
    vals = r["const_values"]
    summary[name] = {
        "call_sites": r["sites"],
        "classes": dict(r["classes"]),
        "const_arg_values": sorted(set(vals)),
        "const_min": min(vals) if vals else None,
        "const_max": max(vals) if vals else None,
    }
    print(f"{name:10s} sites={r['sites']:4d} classes={dict(r['classes'])} "
          f"distinct_consts={len(set(vals))} range=[{min(vals) if vals else '-'} .. {max(vals) if vals else '-'}]")
print("total call sites:", site_count)

# --- ledger canon-trace literals (cross-reference; constants anywhere in the
# caller functions' traces, not necessarily the argument itself) ---
want = {f"{va:08x}" for va in caller_to_routines}
lit_re = re.compile(r"(?<![\w.])(?:\d+\.\d+(?:[eE][+-]?\d+)?|\d+[eE][+-]\d+)(?![\w])")
trace_lits = []
with open(DATASET) as f:
    header = f.readline()
    for line in f:
        parts = line.rstrip("\n").split("\t")
        if len(parts) >= 6 and parts[0] in want:
            for m in lit_re.finditer(parts[5]):
                try:
                    trace_lits.append(float(m.group(0)))
                except ValueError:
                    pass
finite = [v for v in trace_lits if v == v and abs(v) != float("inf")]
summary["_trace_literals_reference"] = {
    "count": len(finite),
    "min": min(finite) if finite else None,
    "max": max(finite) if finite else None,
    "note": "literals anywhere in the 630 callers' canon traces (not only call arguments)",
}
print("trace literals:", summary["_trace_literals_reference"])
with open(OUT, "w") as f:
    json.dump(summary, f, indent=1)
