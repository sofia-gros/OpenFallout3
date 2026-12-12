import struct, sys, zlib, collections, json

DATA_DIR = r'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data'
FILES = ['Fallout3.esm','Anchorage.esm','ThePitt.esm','BrokenSteel.esm','PointLookout.esm','Zeta.esm']

def walk_records(buf, start, end, depth, out):
    pos = start
    while pos + 24 <= end:
        sig = buf[pos:pos+4]
        size = struct.unpack_from('<I', buf, pos+4)[0]
        if sig == b'GRUP':
            walk_records(buf, pos+24, pos+size, depth+1, out)
            pos += size
        else:
            out.append((sig.decode('latin1'), pos, 24+size))
            pos += 24 + size
    return

def subrecords(buf, pos, size, flags):
    body = buf[pos+24:pos+size]
    if flags & 0x00040000:
        raw = zlib.decompress(body[4:])
    else:
        raw = body
    subs = []
    p = 0
    pending_big = None
    while p + 6 <= len(raw):
        s = raw[p:p+4].decode('latin1')
        sz = struct.unpack_from('<H', raw, p+4)[0]
        p += 6
        if s == 'XXXX':
            pending_big = struct.unpack_from('<I', raw, p)[0]
            p += sz
            continue
        if pending_big is not None:
            sz = pending_big; pending_big = None
        subs.append((s, raw[p:p+sz]))
        p += sz
    return subs

result = {}
for fname in FILES:
    path = DATA_DIR + '\\' + fname
    with open(path,'rb') as f: buf = f.read()
    recs = []
    # TES4 record first
    size0 = struct.unpack_from('<I', buf, 4)[0]
    walk_records(buf, 24+size0, len(buf), 0, recs)
    cams = {}; cpth = {}
    all_ids = {}
    for sig, pos, size in recs:
        fid = struct.unpack_from('<I', buf, pos+12)[0]
        all_ids[fid] = sig
        if sig in ('CAMS','CPTH'):
            flags = struct.unpack_from('<I', buf, pos+8)[0]
            subs = subrecords(buf, pos, size, flags)
            (cams if sig=='CAMS' else cpth)[fid] = subs
    result[fname] = (cams, cpth, all_ids)
    print(f"{fname}: CAMS={len(cams)} CPTH={len(cpth)} total_records={len(recs)}")

# aggregate stats
sig_hist_cams = collections.Counter(); sig_hist_cpth = collections.Counter()
data_sizes = collections.Counter(); cida_sizes = collections.Counter()
snam_total = 0; snam_targets = []; anam_pairs = []
cams_data40 = 0; cams_data32 = 0; cams_other = []
mnams = 0; modls = 0
for fname,(cams,cpth,_) in result.items():
    for fid, subs in cams.items():
        for s,d in subs:
            sig_hist_cams[s]+=1
            if s=='DATA':
                data_sizes[len(d)]+=1
                if len(d)==40: cams_data40+=1
                elif len(d)==32: cams_data32+=1
                else: cams_other.append((fname,fid,len(d)))
            if s=='MNAM': mnams+=1
            if s=='MODL': modls+=1
    for fid, subs in cpth.items():
        for s,d in subs:
            sig_hist_cpth[s]+=1
            if s=='CIDA': cida_sizes[len(d)]+=1
            if s=='SNAM':
                snam_total+=1; snam_targets.append(struct.unpack('<I',d[:4])[0])
            if s=='ANAM':
                anam_pairs.append(struct.unpack('<II', d[:8]))
print('CAMS subrecord hist:', dict(sig_hist_cams))
print('CPTH subrecord hist:', dict(sig_hist_cpth))
print('CAMS DATA sizes:', dict(data_sizes), 'other:', cams_other[:5])
print('CIDA sizes:', dict(cida_sizes))
print('SNAM total:', snam_total, 'MNAM count:', mnams, 'MODL count:', modls)
print('ANAM count:', len(anam_pairs))
json.dump({'snam':snam_targets,'anam':anam_pairs}, open(r'A:\Project\openfo3-re\staging\p12-18-refs.json','w'))
print('refs saved')
