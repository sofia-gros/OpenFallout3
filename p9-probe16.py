import struct, zlib, glob, os
exec(open(r'A:\Project\openfo3-re\staging\p9-probe6.py').read().split("DATA =")[0])

path = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm'
# FACT: find Brotherhood-ish factions and their rank titles
for form, body in walk(path, b'FACT'):
    ss = subs(body)
    edid = ''
    for sig, d in ss:
        if sig == 'EDID':
            edid = d.rstrip(b'\0').decode('latin1')
    if 'rother' in edid or 'BoS' in edid or 'Steel' in edid:
        titles = []
        cur = None
        for sig, d in ss:
            if sig == 'RNAM':
                cur = struct.unpack('<i', d)[0]
            elif sig in ('MNAM', 'FNAM'):
                titles.append((cur, sig, d.rstrip(b'\0').decode('latin1')))
        print('FACT', edid, titles[:4])
# PERK: which perks carry SCHR
for form, body in walk(path, b'PERK'):
    ss = subs(body)
    edid = ''
    has_schr = False
    for sig, d in ss:
        if sig == 'EDID':
            edid = d.rstrip(b'\0').decode('latin1')
        if sig == 'SCHR':
            has_schr = True
    if has_schr:
        print('PERK with SCHR:', edid)
