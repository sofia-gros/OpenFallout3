import struct, zlib

def walk(path, want):
    out = []
    with open(path, 'rb') as f:
        data = f.read()
    def parse_group(pos, end):
        while pos < end:
            sig = data[pos:pos+4]
            if sig == b'GRUP':
                size = struct.unpack_from('<I', data, pos+4)[0]
                parse_group(pos+24, pos+size)
                pos += size
            else:
                size = struct.unpack_from('<I', data, pos+4)[0]
                flags = struct.unpack_from('<I', data, pos+8)[0]
                body = data[pos+24:pos+24+size]
                if flags & 0x40000:
                    body = zlib.decompress(body[4:])
                if sig == want:
                    out.append(body)
                pos += 24 + size
    parse_group(0, len(data))
    return out

def subs(body):
    i = 0; res = []
    while i < len(body):
        sig = body[i:i+4].decode('latin1')
        sz = struct.unpack_from('<H', body, i+4)[0]
        res.append((sig, body[i+6:i+6+sz])); i += 6 + sz
    return res

path = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm'
want_prefixes = ('fAVD', 'fCarry', 'fActionPoint', 'fCrit', 'fHealth', 'fSkill', 'fTag', 'iAV', 'fMoveEncum')
for body in walk(path, b'GMST'):
    ss = subs(body)
    edid = None; val = None
    for sig, d in ss:
        if sig == 'EDID':
            edid = d.rstrip(b'\0').decode('latin1')
        elif sig == 'DATA':
            if len(d) == 4:
                val = struct.unpack('<f', d)[0]
    if edid and any(edid.startswith(p) for p in want_prefixes):
        print(f'{edid} = {val}')
