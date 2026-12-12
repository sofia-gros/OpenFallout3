#!/usr/bin/env python3
"""Phase 7 probe 1: WEAP/ARMO/AMMO full subrecord dumps + GMST TSV + WEAP sub length census.
Read-only on game data. Output -> A:\\Project\\openfo3-re\\staging\\p7-probe1.txt"""
import os, struct, zlib, collections, sys

DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
OUT = open(r"A:\Project\openfo3-re\staging\p7-probe1.txt", "w", encoding="utf-8")

def log(*a):
    print(*a, file=OUT)

def iter_records(buf, start, end, depth=0):
    pos = start
    while pos + 24 <= end:
        sig = buf[pos:pos+4]
        size = struct.unpack_from('<I', buf, pos+4)[0]
        if sig == b'GRUP':
            gsize = size
            yield from iter_records(buf, pos+24, pos+gsize, depth+1)
            pos += gsize
        else:
            flags = struct.unpack_from('<I', buf, pos+8)[0]
            form_id = struct.unpack_from('<I', buf, pos+12)[0]
            payload = buf[pos+24:pos+24+size]
            if flags & 0x00040000:
                payload = zlib.decompress(payload[4:])
            yield sig.decode('ascii', 'replace'), form_id, flags, payload
            pos += 24 + size

def subs(data):
    out = []
    pos = 0
    n = len(data)
    while pos + 6 <= n:
        sig = data[pos:pos+4]
        sz = struct.unpack_from('<H', data, pos+4)[0]
        if sig == b'XXXX':
            realsz = struct.unpack_from('<I', data, pos+6)[0]
            h2 = pos + 10
            sig2 = data[h2:h2+4]
            out.append((sig2, data[h2+6:h2+6+realsz]))
            pos = h2 + 6 + realsz
        else:
            out.append((sig, data[pos+6:pos+6+sz]))
            pos += 6 + sz
    return out

WEAP_EDIDS = {"Weap10mmPistol", "WeapHuntingRifle", "WeapAssaultRifle",
              "WeapLaserRifle", "WeapFatMan", "WeapBaseballBat", "WeapMissileLauncher",
              "WeapMinigun", "WeapPlasmaRifle", "WeapSniperRifle"}
ARMO_EDIDS = {"ArmorCombat", "ArmorPower", "ArmorLeather", "OutfitWasteland"}
AMMO_EDIDS = {"Ammo10mm", "Ammo556mm", "AmmoEnergyCell", "AmmoMiniNuke", "AmmoMissile"}

weap_len_census = collections.defaultdict(collections.Counter)
gmst_rows = []
weap_dumped, armo_dumped, ammo_dumped = 0, 0, 0

def dump_rec(kind, form_id, data, limit_hex=80):
    log(f"--- {kind} {form_id:08X}")
    for sig, payload in subs(data):
        s = sig.decode('ascii', 'replace')
        hx = payload[:limit_hex].hex(' ')
        extra = ''
        if s == 'EDID':
            extra = ' = ' + payload.rstrip(b'\x00').decode('ascii', 'replace')
        log(f"  {s} len={len(payload)} [{hx}]{extra}")

with open(os.path.join(DATA, "Fallout3.esm"), "rb") as f:
    buf = f.read()

for sig, form_id, flags, payload in iter_records(buf, 0, len(buf)):
    if sig == 'GMST':
        ss = subs(payload)
        edid = None; val = None
        for s, p in ss:
            if s == b'EDID':
                edid = p.rstrip(b'\x00').decode('ascii', 'replace')
            elif s == b'DATA':
                if len(p) == 4:
                    val = struct.unpack('<f', p)[0]
                else:
                    val = p.rstrip(b'\x00').decode('ascii', 'replace')
        if edid:
            gmst_rows.append((edid, val))
    elif sig == 'WEAP':
        ss = subs(payload)
        edid = None
        for s, p in ss:
            weap_len_census[s.decode('ascii','replace')][len(p)] += 1
            if s == b'EDID':
                edid = p.rstrip(b'\x00').decode('ascii', 'replace')
        if edid in WEAP_EDIDS:
            dump_rec('WEAP ' + str(edid), form_id, payload)
            weap_dumped += 1
    elif sig == 'ARMO':
        ss = subs(payload)
        edid = None
        for s, p in ss:
            if s == b'EDID':
                edid = p.rstrip(b'\x00').decode('ascii', 'replace')
        if edid in ARMO_EDIDS:
            dump_rec('ARMO ' + str(edid), form_id, payload)
            armo_dumped += 1
    elif sig == 'AMMO':
        ss = subs(payload)
        edid = None
        for s, p in ss:
            if s == b'EDID':
                edid = p.rstrip(b'\x00').decode('ascii', 'replace')
        if edid in AMMO_EDIDS:
            dump_rec('AMMO ' + str(edid), form_id, payload)
            ammo_dumped += 1

log(f"\n=== WEAP subrecord length census (Fallout3.esm) ===")
for sig in sorted(weap_len_census):
    log(f"  {sig}: {dict(sorted(weap_len_census[sig].items()))}")
log(f"\n=== GMST ({len(gmst_rows)}) ===")
for edid, val in sorted(gmst_rows):
    log(f"  {edid} = {val}")
log(f"\ndumped: weap={weap_dumped} armo={armo_dumped} ammo={ammo_dumped}")
OUT.close()
print("done")
