#!/usr/bin/env python3
"""Phase 7 probe 3: GMST typed TSV; BPTD/CSTY/EXPL/PROJ reference dumps;
WEAP AP-cost (@68) verification set; WEAP @36/@40 formid resolution."""
import os, struct, zlib, collections

DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
ESMS = ["Fallout3.esm", "Anchorage.esm", "BrokenSteel.esm",
        "PointLookout.esm", "ThePitt.esm", "Zeta.esm"]
OUT = open(r"A:\Project\openfo3-re\staging\p7-probe3.txt", "w", encoding="utf-8")
TSV = open(r"A:\Project\openfo3-re\staging\p7-gmst.tsv", "w", encoding="utf-8")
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

def edid_of(ss):
    for s, p in ss:
        if s == b'EDID':
            return p.rstrip(b'\x00').decode('ascii', 'replace')
    return ''

def get(ss, sig):
    for s, p in ss:
        if s == sig:
            return p
    return None

form_sig = {}
records = []  # (sig, plugin_idx, form_id, payload)
for pi, esm in enumerate(ESMS):
    with open(os.path.join(DATA, esm), "rb") as f:
        buf = f.read()
    for sig, form_id, payload in iter_records(buf, 0, len(buf)):
        records.append((sig, pi, form_id, payload))
        form_sig[(pi, form_id & 0x00FFFFFF)] = sig

def resolve(pi, fid):
    return form_sig.get((pi, fid & 0x00FFFFFF), '??')

AP_CHECK = {'WeapHuntingRifle', 'WeapFatMan', 'WeapLaserRifle', 'WeapMissileLauncher',
            'WeapMinigun', 'Weap44Magnum', 'WeapCombatShotgun', 'WeapChineseAssaultRifle',
            'WeapFlamer', 'WeapGatlingLaser', 'WeapPlasmaRifle', 'Weap10mmSMG'}

gmst_count = 0
bptd_dumped = 0
for sig, pi, form_id, payload in records:
    ss = subs(payload)
    if sig == 'GMST' and pi == 0:
        edid = edid_of(ss)
        d = get(ss, b'DATA')
        if edid and d is not None:
            gmst_count += 1
            if edid[0] == 'i' and len(d) == 4:
                v = struct.unpack('<i', d)[0]
                TSV.write(f"{edid}\tint\t{v}\n")
            elif edid[0] == 's':
                v = d.rstrip(b'\x00').decode('ascii', 'replace')
                TSV.write(f"{edid}\tstr\t{v}\n")
            elif len(d) == 4:
                v = struct.unpack('<f', d)[0]
                TSV.write(f"{edid}\tfloat\t{v!r}\n")
    elif sig == 'WEAP' and pi == 0:
        edid = edid_of(ss)
        if edid in AP_CHECK:
            dnam = get(ss, b'DNAM')
            data = get(ss, b'DATA')
            dmg = struct.unpack_from('<h', data, 12)[0] if data and len(data) >= 14 else None
            ap = struct.unpack_from('<f', dnam, 68)[0] if dnam else None
            f36 = struct.unpack_from('<I', dnam, 36)[0] if dnam else 0
            f40 = struct.unpack_from('<I', dnam, 40)[0] if dnam else 0
            log(f"APCHK {edid}: dmg={dmg} dnam@68={ap} @36={f36:08X}({resolve(pi, f36)}) @40={f40:08X}({resolve(pi, f40)})")
    elif sig == 'BPTD' and bptd_dumped < 3:
        edid = edid_of(ss)
        parts = []
        cur = None
        for s, p in ss:
            if s == b'BPTN':
                cur = {'name': p.rstrip(b'\x00').decode('ascii', 'replace')}
                parts.append(cur)
            elif s == b'BPND' and cur is not None and len(p) >= 20:
                cur['dmg_mult'] = struct.unpack_from('<f', p, 0)[0]
                cur['flags'] = p[4]; cur['ptype'] = p[5]; cur['health%'] = p[6]
                cur['av'] = struct.unpack('<b', p[7:8])[0]
                cur['tohit'] = p[8]; cur['explode%'] = p[9]
                cur['debris_n'] = struct.unpack_from('<H', p, 10)[0]
        log(f"BPTD {edid} ({len(parts)} parts):")
        for pt in parts:
            log(f"   {pt}")
        bptd_dumped += 1
    elif sig == 'CSTY':
        edid = edid_of(ss)
        if 'Default' in edid or 'default' in edid:
            cstd = get(ss, b'CSTD')
            if cstd and len(cstd) >= 92:
                log(f"CSTY {edid}: bytes0-3={list(cstd[0:4])} mults={[struct.unpack_from('<f', cstd, 4+i*4)[0] for i in range(8)]} bytes36-39={list(cstd[36:40])} ranges40-51={[struct.unpack_from('<f', cstd, 40+i*4)[0] for i in range(3)]} slot52={struct.unpack_from('<I', cstd, 52)[0]} ranges56={[struct.unpack_from('<f', cstd, 56+i*4)[0] for i in range(2)]} bytes64-67={list(cstd[64:68])} slot68={struct.unpack_from('<I', cstd, 68)[0]} ranges72={[struct.unpack_from('<f', cstd, 72+i*4)[0] for i in range(2)]} slot80={struct.unpack_from('<I', cstd, 80)[0]} slot84={struct.unpack_from('<I', cstd, 84)[0]} tail88={struct.unpack_from('<f', cstd, 88)[0]}")
    elif sig == 'EXPL' and pi == 0:
        edid = edid_of(ss)
        if any(k in edid for k in ('Frag', 'Missile', 'FatMan', 'Nuke', 'Mine')) and 'Trap' not in edid:
            d = get(ss, b'DATA')
            if d and len(d) >= 52:
                vals = [struct.unpack_from('<f', d, i*4)[0] for i in range(3)]
                log(f"EXPL {edid}: force={vals[0]} damage={vals[1]} radius={vals[2]} flags={struct.unpack_from('<I', d, 20)[0]} f36={struct.unpack_from('<I', d, 36)[0]} f40={struct.unpack_from('<f', d, 40)[0]} f44={struct.unpack_from('<f', d, 44)[0]} f48={struct.unpack_from('<I', d, 48)[0]}")
    elif sig == 'PROJ' and pi == 0:
        edid = edid_of(ss)
        if any(k in edid for k in ('10mm', '556', 'Shotgun', 'Missile', 'FatMan', 'Laser')) :
            d = get(ss, b'DATA')
            if d and len(d) >= 68:
                log(f"PROJ {edid}: flags={struct.unpack_from('<H', d, 0)[0]} type={struct.unpack_from('<H', d, 2)[0]} gravity={struct.unpack_from('<f', d, 4)[0]} speed={struct.unpack_from('<f', d, 8)[0]} range={struct.unpack_from('<f', d, 12)[0]} tracer={struct.unpack_from('<f', d, 24)[0]} prox={struct.unpack_from('<f', d, 28)[0]} timer={struct.unpack_from('<f', d, 32)[0]} expl={struct.unpack_from('<I', d, 36)[0]:08X} tail={[struct.unpack_from('<I', d, 44+i*4)[0] for i in range(6)]}")

log(f"gmst rows: {gmst_count}")
OUT.close(); TSV.close()
print("done")
