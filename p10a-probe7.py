#!/usr/bin/env python3
"""Phase 10a probe 7: EFIT dword column stats over all effect lists.
Arbitrates @8 vs @12 (duration vs area). Read-only."""
import os, struct, collections, zlib

DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
ESMS = ["Fallout3.esm", "Anchorage.esm", "ThePitt.esm",
        "BrokenSteel.esm", "PointLookout.esm", "Zeta.esm"]
REC_HDR = 24

def parse_subs(data):
    out = []
    pos, n = 0, len(data)
    while pos + 6 <= n:
        sig = data[pos:pos+4]
        sz = struct.unpack_from('<H', data, pos+4)[0]
        if sig == b'XXXX':
            realsz = struct.unpack_from('<I', data, pos+6)[0]
            sig = data[pos+10:pos+14]
            payload = data[pos+16:pos+16+realsz]
            pos += 16 + realsz
        else:
            payload = data[pos+6:pos+6+sz]
            pos += 6 + sz
        out.append((sig, payload))
    return out

cols = [collections.Counter() for _ in range(5)]
def walk(buf):
    pos, n = 0, len(buf)
    while pos + REC_HDR <= n:
        sig = buf[pos:pos+4]
        size = struct.unpack_from('<I', buf, pos+4)[0]
        flags = struct.unpack_from('<I', buf, pos+8)[0]
        if sig == b'GRUP':
            walk(buf[pos+REC_HDR:pos+size])
            pos += size
            continue
        data = buf[pos+REC_HDR:pos+REC_HDR+size]
        if flags & 0x40000:
            try: data = zlib.decompress(data)
            except Exception: data = b""
        if sig in (b'SPEL', b'ENCH', b'ALCH', b'INGR'):
            for s, p in parse_subs(data):
                if s == b'EFIT' and len(p) == 20:
                    d = struct.unpack('<5i', p)
                    for i, v in enumerate(d):
                        cols[i][v] += 1
        pos += REC_HDR + size

for esm in ESMS:
    with open(os.path.join(DATA, esm), 'rb') as f:
        buf = f.read()
    hsize = struct.unpack_from('<I', buf, 4)[0]
    walk(buf[REC_HDR+hsize:])

names = ['magnitude@0', 'range@4', 'field@8', 'field@12', 'actor_value@16']
for i, c in enumerate(cols):
    tot = sum(c.values())
    nz = tot - c.get(0, 0)
    top = ", ".join(f"{v}({n})" for v, n in c.most_common(8))
    print(f"{names[i]:16s} total={tot} nonzero={nz}: {top}")
