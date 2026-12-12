#!/usr/bin/env python3
"""Resolution re-measurement for the declaration-only bucket [gen4].

Re-runs the coverage attempt (patched gen4 generator) over exactly
the 3,489 rows that gen2's coverage_run2 bucketed as
宣言のみ・本体なし, and records per row: fully generated / failed with
a different bucket (no longer declaration-only) / still
declaration-only, with the new reason.

Usage: resolve_run.py <shard_index> <n_shards> <outfile>
Rows are taken in run2 order, strided by shard.
"""
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coverage  # noqa: E402  (gen4 copy: patched gen + bucket_reason)

BASE = os.path.expanduser("~/workspace/openfallout3/machine-verify")
RUN2 = os.path.join(BASE, "gen2/out/coverage_run2.jsonl")
DECL = "宣言のみ・本体なし"


def main():
    shard = int(sys.argv[1])
    nshards = int(sys.argv[2])
    outfile = sys.argv[3]
    rows = [json.loads(l) for l in open(RUN2)]
    rows = [r for r in rows if r.get("bucket") == DECL]
    mine = [r for i, r in enumerate(rows) if i % nshards == shard]
    print("shard %d/%d: %d rows" % (shard, nshards, len(mine)), flush=True)
    done_keys = set()
    if os.path.exists(outfile):
        for l in open(outfile):
            r = json.loads(l)
            done_keys.add((r["va"], r["unit"]))
    out = open(outfile, "a")
    t0 = time.time()
    n = 0
    for r in mine:
        if (r["va"], r["unit"]) in done_keys:
            continue
        res = coverage.attempt(r["unit"], r["va"])
        rec = {"va": r["va"], "unit": r["unit"],
               "old_reason": r.get("reason"),
               "ok": res.get("ok", False),
               "path": res.get("path"), "cls": res.get("cls"),
               "reason": res.get("reason"), "bucket": res.get("bucket"),
               "secs": res.get("secs")}
        out.write(json.dumps(rec, ensure_ascii=False) + "\n")
        out.flush()
        n += 1
        if n % 50 == 0:
            print("%d done, %.0fs elapsed" % (n, time.time() - t0),
                  flush=True)
    out.close()
    print("shard %d complete: %d rows in %.0fs"
          % (shard, n, time.time() - t0), flush=True)


if __name__ == "__main__":
    main()
