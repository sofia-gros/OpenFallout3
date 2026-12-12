import sys
sys.path.insert(0, r"A:\Project\openfo3-re\staging")
import importlib.util
spec = importlib.util.spec_from_file_location("census", r"A:\Project\openfo3-re\staging\diag-door-census.py")
# do not exec the census (it runs the whole walk); instead re-implement minimal index debug:
import os, struct, zlib
DATA = r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data"
path = os.path.join(DATA, "Fallout - Meshes.bsa")
with open(path, 'rb') as f:
    hdr = f.read(36)
    print("magic", hdr[0:4])
    ver, foff, aflags, nfolder, nfile, totfolderlen, totfilelen, fileflags = struct.unpack('<IIIIIIII', hdr[4:36])
    print(f"ver={ver:x} foff={foff} aflags={aflags:x} nfolder={nfolder} nfile={nfile} totfolderlen={totfolderlen} totfilelen={totfilelen}")
    f.seek(foff)
    folders = []
    for _ in range(nfolder):
        d = f.read(16)
        h, cnt, off = struct.unpack('<QII', d)
        folders.append((cnt, off))
    print("first folders:", folders[:3])
    cnt, off = folders[0]
    f.seek(off - totfilelen)
    lb = f.read(1)[0]
    raw = f.read(lb)
    print("folder0 name:", raw)
    d = f.read(16)
    print("file0 rec:", struct.unpack('<QII', d))
