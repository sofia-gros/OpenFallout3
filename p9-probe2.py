#!/usr/bin/env python3
"""Phase 9 probe 2: full hex dumps of RACE/PERK/FACT(ranked)/NPC_ samples +
NPC_ subrecord size histograms + AVIF EDID order, over Fallout3.esm."""
import os, struct, collections, zlib

DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
REC_HDR = 24

def parse_subs(data):
    subs, pos, n = [], 0, len(data)
    while pos + 6 <= n:
        sig = data[pos:pos+4]
        sz = struct.unpack_from('<H', data, pos+4)[0]
        pos += 6
        if sig == b'XXXX':
            sz = struct.unpack_from('<I', data, pos)[0]
            pos += 4
            sig = data[pos:pos+4]
            pos += 6
        subs.append((sig.decode('latin1'), data[pos:pos+sz]))
        pos += sz
    return subs

def walk(buf):
    pos, n = 0, len(buf)
    while pos + REC_HDR <= n:
        sig = buf[pos:pos+4]
        size = struct.unpack_from('<I', buf, pos+4)[0]
        if sig == b'GRUP':
            yield from walk(buf[pos+24:pos+size])
            pos += size
        else:
            flags = struct.unpack_from('<I', buf, pos+8)[0]
            form_id = struct.unpack_from('<I', buf, pos+12)[0]
            payload = buf[pos+REC_HDR:pos+REC_HDR+size]
            if flags & 0x40000:
                try: payload = zlib.decompress(payload[4:])
                except Exception: payload = b''
            yield sig, form_id, payload
            pos += REC_HDR + size

buf = open(os.path.join(DATA, "Fallout3.esm"), 'rb').read()

avif_order = []
npc_sizes = collections.defaultdict(collections.Counter)
shown = collections.Counter()
for sig, form_id, payload in walk(buf):
    s = sig.decode('latin1')
    subs = parse_subs(payload)
    if s == 'AVIF':
        avif_order.append(subs[0][1].rstrip(b'\0').decode('latin1'))
    if s == 'NPC_':
        for ss, sd in subs:
            npc_sizes[ss][len(sd)] += 1
        if shown['NPC_'] < 2:
            shown['NPC_'] += 1
            print(f"===== NPC_ {form_id:08X}")
            for ss, sd in subs:
                t = ''
                if all(32 <= b < 127 or b == 0 for b in sd) and len(sd) > 1:
                    t = ' | ' + sd.rstrip(b'\0').decode('latin1')
                print(f"  {ss} len={len(sd)} hex={sd[:80].hex()}{t}")
            print()
    if s == 'RACE' and shown['RACE'] < 2:
        shown['RACE'] += 1
        print(f"===== RACE {form_id:08X}")
        for ss, sd in subs:
            if ss in ('DATA','ATTR','CNAM','PNAM','UNAM','SNAM','YNAM','VTCK','DNAM','ONAM','EDID'):
                print(f"  {ss} len={len(sd)} hex={sd.hex()}")
        print()
    if s == 'PERK' and shown['PERK'] < 4:
        shown['PERK'] += 1
        print(f"===== PERK {form_id:08X}")
        for ss, sd in subs:
            t = ''
            if all(32 <= b < 127 or b == 0 for b in sd) and len(sd) > 1:
                t = ' | ' + sd.rstrip(b'\0').decode('latin1')
            print(f"  {ss} len={len(sd)} hex={sd[:48].hex()}{t}")
        print()
    if s == 'FACT' and shown['FACT'] < 3 and any(x[0] == 'RNAM' for x in subs):
        shown['FACT'] += 1
        print(f"===== FACT {form_id:08X} (ranked)")
        for ss, sd in subs:
            t = ''
            if all(32 <= b < 127 or b == 0 for b in sd) and len(sd) > 1:
                t = ' | ' + sd.rstrip(b'\0').decode('latin1')
            print(f"  {ss} len={len(sd)} hex={sd[:48].hex()}{t}")
        print()

print("AVIF order (Fallout3.esm walk order):")
for i, e in enumerate(avif_order):
    print(f"  {i}: {e}")
print()
print("NPC_ subrecord sizes (Fallout3.esm):")
for ss in sorted(npc_sizes):
    print(f"  {ss}: {dict(npc_sizes[ss])}")
