#!/usr/bin/env python3
"""Coverage measurement for the reference-implementation generator.

Applies generation to several populations and records, per row: success
(via S template or transpiler), class, failure reason (bucketed), and
wall time. Results go to out/coverage_<pop>.jsonl; a summary is printed.

Usage: coverage.py <pop> [<pop> ...]
  pops: located | s | mismatch | remaining
"""
import csv
import json
import os
import re
import sys
import time
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen  # noqa: E402
import extract  # noqa: E402
from emit import GenFail  # noqa: E402
from cpp import ParseError  # noqa: E402

BASE = os.path.expanduser("~/workspace/openfallout3/machine-verify")
EXE = os.path.expanduser("~/workspace/openfallout3/playercam-work/Fallout3.exe")
img = extract.Image(EXE)


def bucket_reason(r):
    if r.startswith("unmodeled call"):
        return "未モデル呼出"
    if "unmodeled method" in r or "method not defined" in r or "method call on" in r:
        return "未モデルメソッド呼出"
    if "function-pointer" in r or "call of non-function" in r:
        return "関数ポインタ/間接呼出"
    if r.startswith("unknown identifier"):
        return "未解決識別子"
    if "not found" in r or "not in parsed block" in r or "no definition" in r:
        return "正典関数が見つからない"
    if "unsupported statement" in r:
        return "未対応の文"
    if r.startswith("unsupported"):
        return "未対応構文"
    if "unresolved struct" in r:
        return "未解決構造体"
    if "conversion" in r:
        return "型変換"
    if "member access" in r or "no field" in r:
        return "メンバアクセス"
    if "address of" in r:
        return "アドレス取得"
    if "pointer global" in r:
        return "ポインタ・グローバル読取"
    if r.startswith("ca:"):
        return "S:ctor形状"
    if r.startswith("s body"):
        return "S:本体形状不一致"
    if r == "not a void() initializer":
        return "S対象外(署名)"
    if "virtual dispatch" in r:
        return "仮想呼出(ディスパッチ未対応)"
    if "declaration only" in r:
        return "宣言のみ・本体なし"
    if "ambiguous ctor" in r:
        return "ctor多重定義の曖昧さ"
    if "init" in r and ("ctor" in r or "member" in r or "scalar" in r
                        or "array" in r or "pointer field" in r):
        return "初期化子リスト"
    if "default ctor" in r:
        return "既定ctorなし"
    if "target not in units index" in r:
        return "単位索引にない"
    if "target is a method" in r:
        return "メソッド定義(対象外)"
    if r.startswith("EXC"):
        return "内部エラー"
    return "その他"


def attempt(unit_rel, va_hex, allow_s=True):
    t0 = time.perf_counter()
    s_reason = None
    if allow_s:
        try:
            kind, params = gen.try_s_template(unit_rel, va_hex, img)
            _rust = gen.emit_s_rust(va_hex, kind, params)
            return {"ok": True, "path": "S", "cls": "S",
                    "secs": time.perf_counter() - t0}
        except GenFail as e:
            s_reason = str(e)
        except Exception as e:  # noqa: BLE001
            s_reason = "EXC %s: %s" % (type(e).__name__, e)
    try:
        _rust, _em, tinfo = gen.transpile_target(unit_rel, va_hex, img)
        fn = tinfo["entry"]

        def is_struct_t(t):
            return t is not None and t[0] == "struct"

        has_struct = is_struct_t(fn["ret"]) or any(is_struct_t(p[0]) for p in fn["params"])
        if tinfo["kind"] != "free":
            cls = "M"
        else:
            cls = "GEN" if has_struct else "FQ"
        return {"ok": True, "path": "T", "cls": cls,
                "kind": tinfo["kind"],
                "secs": time.perf_counter() - t0}
    except (GenFail, ParseError) as e:
        r = str(e)
        return {"ok": False, "reason": r, "bucket": bucket_reason(r),
                "s_reason": s_reason, "secs": time.perf_counter() - t0}
    except Exception as e:  # noqa: BLE001
        r = "EXC %s: %s" % (type(e).__name__, e)
        return {"ok": False, "reason": r, "bucket": "内部エラー",
                "s_reason": s_reason, "secs": time.perf_counter() - t0}


def pop_located():
    rows = json.load(open(os.path.join(BASE, "phase2/located_joined.json")))
    return [{"pop": "located", "va": r["va"].replace("0x", "").lower(),
             "unit": r["unit"], "gt": r.get("gt")} for r in rows]


def pop_s():
    out = []
    with open(os.path.join(BASE, "phase2/s_family_census.tsv")) as f:
        for r in csv.DictReader(f, delimiter="\t"):
            if r["category"] in ("ca", "f4"):
                out.append({"pop": "s", "va": r["va"].replace("0x", "").lower(),
                            "unit": r["canon_file"], "gt": r["category"]})
    return out


def pop_dataset(name, verdicts):
    out = []
    seen = set()
    with open(os.path.join(BASE, "dataset.tsv")) as f:
        for r in csv.DictReader(f, delimiter="\t"):
            if r["verdict"] not in verdicts:
                continue
            m = re.search(r"FUN_([0-9a-fA-F]{8})", r["canon_symbol"] or "")
            tva = m.group(1).lower() if m else r["va"].lower()
            key = (tva, r["canon_file"])
            if key in seen:
                continue
            seen.add(key)
            out.append({"pop": name, "va": tva, "unit": r["canon_file"],
                        "gt": r["verdict"], "row_va": r["va"]})
    return out


POPS = {
    "located": pop_located,
    "s": pop_s,
    "mismatch": lambda: pop_dataset("mismatch", {"関数あるが中身が違う"}),
    "remaining": lambda: pop_dataset("remaining", {"関数あるが中身が違う", "関数がない未実装", "データ差異"}),
}


def main():
    os.makedirs(os.path.join(os.path.dirname(os.path.abspath(__file__)), "out"), exist_ok=True)
    for name in sys.argv[1:]:
        rows = POPS[name]()
        outpath = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                               "out", "coverage_%s.jsonl" % name)
        ok_by_cls = Counter()
        fail_by_bucket = Counter()
        total_secs = 0.0
        t_start = time.perf_counter()
        with open(outpath, "w") as out:
            for i, row in enumerate(rows):
                res = attempt(row["unit"], row["va"])
                rec = dict(row)
                rec.update(res)
                out.write(json.dumps(rec, ensure_ascii=False) + "\n")
                total_secs += res["secs"]
                if res["ok"]:
                    ok_by_cls[res["cls"]] += 1
                else:
                    fail_by_bucket[res["bucket"]] += 1
                if (i + 1) % 200 == 0:
                    print("[%s] %d/%d ok=%d elapsed=%.0fs" % (
                        name, i + 1, len(rows), sum(ok_by_cls.values()),
                        time.perf_counter() - t_start), flush=True)
        print("== %s: rows=%d ok=%s fail=%s gen_secs=%.1f wall=%.1f" % (
            name, len(rows), dict(ok_by_cls), dict(fail_by_bucket),
            total_secs, time.perf_counter() - t_start), flush=True)


if __name__ == "__main__":
    main()
