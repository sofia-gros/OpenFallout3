#!/usr/bin/env python3
"""Phase 10a probe 4: full MGEF DATA rows + unusual SPIT / ENCH ENIT rows.
Read-only."""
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

rows = []
def walk(buf):
    pos, n = 0, len(buf)
    while pos + REC_HDR <= n:
        sig = buf[pos:pos+4]
        size = struct.unpack_from('<I', buf, pos+4)[0]
        flags = struct.unpack_from('<I', buf, pos+8)[0]
        form_id = struct.unpack_from('<I', buf, pos+12)[0]
        if sig == b'GRUP':
            walk(buf[pos+REC_HDR:pos+size])
            pos += size
            continue
        data = buf[pos+REC_HDR:pos+REC_HDR+size]
        if flags & 0x40000:
            try: data = zlib.decompress(data)
            except Exception: data = b""
        if sig in (b'MGEF', b'SPEL', b'ENCH'):
            subs = parse_subs(data)
            edid = ""
            for s, p in subs:
                if s == b'EDID':
                    edid = p.rstrip(b'\0').decode('ascii', 'replace')
            for s, p in subs:
                if sig == b'MGEF' and s == b'DATA' and len(p) == 72:
                    d = struct.unpack('<18I', p)
                    rows.append(('MGEF', edid, form_id, d))
                elif sig == b'SPEL' and s == b'SPIT':
                    d = struct.unpack('<4I', p)
                    if d[3] not in (0, 0xcdcdcd00):
                        rows.append(('SPIT!', edid, form_id, d))
                elif sig == b'ENCH' and s == b'ENIT':
                    d = struct.unpack('<4I', p)
                    if d[3] not in (0, 0xcdcdcd00):
                        rows.append(('ENIT!', edid, form_id, d))
        pos += REC_HDR + size

for esm in ESMS:
    with open(os.path.join(DATA, esm), 'rb') as f:
        buf = f.read()
    hsize = struct.unpack_from('<I', buf, 4)[0]
    walk(buf[REC_HDR+hsize:])

print("=== MGEF rows: edid | flags@0 assoc@8 resist@16 light@24 shader@32 shader2@36 sound@48 c16@64 c17@68 ===")
for kind, edid, fid, d in rows:
    if kind == 'MGEF':
        print(f"{edid:38s} fl={d[0]:#010x} assoc={d[2]:#010x} resist={d[4]:#x} light={d[6]:#010x} sh={d[8]:#010x} sh2={d[9]:#010x} snd={d[12]:#010x} c16={d[16]:#x} c17={d[17]:#x}")
print("\n=== unusual SPIT (flags dword3 not 0/CDCDCD00) ===")
for kind, edid, fid, d in rows:
    if kind == 'SPIT!':
        print(f"{edid:38s} type={d[0]} cost={d[1]} level={d[2]} flags={d[3]:#010x}")
print("\n=== unusual ENCH ENIT (dword3 not 0/CDCDCD00) ===")
for kind, edid, fid, d in rows:
    if kind == 'ENIT!':
        print(f"{edid:38s} d0={d[0]} d1={d[1]} d2={d[2]} d3={d[3]:#010x}")
