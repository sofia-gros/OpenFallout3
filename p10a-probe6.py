#!/usr/bin/env python3
"""Phase 10a probe 6: 4-byte CTDA subrecords in effect lists — content + context.
Read-only."""
import os, struct, zlib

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

found = []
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
            subs = parse_subs(data)
            if any(s == b'CTDA' and len(p) == 4 for s, p in subs):
                edid = ""
                for s, p in subs:
                    if s == b'EDID':
                        edid = p.rstrip(b'\0').decode('ascii', 'replace')
                seq = " ".join(
                    f"{s.decode()}{len(p)}" + (f"={p.hex()}" if s == b'CTDA' and len(p) == 4 else "")
                    for s, p in subs)
                found.append((sig.decode(), edid, seq))
        pos += REC_HDR + size

for esm in ESMS:
    with open(os.path.join(DATA, esm), 'rb') as f:
        buf = f.read()
    hsize = struct.unpack_from('<I', buf, 4)[0]
    walk(buf[REC_HDR+hsize:])

print(f"{len(found)} records with 4-byte CTDA")
for t, e, s in found:
    print(t, e, "::", s)
