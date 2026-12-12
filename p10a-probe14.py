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

mgef_edid = {}
for rt, fid, flags, payload in iter_records(DATA + 'Fallout3.esm'):
    if rt == b'MGEF':
        for sig, d in subrecords(payload):
            if sig == b'EDID':
                mgef_edid[fid] = d.rstrip(b'\0').decode('ascii', 'replace')

for rt, fid, flags, payload in iter_records(DATA + 'Fallout3.esm'):
    if rt != b'SPEL':
        continue
    edid = None
    items = []
    cur = None
    for sig, d in subrecords(payload):
        if sig == b'EDID':
            edid = d.rstrip(b'\0').decode('ascii', 'replace')
        elif sig == b'EFID' and len(d) == 4:
            cur = struct.unpack('<I', d)[0]
        elif sig == b'EFIT' and cur is not None and len(d) >= 20:
            mag = struct.unpack_from('<i', d, 0)[0]
            dur = struct.unpack_from('<I', d, 8)[0]
            av = struct.unpack_from('<i', d, 16)[0]
            items.append((mgef_edid.get(cur, hex(cur)), mag, dur, av))
    if edid and 'Addiction' in edid and 'Buffout' in edid:
        print(edid, hex(fid))
        for it in items:
            print('  ', it)
