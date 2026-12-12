import struct, zlib, glob, os
exec(open(r'A:\Project\openfo3-re\staging\p9-probe6.py').read().split("DATA =")[0])

DATA = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data'
seen = {}
for path in sorted(glob.glob(os.path.join(DATA, '*.esm'))):
    for form, body in walk(path, b'AVIF'):
        ss = subs(body)
        edid = full = anam = ''
        for sig, d in ss:
            if sig == 'EDID':
                edid = d.rstrip(b'\0').decode('latin1')
            elif sig == 'FULL':
                full = d.rstrip(b'\0').decode('latin1')
            elif sig == 'ANAM':
                anam = d.rstrip(b'\0').decode('latin1')
        seen[edid] = (form, full, anam, os.path.basename(path))
print(len(seen), 'unique AVIF EDIDs')
for edid in sorted(seen):
    form, full, anam, f = seen[edid]
    print(f'{edid:26} form={form:08X} full={full!r} anam={anam!r} ({f})')
