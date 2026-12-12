#!/usr/bin/env python3
"""Re-run generation attempts for the 3,389 rows of the call /
identifier / virtual buckets against this directory's generator copy
and record per-row results (ok + new reason) as JSONL.

Usage: measure.py <out.jsonl> [va ...]
With no VA list, runs all rows of the four buckets from gen2's
coverage_run2.jsonl."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coverage  # noqa: E402

MY = ("未モデル呼出", "未解決識別子", "仮想呼出(ディスパッチ未対応)",
      "未モデルメソッド呼出")
SRC = "/home/hatch/workspace/openfallout3/machine-verify/gen2/out/coverage_run2.jsonl"


def main():
    out_path = sys.argv[1]
    want = set(sys.argv[2:])
    rows = []
    for line in open(SRC):
        r = json.loads(line)
        if not r["ok"] and r["bucket"] in MY:
            if want and r["va"] not in want:
                continue
            rows.append(r)
    rows.sort(key=lambda r: (r["unit"], r["va"]))
    done = 0
    if os.path.exists(out_path):
        for line in open(out_path):
            done += 1
        rows = rows[done:]
        print("resuming at %d" % done, flush=True)
    with open(out_path, "a") as out:
        for r in rows:
            t0 = time.perf_counter()
            try:
                res = coverage.attempt(r["unit"], r["va"])
            except Exception as e:  # noqa: BLE001
                res = {"ok": False, "reason": "EXC %s: %s" % (type(e).__name__, e),
                       "bucket": "内部エラー"}
            res = dict(res)
            res["va"] = r["va"]
            res["unit"] = r["unit"]
            res["old_bucket"] = r["bucket"]
            res["old_reason"] = r["reason"]
            res["wall"] = time.perf_counter() - t0
            out.write(json.dumps(res, ensure_ascii=False) + "\n")
            out.flush()
            done += 1
            if done % 200 == 0:
                print("... %d" % done, flush=True)
    print("done %d" % done)


if __name__ == "__main__":
    main()
