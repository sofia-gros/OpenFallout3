import struct, zlib
exec(open(r'A:\Project\openfo3-re\staging\p9-probe11.py').read().split("path =")[0])

path = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm'
keys = ('ealth', 'oison', 'adResist', 'rit', 'atigue', 'arma', 'peed')
for body in walk(path, b'GMST'):
    ss = subs(body)
    edid = None; val = None
    for sig, d in ss:
        if sig == 'EDID':
            edid = d.rstrip(b'\0').decode('latin1')
        elif sig == 'DATA' and len(d) == 4:
            val = struct.unpack('<f', d)[0]
    if edid and any(k in edid for k in keys) and ('AVD' in edid or 'Health' in edid):
        print(f'{edid} = {val}')
