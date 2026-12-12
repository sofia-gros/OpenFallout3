#!/usr/bin/env python3
"""Door census for the DOOR+SLOPE diagnosis lane (Phase 1, read-only on game data).

Scope: Fallout3.esm. Extracts DOOR bases, WRLD/CELL structure with child REFRs,
then the MegatonWorld door population closed over XTEL links, and classifies each
door by the port's own activation rules (loader/cell.rs, interact.rs,
action/interact.rs, action/door.rs). Also scans each distinct door model's NIF
(from the BSAs) for NiTransformController / collision presence, and dumps
slope/step/havok-related GMSTs for the slope arbitration.
"""
import os, struct, json, zlib, sys, collections

DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
ESM = os.path.join(DATA, "Fallout3.esm")
OUT = r"A:\Project\openfo3-re\staging\diag-door-census.json"

# ---------------------------------------------------------------- ESM walking
class Esm:
    def __init__(self, path):
        self.f = open(path, 'rb')
        self.buf = self.f.read()
        self.n = len(self.buf)

    def u32(self, p): return struct.unpack_from('<I', self.buf, p)[0]
    def i32(self, p): return struct.unpack_from('<i', self.buf, p)[0]

    def record_data(self, start):
        """start points at record header (24B). Returns (type, flags, formid, data bytes)."""
        typ = self.buf[start:start+4]
        size = self.u32(start+4)
        flags = self.u32(start+8)
        formid = self.u32(start+12)
        raw = self.buf[start+24:start+24+size]
        if flags & 0x00040000:
            raw = zlib.decompress(raw[4:])
        return typ, flags, formid, raw

    @staticmethod
    def subrecords(data):
        pos, n = 0, len(data)
        while pos + 6 <= n:
            sig = data[pos:pos+4]
            sz = struct.unpack_from('<H', data, pos+4)[0]
            if sig == b'XXXX':
                realsz = struct.unpack_from('<I', data, pos+6)[0]
                sig2 = data[pos+10:pos+14]
                payload = data[pos+16:pos+16+realsz]
                yield sig2, payload
                pos += 16 + realsz
            else:
                yield sig, data[pos+6:pos+6+sz]
                pos += 6 + sz

def zstr(b):
    return b.split(b'\x00')[0].decode('cp1252', errors='replace')

esm = Esm(ESM)
buf = esm.buf

door_bases = {}       # formid -> {edid, model, fnam, scri}
worlds = {}           # formid -> edid
cells = {}            # formid -> {edid, world(formid|None), grid, interior, refrs:[...]}
gmst_hits = {}

def parse_refr(typ, flags, formid, data):
    r = {'form_id': formid, 'rtype': typ.decode('ascii', 'replace'),
         'rec_flags': flags, 'base': 0, 'edid': '', 'pos': None,
         'xtel': None, 'xloc': None, 'xesp': None}
    for sig, payload in Esm.subrecords(data):
        if sig == b'NAME' and len(payload) >= 4:
            r['base'] = struct.unpack_from('<I', payload, 0)[0]
        elif sig == b'EDID':
            r['edid'] = zstr(payload)
        elif sig == b'DATA' and len(payload) >= 24:
            r['pos'] = list(struct.unpack_from('<6f', payload, 0))
        elif sig == b'XTEL' and len(payload) >= 28:
            vals = struct.unpack_from('<I6f', payload, 0)
            fl = struct.unpack_from('<I', payload, 28)[0] if len(payload) >= 32 else 0
            r['xtel'] = {'dest_door': vals[0], 'pos': list(vals[1:4]),
                         'rot': list(vals[4:7]), 'flags': fl}
        elif sig == b'XLOC' and len(payload) >= 8:
            lvl = payload[0]
            key = struct.unpack_from('<I', payload, 4)[0]
            fl = struct.unpack_from('<I', payload, 8)[0] if len(payload) >= 12 else 0
            r['xloc'] = {'level': lvl, 'key': key, 'flags': fl}
        elif sig == b'XESP' and len(payload) >= 8:
            r['xesp'] = {'parent': struct.unpack_from('<I', payload, 0)[0],
                         'flags': struct.unpack_from('<I', payload, 4)[0]}
    return r

