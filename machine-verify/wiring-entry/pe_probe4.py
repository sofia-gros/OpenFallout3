import struct, json, sys
from capstone import Cs, CS_ARCH_X86, CS_MODE_32

EXE = '/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe'
data = open(EXE,'rb').read()
e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
nsec = struct.unpack_from('<H', data, e_lfanew+6)[0]
opt_size = struct.unpack_from('<H', data, e_lfanew+20)[0]
opt = e_lfanew+24
image_base = struct.unpack_from('<I', data, opt+28)[0]
imp_rva = struct.unpack_from('<I', data, opt+96+8)[0]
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
def rva2off(rva): return va2off(image_base + rva)
# imports
iat = {}
d = rva2off(imp_rva)
while True:
    oft, _, _, name_rva, ft = struct.unpack_from('<IIIII', data, d)
    if oft == 0 and ft == 0: break
    thunk = oft or ft
    i = 0
    while True:
        val = struct.unpack_from('<I', data, rva2off(thunk) + i*4)[0]
        if val == 0: break
        if not (val & 0x80000000):
            noff = rva2off(val)
            nm = data[noff+2:data.index(b'\0', noff+2)].decode()
            iat[image_base + ft + i*4] = nm
        i += 1
    d += 20

idx = json.load(open('/home/hatch/workspace/openfallout3/f3_decomp/build/function_index.json'))
addrs = sorted(int(x['address'],16) for x in idx)
import bisect
def fn_end(va):
    i = bisect.bisect_right(addrs, va)
    return addrs[i] if i < len(addrs) else va + 0x200

md = Cs(CS_ARCH_X86, CS_MODE_32)
import re
def disas(va, maxlen=None):
    end = fn_end(va)
    size = min(end - va, maxlen or 0x10000)
    code = data[va2off(va):va2off(va)+size]
    print(f'===== FUN_{va:08x} size={size} =====')
    for ins in md.disasm(code, va):
        ann = ''
        m = re.search(r'\[0x([0-9a-f]+)\]', ins.op_str)
        if ins.mnemonic == 'call':
            if m and int(m.group(1),16) in iat:
                ann = f'  ; {iat[int(m.group(1),16)]}'
            elif ins.op_str.startswith('0x'):
                ann = f'  ; FUN_{int(ins.op_str,16):08x}'
        print(f'0x{ins.address:08x}: {ins.mnemonic} {ins.op_str}{ann}')

for va in [int(x,16) for x in sys.argv[1:]]:
    disas(va)
