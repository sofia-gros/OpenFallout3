import struct, zlib
exec(open(r'A:\Project\openfo3-re\staging\p9-probe11.py').read().split("path =")[0])

path = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm'
# walk NPC_ with form ids
import sys
def walk2(path, want, forms):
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
                form = struct.unpack_from('<I', data, pos+12)[0]
                body = data[pos+24:pos+24+size]
                if flags & 0x40000:
                    body = zlib.decompress(body[4:])
                if sig == want and form in forms:
                    out.append((form, body))
                pos += 24 + size
    parse_group(0, len(data))
    return out

for form, body in walk2(path, b'NPC_', {0x00000007, 0x0000000A}):
    print(f'NPC {form:08X}')
    for sig, d in subs(body):
        if sig in ('EDID', 'DATA', 'ACBS', 'DNAM'):
            print(' ', sig, d.hex() if sig != 'EDID' else d)
