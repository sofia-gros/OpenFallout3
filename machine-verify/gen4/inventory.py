#!/usr/bin/env python3
"""Bucket inventory: read the actual canon bodies behind each failure
bucket of the pilot coverage run and classify sub-shapes from the text.
Output: out/inventory.json (counts) + printed summary."""
import collections
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen  # noqa: E402
from extract import CANON_ROOT  # noqa: E402

BASE = os.path.expanduser("~/workspace/openfallout3/machine-verify")
PILOT = os.path.join(BASE, "gen/out/coverage_remaining.jsonl")

MY_BUCKETS = ["未モデル呼出", "未モデルメソッド呼出", "ポインタ・グローバル読取",
              "未解決構造体", "未対応の文", "アドレス取得", "未解決識別子",
              "メンバアクセス", "型変換", "その他"]


def body_of(unit_rel, va):
    try:
        src = gen.load_unit(unit_rel)
    except Exception:
        return None
    bt, fn = gen.extract_block_from_text(src, va, unit_rel)
    if fn is None:
        return None
    return fn


def main():
    rows = [json.loads(l) for l in open(PILOT)]
    out = {}
    for b in MY_BUCKETS:
        sub = [r for r in rows if not r.get("ok") and r.get("bucket") == b]
        entry = {"total": len(sub), "reasons": collections.Counter(),
                 "detail": collections.Counter(), "samples": []}
        for r in sub:
            entry["reasons"][r["reason"]] += 1
        out[b] = entry

    # --- pointer globals: usage pattern in body
    b = "ポインタ・グローバル読取"
    sub = [r for r in rows if not r.get("ok") and r.get("bucket") == b]
    det = out[b]["detail"]
    for r in sub:
        gname = r["reason"].split(": ")[-1]
        body = body_of(r["unit"], r["va"])
        if body is None:
            det["本体抽出不可"] += 1
            continue
        uses = set()
        for m in re.finditer(re.escape(gname) + r"\s*(->|\.|\[|\)|,|;|==|!=|=|&&|\|\||\?|:)", body):
            uses.add(m.group(1))
        if "->" in uses:
            det["-> でメソッド/フィールドアクセス"] += 1
        if "[" in uses:
            det["添字アクセス"] += 1
        if "==" in uses or "!=" in uses:
            det["NULL等との比較"] += 1
        if re.search(re.escape(gname) + r"\s*\)", body):
            det["引数として受け渡し"] += 1
        if not uses:
            det["その他(要目視)"] += 1
        if len(out[b]["samples"]) < 3:
            out[b]["samples"].append({"va": r["va"], "unit": r["unit"],
                                      "global": gname,
                                      "body": body[:600]})

    # --- unresolved structs: is the struct defined anywhere in canon?
    b = "未解決構造体"
    sub = [r for r in rows if not r.get("ok") and r.get("bucket") == b]
    det = out[b]["detail"]
    names = collections.Counter()
    for r in sub:
        m = re.search(r"unresolved struct (?:local )?(\S+)$", r["reason"])
        if m:
            names[m.group(1)] += 1
    out[b]["struct_names"] = names
    # search canon tree for definitions of the top names (once per name)
    import subprocess
    for nm, cnt in names.most_common(40):
        p = subprocess.run(
            ["grep", "-rl", "--include=*.cpp", "-E",
             r"(struct|class)\s+%s\s*(:|\{)" % re.escape(nm),
             CANON_ROOT], capture_output=True, text=True)
        files = [l for l in p.stdout.splitlines() if l]
        det["定義あり(他ファイル含む): %s" % nm] = len(files)
        if not files:
            det["定義が見つからない: %s" % nm] = 0

    # --- unsupported statements: switch sub-shapes
    b = "未対応の文"
    sub = [r for r in rows if not r.get("ok") and r.get("bucket") == b]
    det = out[b]["detail"]
    for r in sub:
        if "switch" not in r["reason"]:
            continue
        body = body_of(r["unit"], r["va"])
        if body is None:
            det["switch: 本体抽出不可"] += 1
            continue
        det["switch: default あり" if "default" in body else "switch: default なし"] += 1
        det["switch: fallthrough あり" if re.search(
            r"case[^:]*:[^}]*?(case|default)", body, re.S) and
            body.count("break") < body.count("case") else "switch: 全case break"] += 1
        det["switch: case 範囲/式" if re.search(r"case\s+[^:]*[-+*/]", body) else "switch: case 単純"] += 1

    # --- address-of: target kind
    b = "アドレス取得"
    sub = [r for r in rows if not r.get("ok") and r.get("bucket") == b]
    det = out[b]["detail"]
    for r in sub:
        det[r["reason"]] += 1

    # --- unmodeled calls: callee classes
    b = "未モデル呼出"
    sub = [r for r in rows if not r.get("ok") and r.get("bucket") == b]
    det = out[b]["detail"]
    callees = collections.Counter()
    for r in sub:
        m = re.search(r"unmodeled call (\S+)$", r["reason"])
        if m:
            callees[m.group(1)] += 1
    for nm, cnt in callees.items():
        if nm.startswith("FUN_"):
            det["FUN_(正典内関数)"] += cnt
        else:
            det["名前付き: %s" % nm] += cnt
    out[b]["callees"] = callees

    # --- unmodeled method calls
    b = "未モデルメソッド呼出"
    sub = [r for r in rows if not r.get("ok") and r.get("bucket") == b]
    det = out[b]["detail"]
    for r in sub:
        if "method call on global object" in r["reason"]:
            det["グローバルオブジェクトへのメソッド呼出"] += 1
        elif "vtbl" in r["reason"]:
            det["vtbl 経由"] += 1
        elif r["reason"].startswith("unmodeled method"):
            det["未定義メソッド(フィクスチャ対象)"] += 1
        else:
            det[r["reason"][:60]] += 1

    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)),
                           "out", "inventory.json"), "w") as f:
        json.dump({k: {"total": v["total"],
                       "reasons": v["reasons"].most_common(15),
                       "detail": v["detail"].most_common(60),
                       "struct_names": v.get("struct_names", {}).most_common(30)
                       if isinstance(v.get("struct_names"), collections.Counter) else v.get("struct_names"),
                       "callees": v.get("callees", {}).most_common(40)
                       if isinstance(v.get("callees"), collections.Counter) else v.get("callees"),
                       "samples": v["samples"]}
                   for k, v in out.items()}, f, ensure_ascii=False, indent=1,
                  default=str)
    for b in MY_BUCKETS:
        v = out[b]
        print("== %s: %d" % (b, v["total"]))
        for k, c in v["detail"].most_common(20):
            print("    %5d  %s" % (c, k))


if __name__ == "__main__":
    main()
