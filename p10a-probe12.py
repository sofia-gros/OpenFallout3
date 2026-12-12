import struct, zlib

DATA = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data' + '\\'
ESM_FILES = ['Fallout3.esm', 'Anchorage.esm', 'ThePitt.esm',
             'BrokenSteel.esm', 'PointLookout.esm', 'Zeta.esm']

def iter_records(path):
    with open(path, 'rb') as f:
        buf = f.read()
    pos, n = 0, len(buf)
    while pos + 24 <= n:
        sig = buf[pos:pos+4]
        size, flags, fid = struct.unpack_from('<III', buf, pos + 4)
        if sig == b'GRUP':
            pos += 24
            continue
        payload = buf[pos+24: pos+24+size]
        if flags & 0x40000 and payload:
            try:
                payload = zlib.decompress(payload[4:])
            except zlib.error:
                pass
        yield sig, fid, flags, payload
        pos += 24 + size

def subrecords(payload):
    pos, big, n = 0, None, len(payload)
    while pos + 6 <= n:
        sig = payload[pos:pos+4]
        sz = struct.unpack_from('<H', payload, pos + 4)[0]
        pos += 6
        if sig == b'XXXX':
            big = struct.unpack_from('<I', payload, pos)[0]
            pos += sz
            continue
        if big is not None:
            sz, big = big, None
        yield sig, payload[pos:pos+sz]
        pos += sz

found = 0
for fn in ESM_FILES:
    for rt, fid, flags, payload in iter_records(DATA + fn):
        if (fid & 0xFFFFFF) == 0x14F:
            edid = None
            for sig, d in subrecords(payload):
                if sig == b'EDID':
                    edid = d.rstrip(b'\0').decode('ascii', 'replace')
            print(fn, rt.decode(), hex(fid), 'EDID:', edid)
            found += 1
print('records with low24 == 0x14F:', found)

# Also: which MGEFs sit adjacent (0x148..0x152 range that exist)?
print('--- existing records 0x140..0x160 in Fallout3.esm ---')
for rt, fid, flags, payload in iter_records(DATA + 'Fallout3.esm'):
    if 0x140 <= fid <= 0x160:
        edid = None
        for sig, d in subrecords(payload):
            if sig == b'EDID':
                edid = d.rstrip(b'\0').decode('ascii', 'replace')
        print(hex(fid), rt.decode(), edid)
