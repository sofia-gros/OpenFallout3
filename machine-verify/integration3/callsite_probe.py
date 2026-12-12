#!/usr/bin/env python3
"""Call-site evidence: disassemble the real WinMain body (0x006ee300,
3385 bytes) and, for each call to a target of interest, print the
instructions around the call. Post-call `add esp, N` = caller-clean
(cdecl); its absence with stack args pushed = callee-clean.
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


targets = {int(x, 16) for x in sys.argv[1:]}
start, size = 0x006EE300, 3385
off = va2off(start)
code = d[off:off + size]
md = Cs(CS_ARCH_X86, CS_MODE_32)
insns = list(md.disasm(code, start))
print(f'disassembled {len(insns)} instructions, last addr {insns[-1].address:08x}')
for i, insn in enumerate(insns):
    if insn.mnemonic == 'call' and insn.op_str.startswith('0x'):
        tgt = int(insn.op_str, 16)
        if tgt in targets:
            print(f'--- call to {tgt:08x} at {insn.address:08x}')
            for j in range(max(0, i - 4), min(len(insns), i + 4)):
                mark = '>>' if j == i else '  '
                print(f'  {mark} {insns[j].address:08x}: {insns[j].mnemonic} {insns[j].op_str}')
