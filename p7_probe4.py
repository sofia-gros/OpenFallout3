import struct, sys
from collections import OrderedDict
ESM = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm"
data = open(ESM, "rb").read()

def parse_tes4_header(d):
    sig, size = d[0:4], struct.unpack_from("<I", d, 4)[0]
    return 24 + size

def iter_records(d, start, end, depth=0):
    off = start
    while off + 24 <= end:
        sig = d[off:off+4]
        size = struct.unpack_from("<I", d, off+4)[0]
        if sig == b'GRUP':
            gsize = struct.unpack_from("<I", d, off+4)[0]
            yield from iter_records(d, off+24, off+gsize, depth+1)
            off += gsize
        else:
            yield off, sig, size
            off += 24 + size

def subs(d, off, size):
    p, end = off+24, off+24+size
    formid = struct.unpack_from("<I", d, off+12)[0]
    out = []
    while p + 6 <= end:
        s = d[p:p+4]; ln = struct.unpack_from("<H", d, p+4)[0]
        if s == b'XXXX':
            ln2 = struct.unpack_from("<I", d, p+6)[0]
            s2 = d[p+10:p+14]
            out.append((s2, d[p+14:p+14+ln2])); p += 14 + ln2
        else:
            out.append((s, d[p+6:p+6+ln])); p += 6 + ln
    return formid, out

def edid_of(sl):
    for s, b in sl:
        if s == b'EDID': return b.rstrip(b'\0').decode('ascii', 'replace')
    return ''

start = parse_tes4_header(data)
avifs = []
bptds = {}
crdt23_nonzero = 0
crdt_total = 0
for off, sig, size in iter_records(data, start, len(data)):
    if sig == b'AVIF':
        fid, sl = subs(data, off, size)
        avifs.append((fid, edid_of(sl)))
    elif sig == b'BPTD':
        fid, sl = subs(data, off, size)
        parts = []
        cur = None
        for s, b in sl:
            if s == b'BPTN':
                cur = {'name': b.rstrip(b'\0').decode('ascii','replace')}
                parts.append(cur)
            elif s == b'BPND' and cur is not None and len(b) >= 48:
                v = struct.unpack_from('<fififif', b, 0)
                cur['dmg_mult'], cur['health_pct'], cur['av'] = v[0], v[1], v[2]
                cur['tohit'] = struct.unpack_from('<B', b, 32)[0]
                cur['explode_chance'] = struct.unpack_from('<B', b, 33)[0]
        bptds[edid_of(sl)] = parts
    elif sig == b'WEAP':
        fid, sl = subs(data, off, size)
        for s, b in sl:
            if s == b'CRDT':
                crdt_total += 1
                if len(b) >= 4 and (b[2] != 0 or b[3] != 0):
                    crdt23_nonzero += 1

print("=== AVIF (file order) ===")
for i, (fid, e) in enumerate(avifs):
    print(f"idx? {i:2d} formid {fid:08x} {e}")
print("\n=== BPTD EDIDs ===")
print(", ".join(bptds.keys()))
for name, parts in bptds.items():
    if 'human' in name.lower() or 'default' in name.lower() or 'super' in name.lower():
        print(f"--- {name}")
        for p in parts:
            print(f"   {p.get('name')}: mult {p.get('dmg_mult')} hp% {p.get('health_pct')} av {p.get('av')} tohit {p.get('tohit')} explode {p.get('explode_chance')}")
print(f"\nCRDT weapons: {crdt_total}, bytes[2:4] nonzero: {crdt23_nonzero}")
