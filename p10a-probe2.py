#!/usr/bin/env python3
"""Phase 10a probe 2: effect-list subrecord sequences for SPEL/ENCH/ALCH/INGR.
Prints the signature sequence of every record where #EFID != #EFIT, plus a few
full sequences, to pin the framing. Read-only."""
import os, struct, collections, zlib

DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
ESMS = ["Fallout3.esm", "Anchorage.esm", "ThePitt.esm",
        "BrokenSteel.esm", "PointLookout.esm", "Zeta.esm"]
TARGETS = {b"SPEL", b"ENCH", b"ALCH", b"INGR"}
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

seq_counter = collections.Counter()
mismatch = []
total = collections.Counter()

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
        if sig in TARGETS:
            subs = parse_subs(data)
            total[sig] += 1
            nef = sum(1 for s, _ in subs if s == b'EFID')
            net = sum(1 for s, _ in subs if s == b'EFIT')
            edid = ""
            for s, p in subs:
                if s == b'EDID':
                    edid = p.rstrip(b'\0').decode('ascii', 'replace')
            seq = " ".join(f"{s.decode('ascii','replace')}{len(p)}" for s, p in subs)
            seq_counter[(sig.decode(), seq)] += 1
            if nef != net and len(mismatch) < 25:
                mismatch.append((sig.decode(), edid, seq))
        pos += REC_HDR + size

for esm in ESMS:
    with open(os.path.join(DATA, esm), 'rb') as f:
        buf = f.read()
    hsize = struct.unpack_from('<I', buf, 4)[0]
    walk(buf[REC_HDR+hsize:])

print("totals:", dict(total))
print("\n=== MISMATCHED (#EFID != #EFIT) SAMPLES ===")
for t, e, s in mismatch:
    print(t, e, "::", s)
print("\n=== DISTINCT SEQUENCES (top 40) ===")
for (t, s), c in seq_counter.most_common(40):
    print(c, t, "::", s)
