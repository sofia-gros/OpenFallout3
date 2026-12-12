#!/usr/bin/env python3
"""Rename duplicate defined COMDAT symbols in a COFF obj (in place,
same-length names). The f3blk_00a20000 unit defines `_sqrtf` three
times (one per decompiled block); MSVC's linker rejects the obj with
LNK1179. Callers bind by symbol index, so renaming the 2nd+ defined
copies keeps every call site on its own identical implementation.
Usage: py fix_dupcomdat.py <obj> <name> <newname2> <newname3> ...
"""
import struct
import sys

path = sys.argv[1]
want = sys.argv[2]
newnames = sys.argv[3:]
data = bytearray(open(path, "rb").read())
_machine, _nsec, _ts, sym_off, n_syms, _o, _c = struct.unpack_from(
    "<HHIIIHH", data, 0)
strtab_off = sym_off + n_syms * 18


def sym_name(i):
    off = sym_off + i * 18
    raw = bytes(data[off:off + 8])
    if raw[:4] == b"\x00\x00\x00\x00":
        (soff,) = struct.unpack_from("<I", raw, 4)
        start = strtab_off + soff
        end = data.index(b"\x00", start)
        return bytes(data[start:end]).decode("ascii", "replace"), None
    return raw.rstrip(b"\x00").decode("ascii", "replace"), off


seen = 0
i = 0
while i < n_syms:
    off = sym_off + i * 18
    section, = struct.unpack_from("<h", data, off + 12)
    n_aux, = struct.unpack_from("<B", data, off + 17)
    name, name_off = sym_name(i)
    if name == want and section >= 1:
        seen += 1
        if seen > 1:
            nn = newnames[seen - 2]
            assert len(nn) <= 8 and name_off is not None, (nn, name_off)
            data[name_off:name_off + 8] = nn.encode().ljust(8, b"\x00")
            print("renamed defined copy #%d -> %s" % (seen, nn))
    i += 1 + n_aux
open(path, "wb").write(bytes(data))
print("done: %d defined copies of %s" % (seen, want))
