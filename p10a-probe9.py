import struct, collections, zlib

DATA = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data' + '\\'
ESM_FILES = ['Fallout3.esm', 'Anchorage.esm', 'ThePitt.esm',
             'BrokenSteel.esm', 'PointLookout.esm', 'Zeta.esm']
SUBSIZES = {}

def iter_records(path):
    with open(path, 'rb') as f:
        buf = f.read()
    pos = 0
    n = len(buf)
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
    pos = 0
    big = None
    n = len(payload)
    while pos + 6 <= n:
        sig = payload[pos:pos+4]
        sz = struct.unpack_from('<H', payload, pos + 4)[0]
        pos += 6
        if sig == b'XXXX':
            big = struct.unpack_from('<I', payload, pos)[0]
            pos += sz
            continue
        if big is not None:
            sz = big
            big = None
        SUBSIZES.setdefault(sig, collections.Counter())[sz] += 1
        yield sig, payload[pos:pos+sz]
        pos += sz

# MGEF edid -> (formid, av68)
mgef = {}
for fn in ESM_FILES:
    for rt, fid, flags, payload in iter_records(DATA + fn):
        if rt != b'MGEF':
            continue
        edid = None
        for sig, d in subrecords(payload):
            if sig == b'EDID':
                edid = d.rstrip(b'\0').decode('ascii', 'replace')
            elif sig == b'DATA' and len(d) >= 72:
                mgef[(fn, fid)] = (edid, struct.unpack_from('<i', d, 68)[0])

watch = {'FireDamage', 'DamageHealth', 'RestoreHealth', 'FEVDamage',
         'DamageHealthNoResist', 'RestoreHealthStimpak', 'DamageFatigue'}
by_low = {}
for (fn, fid), (edid, av68) in mgef.items():
    if edid in watch:
        by_low.setdefault(fid & 0xFFFFFF, (edid, av68))
usage = collections.defaultdict(list)
for fn in ESM_FILES:
    for rt, fid, flags, payload in iter_records(DATA + fn):
        if rt not in (b'SPEL', b'ENCH', b'ALCH'):
            continue
        cur = None
        for sig, d in subrecords(payload):
            if sig == b'EFID' and len(d) == 4:
                cur = struct.unpack('<I', d)[0]
            elif sig == b'EFIT' and cur is not None and len(d) >= 20:
                mag = struct.unpack_from('<i', d, 0)[0]
                dur = struct.unpack_from('<I', d, 8)[0]
                av = struct.unpack_from('<i', d, 16)[0]
                hit = by_low.get(cur & 0xFFFFFF)
                if hit:
                    usage[hit[0]].append((rt.decode(), av, hit[1], mag, dur))
for edid in sorted(watch):
    rows = usage.get(edid, [])
    avs = collections.Counter(r[1] for r in rows)
    print(edid, 'uses:', len(rows), 'EFIT AV dist:', dict(avs),
          'MGEF av68:', rows[0][2] if rows else None)
