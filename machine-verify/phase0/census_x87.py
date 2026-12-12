#!/usr/bin/env python3
"""Phase 0 census: x87 instruction usage in the step-2 target functions of Fallout3.exe.

Target set: rows of machine-verify/dataset.tsv whose verdict is one of the
step-2 queue classes (合格 / PASS / 関数あるが中身が違う / 関数がない未実装 /
バグ修正済み / データ差異). Function extents and canon source files come from
f3_decomp/build/units.json (byte-matching build recipe); fallback boundary is
the next start in build/function_index.json.
Disassembly: pypcode (SLEIGH x86:LE:32:default), linear from function start.
"""
import json, collections, sys
import pypcode, pefile

EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"
DATASET = "/home/hatch/workspace/openfallout3/machine-verify/dataset.tsv"
UNITS = "/home/hatch/workspace/openfallout3/f3_decomp/build/units.json"
FINDEX = "/home/hatch/workspace/openfallout3/f3_decomp/build/function_index.json"
ALL_MODE = len(sys.argv) > 1 and sys.argv[1] == "all"
OUT = ("/home/hatch/workspace/openfallout3/machine-verify/phase0/census_all.json"
       if ALL_MODE else
       "/home/hatch/workspace/openfallout3/machine-verify/phase0/census.json")

TARGET_VERDICTS = {"合格", "PASS", "関数あるが中身が違う", "関数がない未実装",
                   "バグ修正済み", "データ差異"}

TRANSCEND = ["FSIN", "FCOS", "FPTAN", "FPATAN", "FYL2X", "F2XM1", "FSCALE",
             "FPREM", "FPREM1", "FSQRT", "FXTRACT", "FRNDINT", "FSINCOS"]
WATCH = set(TRANSCEND) | {"FLDCW", "FNSTCW", "FLDCW"}

def store_width(body):
    if "float ptr" in body: return 4
    if "double ptr" in body: return 8
    if "tbyte ptr" in body: return 10
    if "ptr" in body: return "other"
    return "reg"  # ST(i) register form, no memory store

def main():
    # ---- target VAs from the ledger dataset ----
    target = {}  # va -> set of verdicts
    if ALL_MODE:
        for u in json.load(open(UNITS))["units"]:
            for f in u["functions"]:
                target[int(f["address"], 16)] = {"(all units functions)"}
        print(f"all-mode functions: {len(target)}", file=sys.stderr)
    for line in ([] if ALL_MODE else
                  open(DATASET, encoding="utf-8").read().splitlines()[1:]):
        p = line.split("\t")
        if len(p) >= 2 and p[1] in TARGET_VERDICTS:
            try:
                va = int(p[0], 16)
            except ValueError:
                continue
            target.setdefault(va, set()).add(p[1])
    print(f"target rows (unique VAs): {len(target)}", file=sys.stderr)

    # ---- function extents / canon file from units.json ----
    units = json.load(open(UNITS))["units"]
    fninfo = {}  # va -> (size, source, symbol)
    for u in units:
        for f in u["functions"]:
            fninfo[int(f["address"], 16)] = (f["size"], u["source"], f["symbol"])
    starts = sorted(int(x["address"], 16) for x in json.load(open(FINDEX)))
    import bisect
    def fallback_size(va):
        i = bisect.bisect_right(starts, va)
        if i < len(starts):
            return starts[i] - va
        return 0

    pe = pefile.PE(EXE)
    base = pe.OPTIONAL_HEADER.ImageBase
    raw = open(EXE, "rb").read()
    def va_bytes(va, n):
        try:
            off = pe.get_offset_from_rva(va - base)
        except Exception:
            return b""
        return raw[off:off + n]

    ctx = pypcode.Context("x86:LE:32:default")

    mnem_total = collections.Counter()          # all mnemonics (whole target set)
    fpu_total = collections.Counter()           # x87 mnemonics only
    per_fn = {}                                  # va -> {mnem: count} for FPU only
    transcend_hits = []                          # (insn_va, fn_va, source, mnem)
    fldcw_hits = []                              # (insn_va, fn_va, source)
    fstp_width = collections.Counter()           # FSTP store widths
    fst_width = collections.Counter()            # FST store widths
    fns_with_fpu = 0
    fns_no_extent = []
    fns_from_units = 0
    total_insns = 0
    total_bytes = 0

    vas = sorted(target)
    for idx, va in enumerate(vas):
        if va in fninfo:
            size, source, _sym = fninfo[va]
            fns_from_units += 1
        else:
            size, source = fallback_size(va), "(units.jsonになし)"
        if size <= 0:
            fns_no_extent.append(va)
            continue
        data = va_bytes(va, size)
        if not data:
            fns_no_extent.append(va)
            continue
        total_bytes += len(data)
        try:
            dis = ctx.disassemble(data, base_address=va)
        except Exception:
            continue
        fn_fpu = collections.Counter()
        for ins in dis.instructions:
            total_insns += 1
            m = ins.mnem
            mnem_total[m] += 1
            if m.startswith("F") and m not in ("F",):
                # x87 mnemonics all start with F in this ISA listing
                fn_fpu[m] += 1
                if m in WATCH:
                    if m == "FLDCW":
                        fldcw_hits.append((ins.addr.offset, va, source))
                    elif m in TRANSCEND:
                        transcend_hits.append((ins.addr.offset, va, source, m))
                if m == "FSTP":
                    fstp_width[store_width(ins.body)] += 1
                elif m == "FST":
                    fst_width[store_width(ins.body)] += 1
        if fn_fpu:
            fns_with_fpu += 1
            per_fn[va] = dict(fn_fpu)
            fpu_total.update(fn_fpu)
        if idx % 5000 == 0:
            print(f"  {idx}/{len(vas)}", file=sys.stderr)

    out = {
        "target_unique_vas": len(target),
        "functions_from_units": fns_from_units,
        "functions_without_extent": len(fns_no_extent),
        "functions_with_fpu": fns_with_fpu,
        "total_instructions_disassembled": total_insns,
        "total_bytes_disassembled": total_bytes,
        "fpu_mnemonic_totals": dict(fpu_total.most_common()),
        "fstp_widths": {str(k): v for k, v in fstp_width.items()},
        "fst_widths": {str(k): v for k, v in fst_width.items()},
        "transcend_hits": transcend_hits,
        "fldcw_hits": fldcw_hits,
        "per_function_fpu": {f"{k:08x}": v for k, v in per_fn.items()},
    }
    json.dump(out, open(OUT, "w"), ensure_ascii=False, indent=1)
    print(json.dumps({k: out[k] for k in
                      ["target_unique_vas", "functions_from_units",
                       "functions_without_extent", "functions_with_fpu",
                       "total_instructions_disassembled", "total_bytes_disassembled",
                       "fstp_widths", "fst_widths"]}, ensure_ascii=False, indent=1))
    print("fpu totals:", dict(fpu_total.most_common()))
    print("transcend hits:", len(transcend_hits), "fldcw hits:", len(fldcw_hits))

if __name__ == "__main__":
    main()
