#!/usr/bin/env python3
"""Phase 7 probe 2: WEAP DNAM statistical decode over all 6 ESMs.
Per-slot (34 x u32) stats split by gun (has NAM0) vs melee (no NAM0);
full DNAM hex for diverse samples. Read-only."""
import os, struct, zlib, collections

DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
ESMS = ["Fallout3.esm", "Anchorage.esm", "BrokenSteel.esm",
        "PointLookout.esm", "ThePitt.esm", "Zeta.esm"]
OUT = open(r"A:\Project\openfo3-re\staging\p7-probe2.txt", "w", encoding="utf-8")
def log(*a): print(*a, file=OUT)

def iter_records(buf, start, end):
    pos = start
    while pos + 24 <= end:
        sig = buf[pos:pos+4]
        size = struct.unpack_from('<I', buf, pos+4)[0]
        if sig == b'GRUP':
            yield from iter_records(buf, pos+24, pos+size)
            pos += size
        else:
            flags = struct.unpack_from('<I', buf, pos+8)[0]
            form_id = struct.unpack_from('<I', buf, pos+12)[0]
            payload = buf[pos+24:pos+24+size]
            if flags & 0x00040000:
                payload = zlib.decompress(payload[4:])
            yield sig.decode('ascii','replace'), form_id, payload
            pos += 24 + size

def subs(data):
    out = []
    pos, n = 0, len(data)
    while pos + 6 <= n:
        sig = data[pos:pos+4]
        sz = struct.unpack_from('<H', data, pos+4)[0]
        if sig == b'XXXX':
            realsz = struct.unpack_from('<I', data, pos+6)[0]
            h2 = pos + 10
            out.append((data[h2:h2+4], data[h2+6:h2+6+realsz]))
            pos = h2 + 6 + realsz
        else:
            out.append((sig, data[pos+6:pos+6+sz]))
            pos += 6 + sz
    return out

SAMPLE_PAT = ('Sledge', 'Knife', 'Ripper', 'Fist', 'Bat', 'FatMan', 'Gatling',
              'Flamer', 'Grenade', 'Mine', '10mmPistol', 'Shotgun', 'Railway')
weapons = []  # (edid, is_gun, data15, dnam, crdt, vnam)
for esm in ESMS:
    with open(os.path.join(DATA, esm), "rb") as f:
        buf = f.read()
    for sig, form_id, payload in iter_records(buf, 0, len(buf)):
        if sig != 'WEAP':
            continue
        ss = subs(payload)
        d = {}
        edid = ''
        for s, p in ss:
            d.setdefault(s, p)
            if s == b'EDID':
                edid = p.rstrip(b'\x00').decode('ascii', 'replace')
        if b'DNAM' not in d or len(d[b'DNAM']) != 136:
            log(f"WARN DNAM len {edid}: {len(d.get(b'DNAM', b''))}")
            continue
        weapons.append((edid, b'NAM0' in d, d.get(b'DATA'), d[b'DNAM'],
                        d.get(b'CRDT'), d.get(b'VNAM')))

log(f"weapons with 136B DNAM: {len(weapons)}  guns={sum(1 for w in weapons if w[1])} melee={sum(1 for w in weapons if not w[1])}")

def f32(b): return struct.unpack('<f', b)[0]
def u32(b): return struct.unpack('<I', b)[0]

log("\n=== DNAM slot stats (offset: gun min..max distinct | melee min..max distinct) ===")
for slot in range(34):
    off = slot * 4
    for group, sel in (('gun', True), ('melee', False)):
        vals = [w[3][off:off+4] for w in weapons if w[1] == sel]
        fs = [f32(v) for v in vals]
        us = [u32(v) for v in vals]
        # plausible float if all in sane range
        if all(-1e5 < x < 1e5 for x in fs) and len(set(us)) > 3:
            desc = f"f32 {min(fs):.4g}..{max(fs):.4g} distinct={len(set(fs))}"
        else:
            desc = f"u32 {min(us)}..{max(us)} distinct={len(set(us))}"
        if group == 'gun':
            g = desc
        else:
            log(f"  @{off:3d} gun[{g}] melee[{desc}]")

log("\n=== DATA(15B) decode check: (value, health, weight, dmg, clip) samples ===")
for edid, is_gun, data, dnam, crdt, vnam in weapons[:6]:
    v, h = struct.unpack_from('<ii', data, 0)
    w, dmg, clip = struct.unpack_from('<f', data, 8)[0], struct.unpack_from('<h', data, 12)[0], data[14]
    log(f"  {edid}: value={v} health={h} weight={w} dmg={dmg} clip={clip}")

log("\n=== CRDT(16B) + VNAM(4B) samples ===")
for edid, is_gun, data, dnam, crdt, vnam in weapons[:10]:
    if crdt and len(crdt) == 16:
        cd, mult = struct.unpack_from('<if', crdt, 0)
        fl, eff = crdt[8], struct.unpack_from('<I', crdt, 12)[0]
        log(f"  {edid}: critDmg(i32)={cd} critMult={mult} byte8={fl} tailForm={eff:08X} vnam={vnam.hex() if vnam else None}")
    else:
        log(f"  {edid}: CRDT len={len(crdt) if crdt else None} VNAM={vnam.hex() if vnam else None}")

log("\n=== Full DNAM dumps (diverse samples) ===")
for edid, is_gun, data, dnam, crdt, vnam in weapons:
    if any(p in edid for p in SAMPLE_PAT):
        slots = []
        for slot in range(34):
            b = dnam[slot*4:slot*4+4]
            fv = f32(b)
            slots.append(f"@{slot*4}={fv:.4g}/{u32(b)}")
        log(f"--- {edid} ({'gun' if is_gun else 'melee'})")
        log("  " + " ".join(slots))
OUT.close()
print("done")
