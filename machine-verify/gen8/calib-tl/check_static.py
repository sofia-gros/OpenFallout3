#!/usr/bin/env python3
"""Check whether FUN_<va> symbols exist in objs as statics too."""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coffkit2

CALIB = sys.argv[1]
CHECKS = [
    ("src_gamebryo2_2_corelibs_nimain_nispotlight_cpp", "00a94ce0"),
    ("src_staging_blk_00ca0000_o2_cpp", "00ca7310"),
    ("src_staging_blk_00ca0000_o2_cpp", "00cbaf20"),
]
for tag, va in CHECKS:
    path = os.path.join(CALIB, "objs", tag + ".obj")
    data = open(path, "rb").read()
    _m, _n, _ts, sym_off, n_syms, _o, _c = struct.unpack_from(
        "<HHIIIHH", data, 0)
    strtab_off = sym_off + n_syms * 18
    hits = []
    for name, _v, section, _t, sclass in coffkit2._coff_names(
            data, sym_off, n_syms, strtab_off):
        if ("FUN_" + va) in name:
            hits.append((name, section, sclass))
    print(tag, va, hits)
