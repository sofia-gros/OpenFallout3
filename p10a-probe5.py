#!/usr/bin/env python3
"""Phase 10a probe 5: EFSH DATA column stats (size-308 subset) + shorter-form
prefix comparison. Read-only."""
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

datas = []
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
        if sig == b'EFSH':
            subs = parse_subs(data)
            edid = ""
            for s, p in subs:
                if s == b'EDID':
                    edid = p.rstrip(b'\0').decode('ascii', 'replace')
            for s, p in subs:
                if s == b'DATA':
                    datas.append((edid, p))
        pos += REC_HDR + size

for esm in ESMS:
    with open(os.path.join(DATA, esm), 'rb') as f:
        buf = f.read()
    hsize = struct.unpack_from('<I', buf, 4)[0]
    walk(buf[REC_HDR+hsize:])

full = [p for _, p in datas if len(p) == 308]
print(f"EFSH DATA total {len(datas)}, size308 {len(full)}")
cols = collections.defaultdict(collections.Counter)
for p in full:
    for i in range(77):
        cols[i][struct.unpack_from('<I', p, i*4)[0]] += 1
for i in range(40):
    c = cols[i]
    top = ", ".join(f"{v:#010x}({n})" for v, n in c.most_common(4))
    print(f" col{i:2d} @{i*4:3d}: {len(c)} distinct: {top}")
print("\nshorter forms (edid, len, first 16 bytes hex):")
for edid, p in datas:
    if len(p) != 308:
        print(f" {edid:28s} len={len(p)} head={p[:16].hex()} tail={p[-16:].hex()}")
print("\nsize308 tail cols 60..76:")
for i in range(60, 77):
    c = cols[i]
    top = ", ".join(f"{v:#010x}({n})" for v, n in c.most_common(4))
    print(f" col{i:2d} @{i*4:3d}: {len(c)} distinct: {top}")
