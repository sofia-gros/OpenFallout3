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

# masters per file (from TES4 MAST, in order)
masters = {}
for fn in ESM_FILES:
    ms = []
    for rt, fid, flags, payload in iter_records(DATA + fn):
        if rt == b'TES4':
            for sig, d in subrecords(payload):
                if sig == b'MAST':
                    ms.append(d.rstrip(b'\0').decode('ascii', 'replace'))
            break
    masters[fn] = ms
print('masters:', masters)

load_idx = {fn: i for i, fn in enumerate(ESM_FILES)}

def globalize(owner, stored):
    top = stored >> 24
    ms = masters[owner]
    if top < len(ms):
        origin = ms[top]
    elif top == len(ms):
        origin = owner
    else:
        return None
    if origin not in load_idx:
        return None
    return (load_idx[origin] << 24) | (stored & 0xFFFFFF), origin

# all MGEF global ids + edids
mgef_global = {}
mgef_edid = {}
for fn in ESM_FILES:
    for rt, fid, flags, payload in iter_records(DATA + fn):
        if rt != b'MGEF':
            continue
        g = globalize(fn, fid)
        edid = None
        for sig, d in subrecords(payload):
            if sig == b'EDID':
                edid = d.rstrip(b'\0').decode('ascii', 'replace')
        if g:
            mgef_global[g[0]] = (fn, edid)
            mgef_edid[(fn, fid & 0xFFFFFF)] = edid

unres = []
total = 0
for fn in ESM_FILES:
    for rt, fid, flags, payload in iter_records(DATA + fn):
        if rt not in (b'SPEL', b'ENCH', b'ALCH', b'INGR'):
            continue
        edid = None
        for sig, d in subrecords(payload):
            if sig == b'EDID':
                edid = d.rstrip(b'\0').decode('ascii', 'replace')
                break
        cur = None
        for sig, d in subrecords(payload):
            if sig == b'EFID' and len(d) == 4:
                cur = struct.unpack('<I', d)[0]
                total += 1
                g = globalize(fn, cur)
                if g is None or g[0] not in mgef_global:
                    unres.append((fn, rt.decode(), edid, hex(cur),
                                  g[1] if g else None,
                                  mgef_edid.get((g[1], cur & 0xFFFFFF)) if g else None))
print('total items:', total, 'unresolved:', len(unres))
for u in unres:
    print(u)
