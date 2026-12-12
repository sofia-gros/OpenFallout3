#!/usr/bin/env python3
"""Scan the 325 target functions whose extents Phase 0 took from
function_index.json fallback (not in units.json), with the same feature
extraction as addendum_census.py. Merges results into addendum_scan.json
under key 'fallback' so the analysis can include them."""
import json, collections, bisect, re
import pypcode, pefile
import importlib.util
spec = importlib.util.spec_from_file_location(
    "ac", "/home/hatch/workspace/openfallout3/machine-verify/phase0/addendum_census.py")
# reuse constants/functions without running main
src = open(spec.origin).read().replace('if __name__ == "__main__":\n    main()', "")
ns = {}
exec(compile(src, spec.origin, "exec"), ns)
ARITH, TRANSCEND, COMPARE, CONSTLD, mem_width = (ns["ARITH"], ns["TRANSCEND"],
    ns["COMPARE"], ns["CONSTLD"], ns["mem_width"])

P0 = "/home/hatch/workspace/openfallout3/machine-verify/phase0"
EXE = ns["EXE"]; DATASET = ns["DATASET"]; UNITS = ns["UNITS"]
FINDEX = "/home/hatch/workspace/openfallout3/f3_decomp/build/function_index.json"
TARGET_VERDICTS = ns["TARGET_VERDICTS"]

target = set()
for line in open(DATASET, encoding="utf-8").read().splitlines()[1:]:
    p = line.split("\t")
    if len(p) >= 2 and p[1] in TARGET_VERDICTS:
        try: target.add(int(p[0], 16))
        except ValueError: continue

units = json.load(open(UNITS))["units"]
in_units = set()
for u in units:
    for f in u["functions"]:
        in_units.add(int(f["address"], 16))
starts = sorted(int(x["address"], 16) for x in json.load(open(FINDEX)))
missing = sorted(va for va in target if va not in in_units)
print("target VAs not in units:", len(missing))

pe = pefile.PE(EXE); base = pe.OPTIONAL_HEADER.ImageBase
raw = open(EXE, "rb").read()
def va_bytes(va, n):
    try: off = pe.get_offset_from_rva(va - base)
    except Exception: return b""
    return raw[off:off + n]

ctx = pypcode.Context("x86:LE:32:default")
out = {}
for va in missing:
    i = bisect.bisect_right(starts, va)
    size = (starts[i] - va) if i < len(starts) else 0
    if size <= 0: continue
    data = va_bytes(va, size)
    if not data: continue
    try: dis = ctx.disassemble(data, base_address=va)
    except Exception: continue
    feat = collections.Counter()
    for ins in dis.instructions:
        m, body = ins.mnem, ins.body
        if not (m.startswith("F") and len(m) > 1): continue
        w = mem_width(body)
        if m == "FLD": feat[f"fld_w{w}"] += 1
        elif m == "FILD": feat[f"fild_w{w}"] += 1
        elif m in ("FST", "FSTP"): feat[f"{m.lower()}_w{w}"] += 1
        elif m in ARITH:
            feat[f"arith_w{w}"] += 1; feat["arith_any"] += 1
            if m == "FSQRT": feat["fsqrt"] += 1
        elif m in TRANSCEND: feat[f"transc_{m}"] += 1
        elif m in COMPARE: feat["compare"] += 1
        elif m in CONSTLD: feat[f"constld_{m}"] += 1
        elif m in ("FIST", "FISTP"): feat[f"fist_w{w}"] += 1
        elif m == "FLDCW": feat["fldcw"] += 1
        elif m == "FNSTCW": feat["fnstcw"] += 1
        elif m.startswith("F"): feat[f"other_{m}"] += 1
    if feat:
        out[f"{va:08x}"] = {"size": size, "source": "(units.jsonになし)",
                            "symbol": "(unknown)", "target": True, "f": dict(feat)}
print("fallback functions with x87:", len(out))
scan = json.load(open(f"{P0}/addendum_scan.json"))
scan["fallback"] = out
json.dump(scan, open(f"{P0}/addendum_scan.json", "w"), ensure_ascii=False)
print("merged into addendum_scan.json")
