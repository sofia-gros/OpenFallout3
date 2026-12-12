#!/usr/bin/env python3
"""Generate cases_sca.txt / cases_sce.txt / cases_sf4.txt from s_rows.json.

All identity data (names, value bits, vtable VA) was extracted from the
original Fallout3.exe image by the s_rows.json builder.
"""
import json
import struct

rows = json.load(open("s_rows.json"))
by_unit = {"ca": [], "ce": [], "f4": []}
for r in rows:
    by_unit[r["unit"]].append(r)

out = {"ca": [], "ce": [], "f4": []}
for i, r in enumerate(by_unit["ca"]):
    tgt = "SCA%d" % (i + 1)
    out["ca"].append("ROW %s PASS" % r["va"])
    out["ca"].append("CASE %s %s 007f 00" % (tgt.lower(), tgt))
    cell = struct.pack("<II", int(r["exe_vtbl"], 16), int(r["exe_value"], 16)) + b"\x00\x00\x00\x00"
    out["ca"].append("SET D %s %s" % (r["cell_sym"], cell.hex()))
    out["ca"].append("NAMESTR %s" % r["exe_name"])
    out["ca"].append("RUN")
for i, r in enumerate(by_unit["ce"]):
    tgt = "SCE%d" % (i + 1)
    out["ce"].append("ROW %s PASS" % r["va"])
    out["ce"].append("CASE %s %s 007f 00" % (tgt.lower(), tgt))
    out["ce"].append("SET D %s %s" % (r["name_sym"], (r["exe_name"].encode() + b"\x00").hex()))
    out["ce"].append("RUN")
for i, r in enumerate(by_unit["f4"]):
    tgt = "SF4%d" % (i + 1)
    out["f4"].append("ROW %s PASS" % r["va"])
    out["f4"].append("CASE %s %s 007f 00" % (tgt.lower(), tgt))
    out["f4"].append("SET D %s %s" % (r["name_sym"], (r["exe_name"].encode() + b"\x00").hex()))
    out["f4"].append("SET D %s %s" % (r["value_sym"], struct.pack("<I", int(r["exe_value"], 16)).hex()))
    out["f4"].append("RUN")

for unit, lines in out.items():
    name = {"ca": "cases_sca.txt", "ce": "cases_sce.txt", "f4": "cases_sf4.txt"}[unit]
    open(name, "w").write("\n".join(lines) + "\n")
    print(name, len(lines), "lines")
