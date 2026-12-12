#!/usr/bin/env python3
"""Phase 0 addendum census: per-function x87 operand-width features + call graph.

Extends census_x87.py. For every function in f3_decomp/build/units.json
(63,681 functions) it records, via pypcode linear disassembly (same method as
Phase 0):
  - x87 instruction features split by memory-operand width
    (float ptr=4, double ptr=8, tbyte ptr=10, qword/dword/word for int forms)
  - direct CALL targets and indirect CALL IAT slots
Target-set membership (step-2 ledger classes) is flagged per function using
machine-verify/dataset.tsv exactly as census_x87.py does.
Output: addendum_scan.json
"""
import json, collections, sys, re
import pypcode, pefile

EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"
DATASET = "/home/hatch/workspace/openfallout3/machine-verify/dataset.tsv"
UNITS = "/home/hatch/workspace/openfallout3/f3_decomp/build/units.json"
OUT = "/home/hatch/workspace/openfallout3/machine-verify/phase0/addendum_scan.json"

TARGET_VERDICTS = {"合格", "PASS", "関数あるが中身が違う", "関数がない未実装",
                   "バグ修正済み", "データ差異"}

ARITH = {"FADD", "FADDP", "FSUB", "FSUBP", "FSUBR", "FSUBRP", "FMUL", "FMULP",
         "FDIV", "FDIVP", "FDIVR", "FDIVRP", "FIADD", "FISUB", "FISUBR",
         "FIMUL", "FIDIV", "FIDIVR", "FSQRT"}
TRANSCEND = {"FSIN", "FCOS", "FSINCOS", "FPTAN", "FPATAN", "FYL2X", "F2XM1",
             "FSCALE", "FPREM", "FPREM1", "FXTRACT", "FRNDINT"}
COMPARE = {"FCOM", "FCOMP", "FCOMPP", "FCOMI", "FCOMIP", "FUCOM", "FUCOMP",
           "FUCOMPP", "FICOM", "FICOMP", "FTST"}
CONSTLD = {"FLDPI", "FLDL2E", "FLDL2T", "FLDLG2", "FLDLN2", "FLD1", "FLDZ"}

def mem_width(body):
    if "float ptr" in body: return 4
    if "double ptr" in body: return 8
    if "tbyte ptr" in body: return 10
    if "qword ptr" in body: return 8
    if "dword ptr" in body: return 4
    if "word ptr" in body: return 2
    if "ptr" in body: return -1  # other segment/override forms
    return 0  # register / implicit

def main():
    # ---- target VAs (same construction as census_x87.py) ----
    target = set()
    for line in open(DATASET, encoding="utf-8").read().splitlines()[1:]:
        p = line.split("\t")
        if len(p) >= 2 and p[1] in TARGET_VERDICTS:
            try:
                target.add(int(p[0], 16))
            except ValueError:
                continue

    units = json.load(open(UNITS))["units"]
    fninfo = {}
    for u in units:
        for f in u["functions"]:
            fninfo[int(f["address"], 16)] = (f["size"], u["source"], f["symbol"])

    pe = pefile.PE(EXE)
    base = pe.OPTIONAL_HEADER.ImageBase
    raw = open(EXE, "rb").read()
    def va_bytes(va, n):
        try:
            off = pe.get_offset_from_rva(va - base)
        except Exception:
            return b""
        return raw[off:off + n]

    iat_names = {}
    for entry in pe.DIRECTORY_ENTRY_IMPORT:
        dll = entry.dll.decode(errors="replace")
        for imp in entry.imports:
            nm = (imp.name or b"").decode(errors="replace")
            iat_names[imp.address] = f"{dll}!{nm}"

    ctx = pypcode.Context("x86:LE:32:default")
    out = {}
    hexre = re.compile(r"0x[0-9a-fA-F]+")
    for idx, (va, (size, source, symbol)) in enumerate(sorted(fninfo.items())):
        data = va_bytes(va, size)
        if not data:
            continue
        try:
            dis = ctx.disassemble(data, base_address=va)
        except Exception:
            continue
        feat = collections.Counter()
        calls_direct = []
        calls_iat = []
        for ins in dis.instructions:
            m = ins.mnem
            body = ins.body
            if m == "CALL":
                if body.startswith("0x"):
                    try: calls_direct.append(int(body, 16))
                    except ValueError: pass
                else:
                    mm = hexre.search(body)
                    if mm:
                        slot = int(mm.group(0), 16)
                        if slot in iat_names:
                            calls_iat.append([ins.addr.offset, iat_names[slot]])
                continue
            if not (m.startswith("F") and len(m) > 1):
                continue
            w = mem_width(body)
            if m == "FLD":
                feat[f"fld_w{w}"] += 1
            elif m == "FILD":
                feat[f"fild_w{w}"] += 1
            elif m in ("FST", "FSTP"):
                feat[f"{m.lower()}_w{w}"] += 1
            elif m in ARITH:
                feat[f"arith_w{w}"] += 1
                feat["arith_any"] += 1
                if m == "FSQRT": feat["fsqrt"] += 1
            elif m in TRANSCEND:
                feat[f"transc_{m}"] += 1
            elif m in COMPARE:
                feat["compare"] += 1
            elif m in CONSTLD:
                feat[f"constld_{m}"] += 1
            elif m in ("FIST", "FISTP"):
                feat[f"fist_w{w}"] += 1
            elif m == "FLDCW":
                feat["fldcw"] += 1
            elif m == "FNSTCW":
                feat["fnstcw"] += 1
            elif m.startswith("F"):
                feat[f"other_{m}"] += 1
        rec = {"size": size, "source": source, "symbol": symbol,
               "target": va in target}
        if feat: rec["f"] = dict(feat)
        if calls_direct: rec["calls"] = calls_direct
        if calls_iat: rec["iat"] = calls_iat
        out[f"{va:08x}"] = rec
        if idx % 10000 == 0:
            print(f"  {idx}/{len(fninfo)}", file=sys.stderr)
    json.dump({"image_base": base, "functions": out},
              open(OUT, "w"), ensure_ascii=False)
    print("functions scanned:", len(out))

if __name__ == "__main__":
    main()
