#!/usr/bin/env python3
"""保持対象関数の外部ターゲット（直接 call/jmp の即値宛先）を全数抽出する。

gen9 census.py の解析方式に倣い、対象母集団（gen9 census の関数集合と
gen8 全数実行の未生成行の和集合）について、関数範囲外を指す直接分岐の
宛先 VA を列挙する。出力は work/ext_targets.jsonl
（{"va":…, "targets":[va,…]}）。
"""
import json, sys, bisect
import pefile
from capstone import Cs, CS_ARCH_X86, CS_MODE_32
from capstone.x86 import X86_OP_IMM

EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"
UNITS = "/home/hatch/workspace/openfallout3/f3_decomp/build/units.json"
FINDEX = "/home/hatch/workspace/openfallout3/f3_decomp/build/function_index.json"
CENSUS = "/home/hatch/workspace/openfallout3/machine-verify/gen9/work/census_refined.jsonl"
RES_VM = "/home/hatch/workspace/openfallout3/machine-verify/gen8/out/full/residue.tsv"
RES_PC = "/home/hatch/workspace/openfallout3/machine-verify/wiring-ffi/inputs/residue_pc.tsv"
RESULTS_VM = "/home/hatch/workspace/openfallout3/machine-verify/gen8/out/full/results.jsonl"
RESULTS_PC = "/home/hatch/workspace/openfallout3/machine-verify/wiring-ffi/inputs/results_pc.jsonl"
OUT = "/home/hatch/workspace/openfallout3/machine-verify/wiring-ffi/work/ext_targets.jsonl"

pe = pefile.PE(EXE, fast_load=False)
BASE = pe.OPTIONAL_HEADER.ImageBase
secs = []
for s in pe.sections:
    secs.append((BASE + s.VirtualAddress, s.Misc_VirtualSize,
                 s.PointerToRawData, s.SizeOfRawData,
                 s.Name.decode(errors="replace").strip("\x00")))
img = open(EXE, "rb").read()


def read(va, n):
    for lo, vs, praw, sraw, name in secs:
        if lo <= va < lo + vs:
            off = praw + (va - lo)
            avail = max(0, min(n, sraw - (va - lo)))
            return img[off:off + avail] + b"\x00" * (n - avail)
    return None


u = json.load(open(UNITS))
fns = {}
for un in u["units"]:
    for f in un["functions"]:
        fns[int(f["address"], 16)] = f["size"]
fi = json.load(open(FINDEX))
all_starts = sorted(set(list(fns.keys()) +
                        [int(e["address"], 16) for e in fi]))


def extent_of(va):
    if va in fns:
        return fns[va]
    i = bisect.bisect_right(all_starts, va)
    if i < len(all_starts):
        return all_starts[i] - va
    return None


def population():
    pop = set()
    for line in open(CENSUS):
        pop.add(json.loads(line)["va"])
    ok = set()
    for path in (RESULTS_VM, RESULTS_PC):
        try:
            for line in open(path):
                r = json.loads(line)
                if r.get("stage") == "ok":
                    ok.add(int(r["va"], 16))
        except FileNotFoundError:
            pass
    for path in (RES_VM, RES_PC):
        try:
            with open(path) as fh:
                header = fh.readline()
                for line in fh:
                    va = line.split("\t", 1)[0]
                    if va and va != "-":
                        v = int(va, 16)
                        if v not in ok:
                            pop.add(v)
        except FileNotFoundError:
            pass
    return pop


def main():
    pop = population()
    print("population:", len(pop), flush=True)
    md = Cs(CS_ARCH_X86, CS_MODE_32)
    md.detail = True
    md.skipdata = True
    out = open(OUT, "w")
    n_targets = 0
    for idx, va in enumerate(sorted(pop)):
        size = extent_of(va)
        targets = set()
        if size and size > 0:
            data = read(va, size)
            if data:
                data = data.rstrip(b"\xcc")
                eff = len(data)
                for ins in md.disasm(data, va):
                    if ins.mnemonic in ("call", "jmp"):
                        for op in ins.operands:
                            if op.type == X86_OP_IMM:
                                t = op.imm & 0xFFFFFFFF
                                if not (va <= t < va + eff):
                                    targets.add(t)
        n_targets += len(targets)
        out.write(json.dumps({"va": va,
                              "targets": sorted(targets)}) + "\n")
        if (idx + 1) % 3000 == 0:
            print("done", idx + 1, "targets so far", n_targets, flush=True)
    out.close()
    print("total functions:", len(pop), "total ext targets:", n_targets)


if __name__ == "__main__":
    main()
