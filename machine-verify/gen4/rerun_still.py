#!/usr/bin/env python3
"""Re-run the coverage attempt over the rows that were still
declaration-only in the 16:46 resolve snapshot, with the current
patched generator (seed-propagation fix). Output:
out/resolve_rerun.jsonl [gen4 lane]"""
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coverage  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
DECL = "宣言のみ・本体なし"


def main():
    rows = []
    for f in ("resolve_snapshot_s0.jsonl", "resolve_snapshot_s1.jsonl"):
        rows += [json.loads(l) for l in
                 open(os.path.join(HERE, "out", f))]
    still = [r for r in rows if not r["ok"]
             and r.get("bucket") == DECL]
    print("still-decl-only rows to rerun:", len(still), flush=True)
    outpath = os.path.join(HERE, "out",
                           sys.argv[1] if len(sys.argv) > 1
                           else "resolve_rerun.jsonl")
    done = set()
    if os.path.exists(outpath):
        for l in open(outpath):
            r = json.loads(l)
            done.add((r["va"], r["unit"]))
    out = open(outpath, "a")
    t0 = time.time()
    n = 0
    for r in still:
        if (r["va"], r["unit"]) in done:
            continue
        res = coverage.attempt(r["unit"], r["va"])
        rec = {"va": r["va"], "unit": r["unit"], "ok": res.get("ok", False),
               "path": res.get("path"), "cls": res.get("cls"),
               "reason": res.get("reason"), "bucket": res.get("bucket"),
               "secs": res.get("secs")}
        out.write(json.dumps(rec, ensure_ascii=False) + "\n")
        out.flush()
        n += 1
        if n % 20 == 0:
            print("%d done, %.0fs" % (n, time.time() - t0), flush=True)
    out.close()
    print("rerun complete: %d rows" % n, flush=True)


if __name__ == "__main__":
    main()
