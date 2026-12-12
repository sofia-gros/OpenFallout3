import struct, zlib, collections

DATA_DIR = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data'
FILES = ['Fallout3.esm','Anchorage.esm','ThePitt.esm','BrokenSteel.esm','PointLookout.esm','Zeta.esm']

def walk(buf, start, end, out):
    pos = start
    while pos + 24 <= end:
        sig = buf[pos:pos+4]; size = struct.unpack_from('<I', buf, pos+4)[0]
        if sig == b'GRUP':
            walk(buf, pos+24, pos+size, out); pos += size
        else:
            out.append((sig.decode('latin1'), pos, 24+size)); pos += 24+size

def subs(buf, pos, size, flags):
    body = buf[pos+24:pos+size]
    if flags & 0x40000: body = zlib.decompress(body[4:])
    out=[]; p=0; big=None
    while p+6 <= len(body):
        s = body[p:p+4].decode('latin1'); sz = struct.unpack_from('<H', body, p+4)[0]; p+=6
        if s=='XXXX': big=struct.unpack_from('<I',body,p)[0]; p+=sz; continue
        if big is not None: sz=big; big=None
        out.append((s, body[p:p+sz])); p+=sz
    return out

cams_ids=set(); cpth_ids=set(); imad_ids=set()
per_file = {}
for fname in FILES:
    buf = open(DATA_DIR+'\\'+fname,'rb').read()
    recs=[]; s0 = struct.unpack_from('<I', buf, 4)[0]; walk(buf, 24+s0, len(buf), recs)
    d = {}
    for sig,pos,size in recs:
        fid = struct.unpack_from('<I', buf, pos+12)[0]
        flags = struct.unpack_from('<I', buf, pos+8)[0]
        if sig=='CAMS': cams_ids.add(fid); d[fid]=('CAMS', subs(buf,pos,size,flags))
        elif sig=='CPTH': cpth_ids.add(fid); d[fid]=('CPTH', subs(buf,pos,size,flags))
        elif sig=='IMAD': imad_ids.add(fid)
    per_file[fname]=(buf,recs,d)

# Fallout3.esm internal resolution (master index 0: local == global for own records;
# refs to own-file records carry high byte 0)
bad_snam=[]; bad_anam=[]; bad_mnam=[]
for fname,(buf,recs,d) in per_file.items():
    for fid,(sig,ss) in d.items():
        for s,data in ss:
            if sig=='CPTH' and s=='SNAM':
                t = struct.unpack('<I', data[:4])[0]
                if t not in cams_ids: bad_snam.append((fname,fid,t))
            if sig=='CPTH' and s=='ANAM':
                p,v = struct.unpack('<II', data[:8])
                if p and p not in cpth_ids: bad_anam.append((fname,fid,'parent',p))
                if v and v not in cpth_ids: bad_anam.append((fname,fid,'prev',v))
            if sig=='CAMS' and s=='MNAM':
                t = struct.unpack('<I', data[:4])[0]
                if t not in imad_ids: bad_mnam.append((fname,fid,t))
print('SNAM unresolved:', len(bad_snam), bad_snam[:5])
print('ANAM unresolved:', len(bad_anam), bad_anam[:5])
print('MNAM unresolved:', len(bad_mnam), bad_mnam[:5])

# WEAP DNAM scan: any 4-byte-aligned u32 in any WEAP DNAM equal to a CAMS/CPTH id?
hits = collections.Counter()
buf, recs, _ = per_file['Fallout3.esm']
for sig,pos,size in recs:
    if sig!='WEAP': continue
    flags = struct.unpack_from('<I', buf, pos+8)[0]
    for s,data in subs(buf,pos,size,flags):
        if s=='DNAM':
            for off in range(0, len(data)-3, 4):
                v = struct.unpack_from('<I', data, off)[0]
                if v in cams_ids: hits[('CAMS',off)]+=1
                if v in cpth_ids: hits[('CPTH',off)]+=1
print('WEAP DNAM hits on CAMS/CPTH ids:', dict(hits))
