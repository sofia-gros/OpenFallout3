import struct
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
    name = data[soff+i*40:soff+i*40+8].rstrip(b'\0').decode()
    vsz, va, rsz, raw = struct.unpack_from('<IIII', data, soff+i*40+8)
    sections.append((name, va, vsz, raw, rsz))
def va2off(va):
    rva = va - image_base
    for name, sva, vsz, raw, rsz in sections:
        if sva <= rva < sva + max(vsz, rsz):
            return raw + (rva - sva)
    raise ValueError(hex(va))
def cstr(va, maxlen=200):
    off = va2off(va)
    end = data.index(b'\0', off)
    return data[off:min(end, off+maxlen)].decode('ascii', 'replace')
def dword(va):
    return struct.unpack_from('<I', data, va2off(va))[0]

for va, label in [(0x00e114bc,'mutex name'), (0x00e11488,'msg: already running'),
                  (0x00e11454,'msg: remote session'), (0x00de72a0,'msg caption')]:
    print(f'0x{va:08x} {label}: {cstr(va)!r}')
for va in (0x00f6dd88, 0x00f6dd8c, 0x00f6dd94):
    v = dword(va)
    print(f'cell 0x{va:08x} initial dword = 0x{v:08x}', end='')
    try:
        print(f' -> string: {cstr(v)!r}' if v >= image_base else '')
    except Exception as e:
        print(f' (not a string ptr: {e})')
# path2 buffer source: FUN_006e4c30 fills path2 (GetModuleFileName-like?) - check .rdata around 0xe113f0 (alloc tag string) and 0xe113e8/0xe113d4/0xe113c4
for va, label in [(0x00e113f0,'alloc tag file str'), (0x00e113e8,'str'), (0x00e113d4,'launcher suffix'), (0x00e113c4,'shutdown str')]:
    try: print(f'0x{va:08x} {label}: {cstr(va)!r}')
    except Exception as e: print(f'0x{va:08x} {label}: {e}')
