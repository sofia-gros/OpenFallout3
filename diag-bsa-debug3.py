import os, struct, zlib
DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
path = os.path.join(DATA, "Fallout - Meshes.bsa")
with open(path, 'rb') as f:
    hdr = f.read(36)
    ver, foff, aflags, nfolder, nfile, totfolderlen, totfilelen, fileflags = struct.unpack('<IIIIIIII', hdr[4:36])
    f.seek(foff)
    folders = []
    for _ in range(nfolder):
        d = f.read(16)
        h, cnt, off = struct.unpack('<QII', d)
        folders.append((cnt, off))
    target = None
    names_start = 0
    entries = []
    for cnt, off in folders:
        f.seek(off - totfilelen)
        lb = f.read(1)[0]
        raw = f.read(lb)
        fname = raw[:-1].decode('cp1252', errors='replace') if lb else ''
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
        if nm.lower() == 'doorcollision01.nif':
            target = (fname, sz, fo)
            break
    print("entry:", target)
    fname, sz, fo = target
    f.seek(fo)
    raw = f.read(min(sz, 200))
    print("first bytes:", raw[:120])
