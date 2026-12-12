import struct, zlib

path = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data\Fallout3.esm'
buf = open(path,'rb').read()

def walk(buf, start, end, out):
    pos = start
    while pos + 24 <= end:
        sig = buf[pos:pos+4]
        size = struct.unpack_from('<I', buf, pos+4)[0]
        if sig == b'GRUP':
            walk(buf, pos+24, pos+size, out); pos += size
        else:
            out.append((sig.decode('latin1'), pos, 24+size)); pos += 24+size

recs = []
size0 = struct.unpack_from('<I', buf, 4)[0]
walk(buf, 24+size0, len(buf), recs)

def subs(pos, size, flags):
    body = buf[pos+24:pos+size]
    if flags & 0x40000: body = zlib.decompress(body[4:])
    out=[]; p=0; big=None
    while p+6 <= len(body):
        s = body[p:p+4].decode('latin1'); sz = struct.unpack_from('<H', body, p+4)[0]; p+=6
        if s=='XXXX': big=struct.unpack_from('<I',body,p)[0]; p+=sz; continue
        if big is not None: sz=big; big=None
        out.append((s, body[p:p+sz])); p+=sz
    return out

shown_cpth = 0; shown_cams36 = 0
for sig,pos,size in recs:
    fid = struct.unpack_from('<I', buf, pos+12)[0]
    flags = struct.unpack_from('<I', buf, pos+8)[0]
    if sig=='CPTH' and shown_cpth < 3:
        ss = subs(pos,size,flags)
        print(f'CPTH 0x{fid:08X}:', [(s,len(d)) for s,d in ss])
        for s,d in ss:
            if s=='EDID': print('   EDID', d)
            if s=='DATA': print('   DATA', d.hex())
            if s=='ANAM': print('   ANAM parent=%08X prev=%08X' % struct.unpack('<II', d[:8]))
            if s=='SNAM': print('   SNAM %08X' % struct.unpack('<I', d[:4])[0])
            if s=='CTDA': print('   CTDA', d.hex())
        shown_cpth += 1
    if sig=='CAMS':
        ss = subs(pos,size,flags)
        for s,d in ss:
            if s=='DATA' and len(d)==36 and shown_cams36 < 2:
                print(f'CAMS36 0x{fid:08X}:', [(x,len(y)) for x,y in ss])
                print('   DATA36', d.hex())
                shown_cams36 += 1
