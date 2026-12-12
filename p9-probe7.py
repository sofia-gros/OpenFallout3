import struct, zlib, glob, os
exec(open(r'A:\Project\openfo3-re\staging\p9-probe6.py').read().split("DATA =")[0])

DATA = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data'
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
                relations.append((name, tgt, mod, fl))

names = sorted(set(edid.values()))
print('faction count:', len(names))
print([n for n in names if 'layer' in n or 'rother' in n or 'nclave' in n or 'aider' in n or 'utcast' in n])
print()
for (nm, t, m, fl) in relations:
    tn = edid.get(t, f'{t:08X}')
    if tn == 'PlayerFaction' or nm == 'PlayerFaction':
        print(f'{nm} -> {tn}: modifier={m} flags={fl}')
