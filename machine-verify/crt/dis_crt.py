#!/usr/bin/env python3
"""Disassemble the __CI* CRT entries in Fallout3.exe and map their internal call closure.

Uses capstone for a precise listing and function_index.json starts as extent hints.
Output: crt_disasm.txt (listings) and crt_closure.json (structured facts).
"""
import json, sys, bisect
import pefile
from capstone import Cs, CS_ARCH_X86, CS_MODE_32, CS_OPT_DETAIL

EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"
FINDEX = "/home/hatch/workspace/openfallout3/f3_decomp/build/function_index.json"
OUT_TXT = "/home/hatch/workspace/openfallout3/machine-verify/crt/crt_disasm.txt"
OUT_JSON = "/home/hatch/workspace/openfallout3/machine-verify/crt/crt_closure.json"

ENTRIES = {
    "__CIasin":  0x00C03200,
    "__CIatan":  0x00C03350,
    "__CIatan2": 0x00C0343A,
    "__CIfmod":  0x00C0345A,
    "__CIpow":   0x00C03980,
    "__CIsqrt":  0x00BFF9A0,
    "__CIcos":   0x00C04090,
    "__CIsin":   0x00C041C0,
    "__CIacos":  0x00C042F0,
    "__CItan":   0x00C046E0,
    "__CIlog":   0x00C04A60,
    "__CIexp":   0x00C04E1C,
    "__CIlog10": 0x00C057D0,
}

pe = pefile.PE(EXE)
IMAGE_BASE = pe.OPTIONAL_HEADER.ImageBase
sections = []
for s in pe.sections:
    va = IMAGE_BASE + s.VirtualAddress
    sections.append((va, va + max(s.Misc_VirtualSize, s.SizeOfRawData),
                     s.PointerToRawData, s.SizeOfRawData,
                     s.Name.decode(errors="replace").strip("\x00")))

def va_to_off(va):
    for lo, hi, praw, sraw, name in sections:
        if lo <= va < lo + sraw:
            return praw + (va - lo), name
    return None, None

def read(va, n):
    off, _ = va_to_off(va)
    if off is None:
        return None
    with open(EXE, "rb") as f:
        f.seek(off)
        return f.read(n)

with open(FINDEX) as f:
    fi = json.load(f)
starts = sorted(int(e["address"], 16) for e in fi)
start_set = set(starts)

def next_start(va):
    i = bisect.bisect_right(starts, va)
    return starts[i] if i < len(starts) else None

md = Cs(CS_ARCH_X86, CS_MODE_32)
md.detail = True

def disasm_block(va, max_bytes):
    """Linear disassembly from va for max_bytes; returns list of insn dicts."""
    data = read(va, max_bytes)
    out = []
    for ins in md.disasm(data, va):
        out.append(ins)
        if ins.address - va > max_bytes:
            break
    return out

def analyze(entry_va, budget=0x800):
    """Disassemble one routine. Extent guess: from entry to the first RET that is
    followed by padding/next-start, bounded by next function_index start."""
    ns = next_start(entry_va)
    limit = min(budget, (ns - entry_va) if ns else budget)
    insns = disasm_block(entry_va, limit)
    calls, jmps, rets, memrefs = [], [], [], []
    for ins in insns:
        if ins.mnemonic == "call" and ins.operands and ins.operands[0].type == 2:  # imm
            calls.append(ins.operands[0].imm)
        if ins.mnemonic in ("jmp",) and ins.operands and ins.operands[0].type == 2:
            jmps.append(ins.operands[0].imm)
        if ins.mnemonic.startswith("ret"):
            rets.append(ins.address)
        for op in ins.operands:
            if op.type == 3:  # mem
                m = op.mem
                if m.base == 0 and m.index == 0 and m.disp:
                    memrefs.append((ins.address, m.disp & 0xFFFFFFFF))
    return insns, dict(calls=calls, jmps=jmps, rets=rets, memrefs=memrefs,
                       next_start=ns, limit=limit)

def fmt_ins(ins):
    b = ins.bytes.hex()
    return f"  0x{ins.address:08x}  {b:<24s} {ins.mnemonic} {ins.op_str}"

results = {}
lines = []
queue = [(name, va) for name, va in ENTRIES.items()]
seen = {}
while queue:
    name, va = queue.pop(0)
    if va in seen:
        continue
    insns, info = analyze(va)
    seen[va] = name
    results[name] = dict(va=va, **{k: v for k, v in info.items() if k != "memrefs"},
                         memrefs=[list(x) for x in info["memrefs"]],
                         n_insns=len(insns))
    lines.append(f"===== {name} @ 0x{va:08x}  (limit {info['limit']} bytes, next_start "
                 f"{'0x%08x' % info['next_start'] if info['next_start'] else '-'}) =====")
    for ins in insns:
        lines.append(fmt_ins(ins))
    lines.append("")
    # enqueue internal targets inside the CRT-ish region that are known starts
    for t in set(info["calls"]) | set(info["jmps"]):
        if t in start_set and t not in seen and 0x00B00000 <= t <= 0x00D00000:
            queue.append((f"helper_0x{t:08x}", t))

with open(OUT_TXT, "w") as f:
    f.write("\n".join(lines))
with open(OUT_JSON, "w") as f:
    json.dump(results, f, indent=1)
print(f"routines+helpers analyzed: {len(results)}")
for name, r in results.items():
    print(f"{name:18s} 0x{r['va']:08x} insns={r['n_insns']:4d} rets={[hex(x) for x in r['rets']]} "
          f"calls={[hex(x) for x in r['calls']]} jmps={[hex(x) for x in r['jmps']]}")
