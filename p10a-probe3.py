#!/usr/bin/env python3
"""Phase 10a probe 3: dword column statistics for MGEF DATA (72B), SPIT (16B),
ENCH ENIT (16B), ALCH ENIT (20B). Also builds a FormID->sig index over
Fallout3.esm to test which MGEF DATA columns hold FormIDs of which types.
Read-only."""
import os, struct, collections, zlib

DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
ESMS = ["Fallout3.esm", "Anchorage.esm", "ThePitt.esm",
        "BrokenSteel.esm", "PointLookout.esm", "Zeta.esm"]
REC_HDR = 24

def parse_subs(data):
    out = []
    pos, n = 0, len(data)
    while pos + 6 <= n:
        sig = data[pos:pos+4]
        sz = struct.unpack_from('<H', data, pos+4)[0]
        if sig == b'XXXX':
            realsz = struct.unpack_from('<I', data, pos+6)[0]
            sig = data[pos+10:pos+14]
            payload = data[pos+16:pos+16+realsz]
            pos += 16 + realsz
        else:
            payload = data[pos+6:pos+6+sz]
            pos += 6 + sz
        out.append((sig, payload))
    return out

# pass 1: formid -> sig index over Fallout3.esm only
fid_sig = {}
def index_walk(buf):
    pos, n = 0, len(buf)
    while pos + REC_HDR <= n:
        sig = buf[pos:pos+4]
        size = struct.unpack_from('<I', buf, pos+4)[0]
        form_id = struct.unpack_from('<I', buf, pos+12)[0]
        if sig == b'GRUP':
            index_walk(buf[pos+REC_HDR:pos+size])
            pos += size
            continue
        fid_sig[form_id] = sig.decode('ascii', 'replace')
        pos += REC_HDR + size

with open(os.path.join(DATA, "Fallout3.esm"), 'rb') as f:
    buf = f.read()
hsize = struct.unpack_from('<I', buf, 4)[0]
index_walk(buf[REC_HDR+hsize:])
print(f"indexed {len(fid_sig)} formids from Fallout3.esm")

cols = collections.defaultdict(collections.Counter)   # (kind, colidx) -> Counter(value)
edids = collections.defaultdict(dict)                  # (kind, colidx) -> {value: example edid}

def add_cols(kind, payload, edid, ncols):
    for i in range(ncols):
        v = struct.unpack_from('<I', payload, i*4)[0]
        cols[(kind, i)][v] += 1
        edids[(kind, i)].setdefault(v, edid)

def walk(buf):
    pos, n = 0, len(buf)
    while pos + REC_HDR <= n:
        sig = buf[pos:pos+4]
        size = struct.unpack_from('<I', buf, pos+4)[0]
        flags = struct.unpack_from('<I', buf, pos+8)[0]
        if sig == b'GRUP':
            walk(buf[pos+REC_HDR:pos+size])
            pos += size
            continue
        data = buf[pos+REC_HDR:pos+REC_HDR+size]
        if flags & 0x40000:
            try: data = zlib.decompress(data)
            except Exception: data = b""
        if sig in (b'MGEF', b'SPEL', b'ENCH', b'ALCH'):
            subs = parse_subs(data)
            edid = ""
            for s, p in subs:
                if s == b'EDID':
                    edid = p.rstrip(b'\0').decode('ascii', 'replace')
            for s, p in subs:
                if sig == b'MGEF' and s == b'DATA' and len(p) == 72:
                    add_cols('MGEF_DATA', p, edid, 18)
                elif sig == b'SPEL' and s == b'SPIT' and len(p) == 16:
                    add_cols('SPIT', p, edid, 4)
                elif sig == b'ENCH' and s == b'ENIT' and len(p) == 16:
                    add_cols('ENCH_ENIT', p, edid, 4)
                elif sig == b'ALCH' and s == b'ENIT' and len(p) == 20:
                    add_cols('ALCH_ENIT', p, edid, 5)
        pos += REC_HDR + size

for esm in ESMS:
    with open(os.path.join(DATA, esm), 'rb') as f:
        buf = f.read()
    hsize = struct.unpack_from('<I', buf, 4)[0]
    walk(buf[REC_HDR+hsize:])

for kind in ['MGEF_DATA', 'SPIT', 'ENCH_ENIT', 'ALCH_ENIT']:
    ncols = {'MGEF_DATA': 18, 'SPIT': 4, 'ENCH_ENIT': 4, 'ALCH_ENIT': 5}[kind]
    print(f"\n===== {kind} =====")
    for i in range(ncols):
        c = cols[(kind, i)]
        tot = sum(c.values())
        top = c.most_common(6)
        desc = ", ".join(f"{v:#010x}({n})" for v, n in top)
        # formid resolution test for this column
        resolved = collections.Counter()
        for v, n in c.items():
            if v in fid_sig:
                resolved[fid_sig[v]] += n
        rtxt = f" | resolves: {dict(resolved)}" if resolved else ""
        print(f" col{i:2d} @{i*4:2d}: {len(c)} distinct / {tot}: {desc}{rtxt}")
        if kind == 'MGEF_DATA' and resolved:
            ex = [(v, edids[(kind, i)][v]) for v, _ in top if v in fid_sig][:3]
            print(f"        e.g. {ex}")
