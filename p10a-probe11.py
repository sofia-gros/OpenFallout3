import struct, zlib

DATA = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data' + '\\'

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

for target in (0x14E, 0x14F, 0x150):
    for rt, fid, flags, payload in iter_records(DATA + 'Fallout3.esm'):
        if fid == target:
            subs = [(s.decode('ascii', 'replace'), d) for s, d in subrecords(payload)]
            edid = next((d.rstrip(b'\0').decode('ascii', 'replace') for s, d in subs if s == 'EDID'), None)
            print(hex(target), rt.decode(), 'EDID:', edid, 'subs:', [s for s, _ in subs])
            for s, d in subs:
                if s == 'DATA':
                    print('  DATA len', len(d), d.hex())
            break
