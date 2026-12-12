import struct, collections, zlib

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

efit_avs = collections.Counter()
mgef_avs = collections.Counter()
for fn in ESM_FILES:
    for rt, fid, flags, payload in iter_records(DATA + fn):
        if rt == b'MGEF':
            for sig, d in subrecords(payload):
                if sig == b'DATA' and len(d) >= 72:
                    mgef_avs[struct.unpack_from('<i', d, 68)[0]] += 1
        elif rt in (b'SPEL', b'ENCH', b'ALCH', b'INGR'):
            for sig, d in subrecords(payload):
                if sig == b'EFIT' and len(d) >= 20:
                    efit_avs[struct.unpack_from('<i', d, 16)[0]] += 1
in_range_efit = {k: v for k, v in efit_avs.items() if 62 <= k <= 71}
in_range_mgef = {k: v for k, v in mgef_avs.items() if 62 <= k <= 71}
print('EFIT AVs in 62..=71:', in_range_efit)
print('MGEF av68 in 62..=71:', in_range_mgef)
print('EFIT AV set:', sorted(efit_avs))
print('MGEF av68 set:', sorted(mgef_avs))
