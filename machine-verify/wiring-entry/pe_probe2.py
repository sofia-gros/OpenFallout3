import struct, re
from capstone import Cs, CS_ARCH_X86, CS_MODE_32

EXE = '/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe'
data = open(EXE,'rb').read()
e_lfanew = struct.unpack_from('<I', data, 0x3c)[0]
nsec = struct.unpack_from('<H', data, e_lfanew+6)[0]
opt_size = struct.unpack_from('<H', data, e_lfanew+20)[0]
opt = e_lfanew+24
image_base = struct.unpack_from('<I', data, opt+28)[0]
imp_rva = struct.unpack_from('<I', data, opt+96+8)[0]  # import dir (data dir #1)
sections = []
soff = opt+opt_size
for i in range(nsec):
    name = data[soff+i*40:soff+i*40+8].rstrip(b'\0').decode()
    vsz, va, rsz, raw = struct.unpack_from('<IIII', data, soff+i*40+8)
    sections.append((name, va, vsz, raw, rsz))
def va2off(va):
    rva = va - image_base
    for name, sva, vsz, raw, rsz in sections:
        if sva <= rva < sva + max(vsz, rsz):
            return raw + (rva - sva)
    raise ValueError(hex(va))
def rva2off(rva): return va2off(image_base + rva)

# import table: IAT VA -> name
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
print('imports parsed:', len(iat))

md = Cs(CS_ARCH_X86, CS_MODE_32)
start, size = 0x006ee300, 3385
insns = list(md.disasm(data[va2off(start):va2off(start)+size], start))
by_addr = {ins.address: idx for idx, ins in enumerate(insns)}

def show_ctx(idx, before=10, after=1, label=''):
    print(f'--- {label} ---')
    for ins in insns[max(0,idx-before):idx+after]:
        t = ''
        m = re.search(r'\[0x([0-9a-f]+)\]', ins.op_str)
        if ins.mnemonic == 'call' and m:
            va = int(m.group(1), 16)
            t = f'   ; -> {iat.get(va, "?")}'
        if ins.mnemonic == 'call' and ins.op_str.startswith('0x'):
            t = f'   ; -> FUN_{int(ins.op_str,16):08x}'
        print(f'0x{ins.address:08x}: {ins.mnemonic} {ins.op_str}{t}')

# hInstance use sites per canon: LoadIconA, RegisterClassA, CreateWindowExA, ctor FUN_006e9720
for i, ins in enumerate(insns):
    if ins.mnemonic == 'call':
        m = re.search(r'\[0x([0-9a-f]+)\]', ins.op_str)
        if m and iat.get(int(m.group(1),16)) in ('LoadIconA','RegisterClassA','CreateWindowExA','CreateMutexA'):
            show_ctx(i, 8, 0, iat[int(m.group(1),16)])
        elif ins.op_str == '0x6e9720':
            show_ctx(i, 10, 0, 'globals ctor FUN_006e9720 (thiscall)')

# scan: any esp-relative access to arg2/3/4 slots in entry frame (disp 0x2f0/0x2f4/0x2f8)
for disp in (0x2f0, 0x2f4, 0x2f8):
    hits = [ins for ins in insns if re.search(r'esp \+ 0x%x\]' % disp, ins.op_str)]
    print(f'[esp+0x{disp:x}] (arg slot in entry frame): {len(hits)} refs', [f'0x{h.address:08x}: {h.mnemonic} {h.op_str}' for h in hits[:5]])
# how many times is arg1 slot [esp+0x2ec] read?
hits = [ins for ins in insns if 'esp + 0x2ec]' in ins.op_str]
print(f'[esp+0x2ec] (arg1 slot in entry frame): {len(hits)} refs', [f'0x{h.address:08x}: {h.mnemonic} {h.op_str}' for h in hits[:8]])

print('\n===== width probe =====')
for target in (0x0107a1d8, 0x0106fcc4, 0x010904f8, 0x0107a54c):
    hits = [ins for ins in insns if f'0x{target:x}' in ins.op_str]
    print(f'--- 0x{target:08x}: {len(hits)} refs')
    for h in hits[:6]:
        print(f'   0x{h.address:08x}: {h.mnemonic} {h.op_str}')