def parse_cell(formid, data):
    c = {'form_id': formid, 'edid': '', 'grid': None, 'flags': None, 'refrs': []}
    for sig, payload in Esm.subrecords(data):
        if sig == b'EDID':
            c['edid'] = zstr(payload)
        elif sig == b'XCLC' and len(payload) >= 8:
            c['grid'] = list(struct.unpack_from('<2i', payload, 0))
        elif sig == b'DATA' and len(payload) >= 1:
            c['flags'] = payload[0]
    return c

def collect_refrs(start, end, cell):
    """Recursively collect REFR/ACHR/ACRE records in [start,end) into cell."""
    pos = start
    while pos + 8 <= end:
        sig = buf[pos:pos+4]
        if sig == b'GRUP':
            size = esm.u32(pos+4)
            collect_refrs(pos+24, pos+size, cell)
            pos += size
        else:
            size = esm.u32(pos+4)
            if sig in (b'REFR', b'ACHR', b'ACRE'):
                typ, flags, formid, data = esm.record_data(pos)
                cell['refrs'].append(parse_refr(typ, flags, formid, data))
            pos += 24 + size

def walk(start, end, world_ctx):
    pos = start
    current_cell = None
    while pos + 8 <= end:
        sig = buf[pos:pos+4]
        if sig == b'GRUP':
            size = esm.u32(pos+4)
            label = buf[pos+8:pos+12]
            gtype = esm.i32(pos+12)
            if gtype in (6, 8, 9, 10) and current_cell is not None \
               and struct.unpack('<I', label)[0] == current_cell['form_id']:
                collect_refrs(pos+24, pos+size, current_cell)
            else:
                walk(pos+24, pos+size, world_ctx)
            pos += size
        else:
            typ, flags, formid, data = esm.record_data(pos)
            size = esm.u32(pos+4)
            if typ == b'WRLD':
                edid = ''
                for s2, p2 in Esm.subrecords(data):
                    if s2 == b'EDID': edid = zstr(p2)
                worlds[formid] = edid
                world_ctx = formid
            elif typ == b'CELL':
                c = parse_cell(formid, data)
                c['world'] = world_ctx
                c['interior'] = c['grid'] is None
                cells[formid] = c
                current_cell = c
            elif typ == b'DOOR':
                d = {'edid': '', 'model': '', 'fnam': None, 'scri': 0}
                for s2, p2 in Esm.subrecords(data):
                    if s2 == b'EDID': d['edid'] = zstr(p2)
                    elif s2 == b'MODL': d['model'] = zstr(p2)
                    elif s2 == b'FNAM' and len(p2) >= 1: d['fnam'] = p2[0]
                    elif s2 == b'SCRI' and len(p2) >= 4: d['scri'] = struct.unpack_from('<I', p2, 0)[0]
                door_bases[formid] = d
            elif typ == b'GMST':
                edid = ''
                val = None
                for s2, p2 in Esm.subrecords(data):
                    if s2 == b'EDID': edid = zstr(p2)
                    elif s2 == b'DATA':
                        if edid[:1] == 'i': val = struct.unpack_from('<i', p2, 0)[0] if len(p2) >= 4 else None
                        elif edid[:1] == 'f': val = struct.unpack_from('<f', p2, 0)[0] if len(p2) >= 4 else None
                        elif edid[:1] == 's': val = zstr(p2)
                low = edid.lower()
                if any(k in low for k in ('slope', 'step', 'havok')):
                    gmst_hits[edid] = val
            pos += 24 + size

# TES4 header is 24-byte header + dataSize
tes4_size = esm.u32(4)
walk(24 + tes4_size, esm.n, None)

print(f"doors={len(door_bases)} worlds={len(worlds)} cells={len(cells)} gmst_hits={len(gmst_hits)}")

