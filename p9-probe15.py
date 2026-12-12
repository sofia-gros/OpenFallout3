import struct, zlib, glob, os
exec(open(r'A:\Project\openfo3-re\staging\p9-probe6.py').read().split("DATA =")[0])

path = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm'
for form, body in walk(path, b'PERK'):
    ss = subs(body)
    edid = ''
    for sig, d in ss:
        if sig == 'EDID':
            edid = d.rstrip(b'\0').decode('latin1')
    if edid in ('Chemist', 'StrongBack', 'Pyromaniac'):
        for sig, d in ss:
            if sig == 'DATA':
                print(edid, 'DATA', list(d))
