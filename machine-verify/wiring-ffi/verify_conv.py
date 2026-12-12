#!/usr/bin/env python3
"""呼出規約デコードの実証検証。

デコードした署名から「callee が ret で捨てるべきスタックバイト数」を
予測し、Fallout3.exe 本体の機械語の ret 命令の即値と突き合わせる。
対象は全引数のスタックサイズが判明している（スカラーのみ・値渡し
集約型なし・可変長でない）関数。サンク（先頭が jmp）や ret を持たない
関数は数えない。層化抽出（種別×規約、各層最大 300 件、VA 順で決定的）。
"""
import json, sys, collections
import pefile
from capstone import Cs, CS_ARCH_X86, CS_MODE_32

sys.path.insert(0, '/home/hatch/workspace/openfallout3/machine-verify/wiring-ffi')
import sigdecode

EXE = "/home/hatch/workspace/openfallout3/work/p3/Fallout3.exe"
UNITS = "/home/hatch/workspace/openfallout3/f3_decomp/build/units.json"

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


def expected_pop(d):
    """署名 dict から callee のスタック後始末バイト数を予測。
    予測不能（サイズ不明の引数・可変長）は None。

    実証済みの規則:
    - 集約型の値返しは隠し sret ポインタ（4 バイト）がスタック引数に加わる。
    - __stdcall メソッドは this もスタック渡し（先頭）で callee が捨てる。
    - __fastcall は ECX/EDX へ順に（this, sret を含む列の先頭から）
      4 バイト以下の引数を割り当て、残りがスタックに載る。"""
    if d["varargs"]:
        return None
    sizes = []
    for t in d["params"]:
        sz = sigdecode.stack_size(t)
        if sz is None:
            return None
        sizes.append(sz)
    total = sum(sizes)
    conv = d["conv_name"]
    is_method = d["kind"] in ("method", "ctor", "dtor") \
        and not d["is_static"]
    sret = 4 if (d["ret"] is not None and d["ret"][0] in ("agg", "arr")) \
        else 0
    if conv == "cdecl":
        return 0
    if conv == "stdcall":
        return total + sret + (4 if is_method else 0)
    if conv == "thiscall":
        return total + sret
    if conv == "fastcall":
        seq = []
        if is_method:
            seq.append(4)      # this は ECX
        if sret:
            seq.append(4)      # sret ポインタ
        seq.extend(sizes)
        used = 0
        reg_bytes = 0
        for sz in seq:
            if used < 2 and sz <= 4:
                used += 1
                reg_bytes += 4
        return sum(seq) - reg_bytes
    return None


def main():
    u = json.load(open(UNITS))
    fns = {}
    for un in u["units"]:
        for f in un["functions"]:
            fns[int(f["address"], 16)] = (f["size"], f["symbol"])
    md = Cs(CS_ARCH_X86, CS_MODE_32)
    md.detail = False
    md.skipdata = True

    groups = collections.defaultdict(list)
    for va in sorted(fns):
        size, sym = fns[va]
        try:
            d = sigdecode.decode_function(sym)
        except sigdecode.DecodeFail:
            continue
        exp = expected_pop(d)
        if exp is None:
            continue
        key = (d["kind"], d["conv_name"])
        groups[key].append((va, size, exp))

    result = {}
    for key, items in sorted(groups.items()):
        sample = items[:300]
        agree = mixed = noret = thunk = 0
        disagree_examples = []
        for va, size, exp in sample:
            if size is None or size <= 0:
                continue
            data = read(va, size)
            if not data:
                continue
            data = data.rstrip(b"\xcc")
            insns = [i for i in md.disasm(data, va)
                     if i.mnemonic != ".byte"]
            if not insns:
                continue
            if insns[0].mnemonic == "jmp" and size <= 8:
                thunk += 1
                continue
            rets = set()
            for ins in insns:
                if ins.mnemonic == "ret":
                    op = ins.op_str.strip()
                    rets.add(int(op, 0) if op else 0)
            if not rets:
                noret += 1
            elif rets == {exp}:
                agree += 1
            elif len(rets) == 1:
                if len(disagree_examples) < 3:
                    disagree_examples.append(
                        (hex(va), exp, sorted(rets)))
                mixed += 1
            else:
                mixed += 1
        judged = agree + mixed
        result[str(key)] = {
            "population": len(items), "sampled": len(sample),
            "agree": agree, "disagree_or_mixed": mixed,
            "no_ret": noret, "thunk": thunk,
            "agreement": (agree / judged) if judged else None,
            "disagree_examples": disagree_examples,
        }
        print(key, result[str(key)])
    json.dump(result, open('/home/hatch/workspace/openfallout3/'
                           'machine-verify/wiring-ffi/out/'
                           'conv_verification.json', 'w'), indent=1)


if __name__ == "__main__":
    main()
