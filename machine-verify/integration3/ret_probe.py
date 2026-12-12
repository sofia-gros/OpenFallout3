#!/usr/bin/env python3
"""Determine calling conventions of canon functions from the real binary.

For each target VA: linear-disassemble from the function start (bounded by
the next known function start) and report every ret / ret imm16, plus the
first instructions (ECX use is thiscall evidence). Caller-clean (cdecl)
functions with stack args end in plain `ret`; callee-clean (stdcall /
thiscall with stack args) end in `ret N` with N = stack-arg bytes.
"""
import struct
import sys

from capstone import CS_ARCH_X86, CS_MODE_32, Cs

EXE = '/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe'
IMAGE_BASE = 0x400000

d = open(EXE, 'rb').read()
lf = struct.unpack_from('<I', d, 0x3c)[0]
nsec = struct.unpack_from('<H', d, lf + 6)[0]
opt = lf + 24
so = opt + struct.unpack_from('<H', d, lf + 20)[0]
secs = []
for i in range(nsec):
    o = so + 40 * i
    vs, va, rs, rp = struct.unpack_from('<IIII', d, o + 8)
    secs.append((va, vs, rp, rs))


def va2off(va):
    rva = va - IMAGE_BASE
    for sva, vs, rp, rs in secs:
        if sva <= rva < sva + max(vs, rs):
            return rp + (rva - sva)
    return None


# merged known function starts for bounds
starts = set()
import csv
import json

with open('/home/hatch/workspace/openfallout3/machine-verify/integration2/work/census_vas.tsv') as f:
    for row in csv.reader(f, delimiter='\t'):
        starts.add(int(row[0], 16))
with open('/home/hatch/workspace/openfallout3/machine-verify/wiring/data/canon_functions.tsv') as f:
    for row in csv.DictReader(f, delimiter='\t'):
        starts.add(int(row['va'], 16))
u = json.load(open('/home/hatch/workspace/openfallout3/f3_decomp/build/units.json'))
for unit in u['units']:
    for fn in unit['functions']:
        starts.add(int(fn['address'], 16))
starts = sorted(starts)

import bisect

md = Cs(CS_ARCH_X86, CS_MODE_32)
md.detail = False

targets = [int(x, 16) for x in sys.argv[1:]]
for va in targets:
    off = va2off(va)
    if off is None:
        print(f'{va:08x}: no section mapping')
        continue
    i = bisect.bisect_right(starts, va)
    bound = starts[i] if i < len(starts) else va + 0x2000
    bound = min(bound, va + 0x2000)
    code = d[off:off + (bound - va)]
    rets = []
    first = []
    ecx_early = False
    for insn in md.disasm(code, va):
        if len(first) < 6:
            first.append(f'{insn.mnemonic} {insn.op_str}'.strip())
            if 'ecx' in insn.op_str or insn.mnemonic == 'mov' and insn.op_str.startswith('ecx'):
                ecx_early = True
        if insn.mnemonic == 'ret':
            rets.append(insn.op_str if insn.op_str else '0')
        if insn.address >= bound:
            break
    print(f'{va:08x}: bound={bound:08x} rets={rets} ecx_early={ecx_early}')
    print(f'   first: {"; ".join(first)}')
