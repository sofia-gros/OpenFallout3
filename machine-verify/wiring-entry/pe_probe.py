import struct, sys
from capstone import Cs, CS_ARCH_X86, CS_MODE_32

EXE = '/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe'
data = open(EXE,'rb').read()
e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
assert data[e_lfanew:e_lfanew+4] == b'PE\0\0'
nsec = struct.unpack_from('<H', data, e_lfanew+6)[0]
opt_size = struct.unpack_from('<H', data, e_lfanew+20)[0]
opt = e_lfanew+24
entry_rva = struct.unpack_from('<I', data, opt+16)[0]
image_base = struct.unpack_from('<I', data, opt+28)[0]
print(f'ImageBase=0x{image_base:08x} AddressOfEntryPoint RVA=0x{entry_rva:08x} VA=0x{image_base+entry_rva:08x}')
sections = []
soff = opt+opt_size
for i in range(nsec):
    name = data[soff+i*40:soff+i*40+8].rstrip(b'\0').decode()
    vsz, va, rsz, raw = struct.unpack_from('<IIII', data, soff+i*40+8)
    sections.append((name, va, vsz, raw, rsz))
    print(f'section {name}: RVA=0x{va:08x} vsz=0x{vsz:x} raw=0x{raw:x} rsz=0x{rsz:x}')

def va2off(va):
    rva = va - image_base
    for name, sva, vsz, raw, rsz in sections:
        if sva <= rva < sva + max(vsz, rsz):
            return raw + (rva - sva)
    raise ValueError(hex(va))

md = Cs(CS_ARCH_X86, CS_MODE_32)
md.detail = False

# --- 1. Function prologue/epilogue of 0x006ee300 ---
start, size = 0x006ee300, 3385
off = va2off(start)
code = data[off:off+size]
insns = list(md.disasm(code, start))
print(f'\n--- FUN_006ee300: {len(insns)} insns ---')
for ins in insns[:14]:
    print(f'0x{ins.address:08x}: {ins.mnemonic} {ins.op_str}')
print('...')
for ins in insns:
    if ins.mnemonic == 'ret':
        print(f'RET at 0x{ins.address:08x}: {ins.mnemonic} {ins.op_str}')

# --- 2. References to arg slots [ebp+8..0x14] inside the function ---
import re
for disp in (0x8, 0xc, 0x10, 0x14):
    hits = [ins for ins in insns if re.search(r'ebp \+ 0x%x\]' % disp, ins.op_str)]
    print(f'[ebp+0x{disp:x}] refs: {len(hits)}')
    for ins in hits[:12]:
        print(f'   0x{ins.address:08x}: {ins.mnemonic} {ins.op_str}')

# --- 3. Call sites targeting 0x006ee300 across .text ---
text = [s for s in sections if s[0]=='.text'][0]
traw, trva, trsz = text[3], text[1], text[4]
tbody = data[traw:traw+trsz]
target = 0x006ee300
sites = []
for i in range(len(tbody)-5):
    if tbody[i] == 0xE8:
        rel = struct.unpack_from('<i', tbody, i+1)[0]
        callva = image_base + trva + i
        if callva + 5 + rel == target:
            sites.append(callva)
print(f'\n--- direct call sites to 0x006ee300: {[hex(s) for s in sites]} ---')
for s in sites:
    soff2 = va2off(s-48)
    for ins in md.disasm(data[soff2:soff2+64], s-48):
        mark = ' <== CALL' if ins.address == s else ''
        print(f'0x{ins.address:08x}: {ins.mnemonic} {ins.op_str}{mark}')
        if ins.address > s: break