# ---------------------------------------------------------------- door closure
refr_cell = {}   # refr formid -> cell formid
for cid, c in cells.items():
    for r in c['refrs']:
        refr_cell[r['form_id']] = cid

megaton_world = None
for fid, edid in worlds.items():
    if edid == 'MegatonWorld':
        megaton_world = fid
print("MegatonWorld formid:", hex(megaton_world) if megaton_world else None)

scope_cells = set(cid for cid, c in cells.items() if c['world'] == megaton_world)
# Expand ONLY through interior cells (and MegatonWorld itself): a foreign
# exterior cell may be entered (a door there links into the scope) but its
# other doors are not followed, otherwise the closure swallows the whole
# Wasteland door graph.
def expandable(cid):
    return cells[cid]['interior'] or cells[cid]['world'] == megaton_world
changed = True
while changed:
    changed = False
    for cid in list(scope_cells):
        if not expandable(cid):
            continue
        for r in cells[cid]['refrs']:
            if r['base'] in door_bases and r['xtel']:
                dest_cell = refr_cell.get(r['xtel']['dest_door'])
                if dest_cell is not None and dest_cell not in scope_cells:
                    scope_cells.add(dest_cell); changed = True
    for cid, c in cells.items():
        if cid in scope_cells: continue
        for r in c['refrs']:
            if r['base'] in door_bases and r['xtel']:
                dcell = refr_cell.get(r['xtel']['dest_door'])
                if dcell in scope_cells and expandable(dcell):
                    scope_cells.add(cid); changed = True

print("scope cells:", len(scope_cells))

doors = []
for cid in scope_cells:
    c = cells[cid]
    for r in c['refrs']:
        if r['base'] not in door_bases:
            continue
        base = door_bases[r['base']]
        dest_cell_id = refr_cell.get(r['xtel']['dest_door']) if r['xtel'] else None
        dest_cell = cells.get(dest_cell_id) if dest_cell_id else None
        doors.append({
            'cell_form_id': cid, 'cell_edid': c['edid'],
            'cell_interior': c['interior'],
            'cell_world_edid': worlds.get(c['world']) if c['world'] else None,
            'refr_form_id': r['form_id'], 'refr_edid': r['edid'],
            'base_form_id': r['base'], 'base_edid': base['edid'],
            'model': base['model'], 'fnam': base['fnam'],
            'pos': r['pos'][:3] if r['pos'] else None,
            'xtel': r['xtel'],
            'dest_cell_form_id': dest_cell_id,
            'dest_cell_edid': dest_cell['edid'] if dest_cell else None,
            'dest_cell_interior': dest_cell['interior'] if dest_cell else None,
            'dest_cell_world_edid': worlds.get(dest_cell['world']) if dest_cell and dest_cell['world'] else None,
            'xloc': r['xloc'], 'xesp': r['xesp'],
            'initially_disabled': bool(r['rec_flags'] & 0x00000800),
        })

print("doors in scope:", len(doors))

# ---------------------------------------------------------------- BSA / NIF scan
def bsa_index():
    index = {}
    for name in sorted(os.listdir(DATA)):
        if not name.lower().endswith('.bsa'):
            continue
        path = os.path.join(DATA, name)
        with open(path, 'rb') as f:
            hdr = f.read(36)
            if hdr[0:4] != b'BSA\x00':
                continue
            ver, foff, aflags, nfolder, nfile, totfolderlen, totfilelen, fileflags = \
                struct.unpack('<IIIIIIII', hdr[4:36])
            f.seek(foff)
            folders = []
            for _ in range(nfolder):
                d = f.read(16)
                h, cnt, off = struct.unpack('<QII', d)
                folders.append((cnt, off))
            entries = []  # (folder_name, size, offset)
            names_start = 0
            for cnt, off in folders:
                f.seek(off - totfilelen)
                if aflags & 0x1:
                    lb = f.read(1)[0]
                    raw = f.read(lb)
                    fname = raw[:-1].decode('cp1252', errors='replace') if lb else ''
                else:
                    fname = ''
                recs = []
                for _ in range(cnt):
                    d = f.read(16)
                    fh, sz, fo = struct.unpack('<QII', d)
                    recs.append((sz, fo))
                names_start = max(names_start, f.tell())
                for sz, fo in recs:
                    entries.append((fname, sz, fo))
            f.seek(names_start)
            block = f.read(totfilelen)
            names = []
            p = 0
            for _ in range(nfile):
                e = block.index(b'\x00', p)
                names.append(block[p:e].decode('cp1252', errors='replace'))
                p = e + 1
            for (fname, sz, fo), nm in zip(entries, names):
                full = (fname + '\\' + nm).lower() if fname else nm.lower()
                index[full] = (path, sz, fo, aflags)
    return index

