#!/usr/bin/env python3
"""Cross-check 'canon function not found' rows against f3_decomp's
build/units.json (the authoritative VA -> unit map), and re-attempt
generation with the corrected unit where the dataset's canon_file
disagrees with units.json.

Output: out/recheck_notfound.jsonl + printed summary.
"""
import json
import os
import re
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coverage  # noqa: E402

UJ = os.path.expanduser("~/workspace/openfallout3/f3_decomp/build/units.json")


def build_map():
    uj = json.load(open(UJ))
    m = {}
    for u in uj["units"]:
        for f in u["functions"]:
            mm = re.search(r"FUN_([0-9a-fA-F]{8})", f.get("symbol") or "")
            if mm:
                m[mm.group(1).lower()] = u["source"]
    return m


def main():
    fmap = build_map()
    print("units.json FUN map:", len(fmap))
    out = open(os.path.join(os.path.dirname(os.path.abspath(__file__)),
                            "out", "recheck_notfound.jsonl"), "w")
    for pop in ("located", "mismatch", "remaining"):
        rows = [json.loads(l) for l in open(
            os.path.join(coverage.BASE, "gen", "out", "coverage_%s.jsonl" % pop))]
        nf = [r for r in rows if not r["ok"] and r["bucket"] == "正典関数が見つからない"]
        cats = Counter()
        recovered = Counter()
        for r in nf:
            true_unit = fmap.get(r["va"])
            if true_unit is None:
                cat = "units.jsonにも無い"
            elif true_unit.lower() != r["unit"].lower():
                cat = "datasetのファイル誤り"
                res = coverage.attempt(true_unit, r["va"])
                recovered["ok:" + res["cls"] if res["ok"] else "fail:" + res["bucket"]] += 1
                out.write(json.dumps({"pop": pop, "va": r["va"],
                                      "dataset_unit": r["unit"],
                                      "true_unit": true_unit, **res},
                                     ensure_ascii=False) + "\n")
            else:
                cat = "ファイル一致だが抽出失敗"
            cats[cat] += 1
        print(pop, "not-found", len(nf), dict(cats), "recovered:", dict(recovered), flush=True)
    out.close()


if __name__ == "__main__":
    main()
