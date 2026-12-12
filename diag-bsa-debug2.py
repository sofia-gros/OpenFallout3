import os, struct, zlib
DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"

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
            entries = []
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
            ok = True
            for _ in range(nfile):
                try:
                    e = block.index(b'\x00', p)
                except ValueError:
                    print(name, "NAMES UNDERRUN at", len(names), "of", nfile)
                    ok = False
                    break
                names.append(block[p:e].decode('cp1252', errors='replace'))
                p = e + 1
            print(name, "entries", len(entries), "names", len(names), "nfile", nfile)
            for (fname, sz, fo), nm in zip(entries, names):
                full = (fname + '\\' + nm).lower() if fname else nm.lower()
                index[full] = (path, sz, fo, aflags)
    return index

idx = bsa_index()
print("total index:", len(idx))
print("lookup doorcollision:", idx.get('architecture\\megaton\\doorcollision01.nif'))
ks = [k for k in idx if 'megaton' in k and 'door' in k][:10]
for k in ks: print("KEY:", k)
