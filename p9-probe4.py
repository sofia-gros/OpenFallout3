#!/usr/bin/env python3
"""Phase 9 probe 4: RACE DATA skill boosts scan; FACT CNAM sample; NPC 25B DATA;
RACE full part-list dump of Caucasian; PERK first-DATA size census per file."""
import os, struct, collections, zlib

DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
ESMS = ["Fallout3.esm", "Anchorage.esm", "BrokenSteel.esm",
        "PointLookout.esm", "ThePitt.esm", "Zeta.esm"]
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
            yield sig.decode('latin1'), form_id, payload
            pos += REC_HDR + size

perk_first_data = collections.Counter()
for esm in ESMS:
    buf = open(os.path.join(DATA, esm), 'rb').read()
    for sig, fid, payload in walk(buf):
        subs = parse_subs(payload)
        edid = next((sd.rstrip(b'\0').decode('latin1') for ss, sd in subs if ss == 'EDID'), '?')
        if sig == 'RACE':
            data = next(sd for ss, sd in subs if ss == 'DATA')
            boosts = [(struct.unpack_from('<b', data, i*2)[0], struct.unpack_from('<b', data, i*2+1)[0]) for i in range(7)]
            flags, mh, fh, mw, fw = struct.unpack_from('<Iffff', data, 14)
            tail = struct.unpack_from('<H', data, 34)[0]
            if any(b != 0 for _, b in boosts) or flags or tail:
                print(f"RACE {edid}: boosts={boosts} flags={flags:#x} h={mh}/{fh} w={mw}/{fw} tail={tail}")
            if edid == 'Caucasian':
                print(f"== RACE Caucasian {fid:08X} full sequence:")
                for ss, sd in subs:
                    print(f"   {ss} len={len(sd)} {sd[:40].hex()}")
        if sig == 'FACT':
            for ss, sd in subs:
                if ss == 'CNAM':
                    print(f"FACT {edid} CNAM hex={sd.hex()} as f32={struct.unpack('<f', sd)[0]} as u32={struct.unpack('<I', sd)[0]}")
                    break
        if sig == 'NPC_':
            for ss, sd in subs:
                if ss == 'DATA' and len(sd) == 25:
                    print(f"NPC_ {edid} DATA25 hex={sd.hex()}")
        if sig == 'PERK':
            seen_prke = False
            for ss, sd in subs:
                if ss == 'PRKE': seen_prke = True
                if ss == 'DATA' and not seen_prke:
                    perk_first_data[(esm, len(sd))] += 1
                    if len(sd) != 5:
                        print(f"PERK {edid} ({esm}) perk-DATA len={len(sd)} hex={sd.hex()}")
                    break
print("perk-level DATA sizes:", dict(perk_first_data))
