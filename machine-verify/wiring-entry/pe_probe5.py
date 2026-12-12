import struct, re
from capstone import Cs, CS_ARCH_X86, CS_MODE_32
EXE = '/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe'
data = open(EXE,'rb').read()
e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
nsec = struct.unpack_from('<H', data, e_lfanew+6)[0]
opt_size = struct.unpack_from('<H', data, e_lfanew+20)[0]
opt = e_lfanew+24
image_base = struct.unpack_from('<I', data, opt+28)[0]
sections = []
soff = opt+opt_size
for i in range(nsec):
    name = data[soff+i*40:soff+i*40+8].rstrip(b'\0').decode(errors='replace')
    vsz, va, rsz, raw = struct.unpack_from('<IIII', data, soff+i*40+8)
    sections.append((name, va, vsz, raw, rsz))
def va2off(va):
    rva = va - image_base
    for name, sva, vsz, raw, rsz in sections:
        if sva <= rva < sva + max(vsz, rsz):
            return raw + (rva - sva)
    raise ValueError(hex(va))
md = Cs(CS_ARCH_X86, CS_MODE_32)
start, size = 0x006ee300, 3385
insns = list(md.disasm(data[va2off(start):va2off(start)+size], start))
for target in (0x0108f208, 0x0108ee09, 0x00f6e04c, 0x0117c000):
    hits = [ins for ins in insns if f'0x{target:x}' in ins.op_str]
    print(f'--- 0x{target:08x}: {len(hits)} refs')
    for h in hits[:8]:
        print(f'   0x{h.address:08x}: {h.mnemonic} {h.op_str}')
