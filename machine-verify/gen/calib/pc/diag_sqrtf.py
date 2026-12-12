#!/usr/bin/env python3
"""Inspect duplicate COMDAT symbols in an obj. Usage:
py diag_sqrtf.py <obj> <name>"""
import struct
import sys

path, want = sys.argv[1], sys.argv[2]
data = open(path, "rb").read()
_machine, nsec, _ts, sym_off, n_syms, _o, _c = struct.unpack_from(
    "<HHIIIHH", data, 0)
strtab_off = sym_off + n_syms * 18
# section headers
secs = []
for i in range(nsec):
    off = 40 + i * 40
    name = data[off:off + 8].rstrip(b"\x00").decode("ascii", "replace")
    secs.append(name)
sys.path.insert(0, ".")
import coffkit2  # noqa: E402
for idx, (name, value, section, typ, sclass) in enumerate(
        coffkit2._coff_names(data, sym_off, n_syms, strtab_off)):
    if want in name:
        print("sym", idx, repr(name), "value=%x" % value, "section=", section,
              secs[section - 1] if 1 <= section <= len(secs) else section,
              "type=", typ, "class=", sclass)
