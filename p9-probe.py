#!/usr/bin/env python3
"""Phase 9 probe: dump subrecord size histograms + full hex of sample records
for the character-family types, over Fallout3.esm (samples) — read-only."""
import os, struct, sys, collections, zlib

DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
TARGETS = {b"RACE", b"AVIF", b"PERK", b"FACT", b"CLAS", b"EYES", b"HDPT", b"VTYP"}
REC_HDR = 24

sizes = collections.defaultdict(collections.Counter)   # (rec,sub) -> Counter(size)
order = collections.defaultdict(list)                  # rec -> example subrecord sequence
samples = collections.defaultdict(list)                # rec -> [(formid, [(sig, bytes)])]
counts = collections.Counter()

def parse_subs(data):
    subs = []
    pos, n = 0, len(data)
    while pos + 6 <= n:
        sig = data[pos:pos+4]
        sz = struct.unpack_from('<H', data, pos+4)[0]
        pos += 6
        if sig == b'XXXX':
            sz = struct.unpack_from('<I', data, pos)[0]
            pos += 4
            sig = data[pos:pos+4]
            pos += 6
        subs.append((sig, data[pos:pos+sz]))
        pos += sz
    return subs

def walk_records(buf, base=0):
    pos = 0
    n = len(buf)
    while pos + REC_HDR <= n:
        sig = buf[pos:pos+4]
        size = struct.unpack_from('<I', buf, pos+4)[0]
        if sig == b'GRUP':
            gsize = size
            label = buf[pos+8:pos+12]
            yield from walk_records(buf[pos+24:pos+gsize], base+pos+24)
            pos += gsize
        else:
            flags = struct.unpack_from('<I', buf, pos+8)[0]
            form_id = struct.unpack_from('<I', buf, pos+12)[0]
            payload = buf[pos+REC_HDR:pos+REC_HDR+size]
            if flags & 0x40000:
                try:
                    payload = zlib.decompress(payload[4:])
                except Exception:
                    payload = b''
            yield sig, form_id, payload
            pos += REC_HDR + size

path = os.path.join(DATA, "Fallout3.esm")
buf = open(path, 'rb').read()
for sig, form_id, payload in walk_records(buf):
    if sig not in TARGETS:
        continue
    s = sig.decode()
    counts[s] += 1
    subs = parse_subs(payload)
    for ssig, sdata in subs:
        sizes[(s, ssig.decode('latin1'))][len(sdata)] += 1
    if len(samples[s]) < 3:
        samples[s].append((form_id, subs))
        order[s].append([x[0].decode('latin1') for x in subs])

for s in sorted(counts):
    print(f"### {s} ({counts[s]} records in Fallout3.esm)")
    for (r, ss), c in sorted(sizes.items()):
        if r == s:
            print(f"  {ss}: sizes {dict(c)}")
    for seq in order[s][:1]:
        print("  seq:", " ".join(seq))
    print()

for s in sorted(samples):
    for form_id, subs in samples[s][:2]:
        print(f"===== {s} form {form_id:08X}")
        for ssig, sdata in subs:
            txt = ""
            if all(32 <= b < 127 or b == 0 for b in sdata) and len(sdata) > 1:
                txt = " | " + sdata.rstrip(b"\0").decode('latin1')
            print(f"  {ssig.decode('latin1')} len={len(sdata)} hex={sdata[:64].hex()}{txt}")
        print()
