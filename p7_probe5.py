import struct
ESM = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm"
data = open(ESM, "rb").read()

def parse_tes4_header(d):
    return 24 + struct.unpack_from("<I", d, 4)[0]

def iter_records(d, start, end):
    off = start
    while off + 24 <= end:
        sig = d[off:off+4]
        size = struct.unpack_from("<I", d, off+4)[0]
        if sig == b'GRUP':
            gsize = struct.unpack_from("<I", d, off+4)[0]
            yield from iter_records(d, off+24, off+gsize)
            off += gsize
        else:
            yield off, sig, size
            off += 24 + size

def subs(d, off, size):
    p, end = off+24, off+24+size
    out = []
    while p + 6 <= end:
        s = d[p:p+4]; ln = struct.unpack_from("<H", d, p+4)[0]
        if s == b'XXXX':
            ln2 = struct.unpack_from("<I", d, p+6)[0]
            out.append((d[p+10:p+14], d[p+14:p+14+ln2])); p += 14 + ln2
        else:
            out.append((s, d[p+6:p+6+ln])); p += 6 + ln
    return out

start = parse_tes4_header(data)
want = {'Ammo10mm', 'AmmoMissile', 'AmmoFlamerFuel', 'AmmoShotgunShell', 'Ammo44Magnum', 'AmmoMicrofusionCell', 'AmmoAlienPowerCell'}
for off, sig, size in iter_records(data, start, len(data)):
    if sig != b'AMMO':
        continue
    sl = subs(data, off, size)
    edid = next((b.rstrip(b'\0').decode() for s, b in sl if s == b'EDID'), '')
    if edid in want:
        print(f"--- {edid}")
        for s, b in sl:
            extra = ''
            if s == b'ANAM' and len(b) == 8:
                extra = f" f32={struct.unpack_from('<f', b, 0)[0]} u32@4={struct.unpack_from('<I', b, 4)[0]}"
            if s == b'ONAM':
                extra = f" bytes={b.hex()} as_i32={struct.unpack_from('<i', b, 0)[0] if len(b)>=4 else ''}"
            print(f"   {s.decode()} len={len(b)} hex={b.hex()}{extra}")
