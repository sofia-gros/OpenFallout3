import struct, sys, zlib
sys.path.insert(0, r'A:\Project\openfo3-re\tools')
# Minimal ESM walker: reuse pattern from earlier probes.
import os

DATA = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm'

def read_records(path, want):
    out = []
    with open(path, 'rb') as f:
        data = f.read()
    n = len(data)
    pos = 0
    def parse_group(pos, end):
        while pos < end:
            sig = data[pos:pos+4]
            if sig == b'GRUP':
                size = struct.unpack_from('<I', data, pos+4)[0]
                parse_group(pos+24, pos+size)
                pos += size
            else:
                size = struct.unpack_from('<I', data, pos+4)[0]
                flags = struct.unpack_from('<I', data, pos+8)[0]
                form = struct.unpack_from('<I', data, pos+12)[0]
                body = data[pos+24:pos+24+size]
                if flags & 0x40000:
                    body = zlib.decompress(body[4:])
                if sig == want:
                    out.append((form, body))
                pos += 24 + size
        return
    parse_group(0, n)
    return out

def subs(body):
    i = 0
    res = []
    override = None
    while i < len(body):
        sig = body[i:i+4].decode('latin1')
        sz = struct.unpack_from('<H', body, i+4)[0]
        d = body[i+6:i+6+sz]
        if sig == 'XXXX':
            override = struct.unpack('<I', d)[0]
            i += 6 + sz
            continue
        if override is not None:
            d = body[i+6:i+6+override]
            sz = override
            override = None
        res.append((sig, d))
        i += 6 + sz
    return res

for form, body in read_records(DATA, b'RACE')[:4]:
    for sig, d in subs(body):
        if sig in ('DESC', 'NAM2', 'EDID'):
            print(f"{form:08X} {sig} len={len(d)} {d[:40]!r}")
    print('---')
