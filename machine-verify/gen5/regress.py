#!/usr/bin/env python3
"""Regression guard: re-run a stratified slice of rows that
SUCCEEDED in gen2's coverage_run2 with the patched gen5 generator.
Any row that flips to failure is a patch regression.

Usage: regress.py <out.jsonl> [count]"""
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coverage  # noqa: E402

SRC = "/home/hatch/workspace/openfallout3/machine-verify/gen2/out/coverage_run2.jsonl"


def main():
    out_path = sys.argv[1]
    count = int(sys.argv[2]) if len(sys.argv) > 2 else 120
    oks = []
    for line in open(SRC):
        r = json.loads(line)
        if r["ok"]:
            oks.append(r)
    step = max(1, len(oks) // count)
    rows = oks[::step][:count]
    rows.sort(key=lambda r: (r["unit"], r["va"]))
    done = 0
    if os.path.exists(out_path):
        done = sum(1 for _ in open(out_path))
        rows = rows[done:]
        print("resuming at %d" % done, flush=True)
    with open(out_path, "a") as out:
        for r in rows:
            t0 = time.perf_counter()
            try:
                res = coverage.attempt(r["unit"], r["va"])
            except Exception as e:  # noqa: BLE001
                res = {"ok": False,
                       "reason": "EXC %s: %s" % (type(e).__name__, e),
                       "bucket": "内部エラー"}
            res = dict(res)
            res["va"] = r["va"]
            res["unit"] = r["unit"]
            res["old_kind"] = r.get("kind")
            res["wall"] = time.perf_counter() - t0
            out.write(json.dumps(res, ensure_ascii=False) + "\n")
            out.flush()
            done += 1
    print("done %d" % done)


if __name__ == "__main__":
    main()
