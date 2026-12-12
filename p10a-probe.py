#!/usr/bin/env python3
"""Phase 10a probe: effects-family subrecord size histograms + sample hex dumps.
Read-only on game data. Runs on the PC."""
import os, struct, collections, zlib, sys

DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
ESMS = ["Fallout3.esm", "Anchorage.esm", "ThePitt.esm",
        "BrokenSteel.esm", "PointLookout.esm", "Zeta.esm"]
TARGETS = {b"SPEL", b"MGEF", b"ENCH", b"EFSH", b"ALCH", b"INGR"}
REC_HDR = 24

sizes = collections.defaultdict(collections.Counter)  # (rec,sub) -> Counter(size)
samples = collections.defaultdict(list)               # rec -> [(edid, formid, [(sub,bytes)])]
want_edid = {"Stimpak", "MS11Stimpak", "RestoreHealth", "DamageHealth",
             "FortifyHealth", "ResistDamage", "CureDisease", "FireDamage",
             "FrostDamage", "ShockDamage", "Paralyse", "Invisibility",
             "NightEye", "DetectLife", "RadAway", "RadX", "MedX", "Buffout",
             "Mentats", "Psycho", "Jet", "MS13Mezmeron", "Antibiotics"}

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

def walk(buf, base=0):
    pos = 0
    n = len(buf)
    while pos + REC_HDR <= n:
        sig = buf[pos:pos+4]
        size = struct.unpack_from('<I', buf, pos+4)[0]
        flags = struct.unpack_from('<I', buf, pos+8)[0]
        form_id = struct.unpack_from('<I', buf, pos+12)[0]
        if sig == b'GRUP':
            walk(buf[pos+REC_HDR:pos+size], base+pos+REC_HDR)
            pos += size
            continue
        data = buf[pos+REC_HDR:pos+REC_HDR+size]
        if flags & 0x40000:
            try: data = zlib.decompress(data)
            except Exception: data = b""
        if sig in TARGETS:
            subs = parse_subs(data)
            edid = ""
            for s, p in subs:
                sizes[(sig.decode(), s.decode('ascii', 'replace'))][len(p)] += 1
                if s == b'EDID':
                    edid = p.rstrip(b'\0').decode('ascii', 'replace')
            if len(samples[sig.decode()]) < 3 or edid in want_edid:
                samples[sig.decode()].append((edid, form_id, subs))
        pos += REC_HDR + size

for esm in ESMS:
    path = os.path.join(DATA, esm)
    with open(path, 'rb') as f:
        buf = f.read()
    # TES4 header first
    hsize = struct.unpack_from('<I', buf, 4)[0]
    walk(buf[REC_HDR+hsize:])
    print(f"done {esm}", flush=True)

print("\n=== SIZE HISTOGRAMS (rec, sub) -> {size: count} ===")
for k in sorted(sizes):
    print(k, dict(sorted(sizes[k].items())))

print("\n=== SAMPLES ===")
for rec in sorted(samples):
    for edid, fid, subs in samples[rec]:
        print(f"\n-- {rec} {edid} formid={fid:08X}")
        for s, p in subs:
            txt = ""
            if s in (b'EDID', b'FULL', b'DESC', b'ICON', b'ICO2', b'MODL', b'NAM7'):
                txt = " " + repr(p.rstrip(b'\0').decode('ascii', 'replace'))
            print(f"   {s.decode('ascii','replace')} len={len(p)} {p.hex()}{txt}")
