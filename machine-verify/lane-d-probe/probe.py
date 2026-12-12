#!/usr/bin/env python3
"""Lane D probe: lift x87 code from the real Fallout3.exe with pypcode (SLEIGH)
and inspect how 80-bit x87 values appear in raw P-code. VM-only, read-only."""
import pypcode
import pefile

EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"

def fmt_vn(v):
    if v is None:
        return "-"
    return f"{v.space.name}[0x{v.offset:x}]:{v.size}"

def show(ctx, data, base, label, max_ins=40):
    print(f"==== {label} (base 0x{base:x}) ====")
    dis = ctx.disassemble(data, base_address=base)
    tr = ctx.translate(data, base_address=base, max_instructions=max_ins)
    # group flat ops by IMARK boundaries
    groups = {}
    cur = None
    for op in tr.ops:
        if op.opcode == pypcode.OpCode.IMARK:
            cur = op.inputs[0].offset
            groups[cur] = []
        elif cur is not None:
            groups[cur].append(op)
    n = 0
    for ins in dis.instructions:
        if n >= max_ins:
            break
        addr = ins.addr.offset
        ops = "; ".join(
            f"{op.opcode.name} {fmt_vn(op.output)} <- " +
            ", ".join(fmt_vn(i) for i in op.inputs)
            for op in groups.get(addr, []))
        print(f"0x{addr:x}: {ins.mnem} {ins.body}   ||  {ops}")
        n += 1
    print()

ctx = pypcode.Context("x86:LE:32:default")

# 1) hand-assembled x87 sequences: check varnode sizes and CALLOTHER stubs
seq = bytes([
    0xD9, 0x45, 0x08,        # FLD dword [ebp+8]
    0xD8, 0x4D, 0x0C,        # FMUL dword [ebp+12]
    0xD8, 0xC1,              # FADD ST(0), ST(1)
    0xDE, 0xE9,              # FSUBRP ST(1), ST(0)
    0xD8, 0xD9,              # FCOMP ST(1)
    0xDF, 0xE0,              # FNSTSW AX
    0xD9, 0x1C, 0x24,        # FSTP dword [esp]
    0xDB, 0x45, 0x08,        # FILD dword [ebp+8]
    0xD9, 0xFE,              # FSIN
    0xD9, 0xF1,              # FYL2X
    0xD9, 0xFD,              # FSCALE
    0xD9, 0xF8,              # FPREM
    0xD9, 0xF5,              # FPREM1
    0xD9, 0xF2,              # FPTAN
    0xD9, 0xFA,              # FSQRT
    0xD9, 0xFC,              # FRNDINT
    0xD9, 0xEA,              # FLDL2E
    0xD9, 0x6D, 0x00,        # FLDCW word [ebp+0]
    0xC3,                    # RET
])
show(ctx, seq, 0x1000, "hand-assembled x87 sequence")

# 2) real bytes at the known x87 boundary row 0x004f6b40 in Fallout3.exe
pe = pefile.PE(EXE, fast_load=True)
base = pe.OPTIONAL_HEADER.ImageBase
print(f"ImageBase = 0x{base:x}")
rva = 0x004F6B40 - base
off = pe.get_offset_from_rva(rva)
with open(EXE, "rb") as f:
    f.seek(off)
    raw = f.read(200)
show(ctx, raw, 0x004F6B40, "Fallout3.exe bytes at VA 0x004f6b40 (boundary row)")

# 3) register map: where do the FPU stack registers live, and how big are they?
for name in sorted(ctx.registers.keys()):
    if "ST" in name.upper() or "TOP" in name.upper():
        v = ctx.registers[name]
        print("REG", name, "offset=0x%x size=%d" % (v.offset, v.size))