def bsa_read(entry):
    path, sz, fo, aflags = entry
    compressed = bool(aflags & 0x4)
    if sz & 0x40000000:
        compressed = not compressed
        sz &= ~0x40000000
    with open(path, 'rb') as f:
        f.seek(fo)
        raw = f.read(sz)
    if compressed:
        raw = zlib.decompress(raw[4:])
    return raw

def nif_block_types(buf):
    """Parse the NIF header block-type table (20.2.0.7). Returns set of type names."""
    nl = buf.find(b'\n')
    pos = nl + 1
    def u32():
        nonlocal pos
        v = struct.unpack_from('<I', buf, pos)[0]; pos += 4; return v
    def u16():
        nonlocal pos
        v = struct.unpack_from('<H', buf, pos)[0]; pos += 2; return v
    def u8():
        nonlocal pos
        v = buf[pos]; pos += 1; return v
    def sized():
        nonlocal pos
        ln = u32()
        s = buf[pos:pos+ln]; pos += ln
        return s.decode('cp1252', errors='replace')
    _ver = u32()
    u8()                      # endian
    _u = u32()                # user version
    _nb = u32()               # num blocks
    _bs = u32()               # bs version
    for _ in range(3):        # export strings: u8 length-prefixed (bs<131)
        ln = u8()
        pos += ln
    ntypes = u16()
    types = set()
    for _ in range(ntypes):
        types.add(sized())
    return types

models = sorted({d['model'] for d in doors if d['model']})
print("distinct door models:", len(models))
idx = None
nif_info = {}
loose_meshes = os.path.join(DATA, 'Meshes')
for m in models:
    rel = m.replace('/', '\\').lower()
    full_loose = os.path.join(DATA, m.replace('/', os.sep))
    types = None
    source = None
    if os.path.exists(full_loose):
        with open(full_loose, 'rb') as f:
            raw = f.read()
        source = 'loose'
    else:
        if idx is None:
            idx = bsa_index()
        ent = idx.get('meshes\\' + rel)
        if ent is None:
            ent = idx.get(rel)
        if ent is None:
            nif_info[m] = {'error': 'not found in BSA index or loose'}
            continue
        raw = bsa_read(ent)
        source = os.path.basename(ent[0])
    try:
        types = nif_block_types(raw)
    except Exception as e:
        nif_info[m] = {'error': f'nif header parse: {e}', 'source': source}
        continue
    nif_info[m] = {
        'source': source,
        'has_transform_controller': 'NiTransformController' in types,
        'has_keyframe_controller': 'NiKeyframeController' in types,
        'has_controller_manager': 'NiControllerManager' in types,
        'has_controller_sequence': 'NiControllerSequence' in types,
        'has_collision': ('bhkCollisionObject' in types) or ('bhkRigidBody' in types),
        'block_types': sorted(types),
    }

result = {
    'megaton_world_form_id': megaton_world,
    'scope_cell_count': len(scope_cells),
    'door_count': len(doors),
    'doors': doors,
    'nif_info': nif_info,
    'gmst_hits': gmst_hits,
}
with open(OUT, 'w', encoding='utf-8') as f:
    json.dump(result, f, indent=1, ensure_ascii=False)
print("WROTE", OUT)
