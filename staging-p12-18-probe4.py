import struct, zlib, collections

DATA_DIR = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data'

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

paths = {}  # fid -> dict
order = []
for fname in ['Fallout3.esm','Zeta.esm']:
    buf = open(DATA_DIR+'\\'+fname,'rb').read()
    recs=[]; s0 = struct.unpack_from('<I', buf, 4)[0]; walk(buf, 24+s0, len(buf), recs)
    for sig,pos,size in recs:
        if sig!='CPTH': continue
        fid = struct.unpack_from('<I', buf, pos+12)[0]
        flags = struct.unpack_from('<I', buf, pos+8)[0]
        ss = subs(buf,pos,size,flags)
        d = {'edid':'','parent':0,'prev':0,'data':None,'nshots':0,'flags':flags}
        for s,data in ss:
            if s=='EDID': d['edid']=data.rstrip(b'\0').decode('latin1')
            elif s=='ANAM': d['parent'],d['prev']=struct.unpack('<II',data[:8])
            elif s=='DATA': d['data']=data[0]
            elif s=='SNAM': d['nshots']+=1
        paths[fid]=d; order.append(fid)

print('total paths', len(paths))
deleted = [f for f,d in paths.items() if d['flags'] & 0x20]
print('deleted-flagged CPTH:', len(deleted))
roots = [f for f,d in paths.items() if d['parent']==0]
print('roots (parent==0):', len(roots), [paths[f]['edid'] for f in roots][:20])
data_hist = collections.Counter(d['data'] for d in paths.values())
print('DATA byte hist:', dict(data_hist))
# sibling groups
groups = collections.defaultdict(list)
for f,d in paths.items(): groups[d['parent']].append(f)
branch = 0; cycles = 0; missing_head = 0
for parent, kids in groups.items():
    prevs = collections.Counter(paths[k]['prev'] for k in kids)
    for pv,c in prevs.items():
        if c>1: branch += 1
    # walk chain
    kidset = set(kids)
    heads = [k for k in kids if paths[k]['prev'] not in kidset]
    if len(heads)!=1: missing_head += 1
    else:
        seen=set(); cur=heads[0]
        while cur in kidset and cur not in seen:
            seen.add(cur)
            nxt = [k for k in kids if paths[k]['prev']==cur]
            cur = nxt[0] if nxt else None
        if len(seen)!=len(kids): cycles += 1
print('sibling groups:', len(groups), 'branching prev:', branch, 'groups without exactly 1 head:', missing_head, 'chain breaks:', cycles)
# depth stats
def depth(f):
    n=0; seen=set()
    while paths[f]['parent'] and paths[f]['parent'] in paths and f not in seen:
        seen.add(f); f=paths[f]['parent']; n+=1
    return n
print('max depth:', max(depth(f) for f in paths))
print('paths with shots:', sum(1 for d in paths.values() if d['nshots']>0), 'total shots refs:', sum(d['nshots'] for d in paths.values()))
print('DATA&0x80 count:', sum(1 for d in paths.values() if d['data'] is not None and d['data']&0x80))
