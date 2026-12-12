import struct, zlib, collections, glob, os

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
                form = struct.unpack_from('<I', data, pos+12)[0]
                body = data[pos+24:pos+24+size]
                if flags & 0x40000:
                    body = zlib.decompress(body[4:])
                if sig == want:
                    out.append((form, body))
                pos += 24 + size
    parse_group(0, len(data))
    return out

def subs(body):
    i = 0; res = []; override = None
    while i < len(body):
        sig = body[i:i+4].decode('latin1')
        sz = struct.unpack_from('<H', body, i+4)[0]
        d = body[i+6:i+6+sz]
        if sig == 'XXXX':
            override = struct.unpack('<I', d)[0]; i += 6 + sz; continue
        if override is not None:
            d = body[i+6:i+6+override]; sz = override; override = None
        res.append((sig, d)); i += 6 + sz
    return res

DATA = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data'
flags_dist = collections.Counter()
mod_dist = collections.Counter()
edid = {}
relations = []
for path in sorted(glob.glob(os.path.join(DATA, '*.esm'))):
    for form, body in walk(path, b'FACT'):
        ss = subs(body)
        name = ''
        for sig, d in ss:
            if sig == 'EDID':
                name = d.rstrip(b'\0').decode('latin1')
                edid[form] = name
        for sig, d in ss:
            if sig == 'XNAM' and len(d) >= 12:
                tgt, mod, fl = struct.unpack_from('<IiI', d, 0)
                flags_dist[fl] += 1
                mod_dist[mod] += 1
                relations.append((name, form, tgt, mod, fl))

print('XNAM flags distribution:', dict(flags_dist))
print('XNAM modifier distribution (top 15):', mod_dist.most_common(15))
print()
# Known pairs check
def show(a_name, b_name):
    for (nm, f, t, m, fl) in relations:
        if nm == a_name and edid.get(t) == b_name:
            print(f'{a_name} -> {b_name}: modifier={m} flags={fl}')
for a, b in [('Enclave', 'BrotherhoodOfSteel'), ('BrotherhoodOfSteel', 'Enclave'),
             ('Enclave', 'PlayerFaction'), ('RaiderFaction', 'PlayerFaction'),
             ('BrotherhoodOfSteel', 'BrotherhoodOutcasts'), ('BrotherhoodOutcasts', 'BrotherhoodOfSteel'),
             ('CreatureFaction', 'PlayerFaction'), ('Vault101Faction', 'PlayerFaction')]:
    show(a, b)
