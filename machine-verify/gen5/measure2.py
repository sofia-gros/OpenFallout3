#!/usr/bin/env python3
"""Shape-targeted re-measurement with the patched gen5 generator.

Usage: measure2.py <out.jsonl> <shape> [<shape> ...] [--sample N]
Shapes are classify.shape_of names (e.g. named-CRT, virtual).
Rows are processed unit-sorted; with --sample N, a deterministic
unit-stratified subset of N rows per shape is used (every unit that
has the shape contributes rows in unit order until N is reached,
taking all rows of small units first)."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import classify  # noqa: E402
import coverage  # noqa: E402

SRC = classify.SRC


def main():
    out_path = sys.argv[1]
    args = sys.argv[2:]
    sample = None
    if "--sample" in args:
        i = args.index("--sample")
        sample = int(args[i + 1])
        args = args[:i] + args[i + 2:]
    shapes = set(args)
    rows = []
    for line in open(SRC):
        r = json.loads(line)
        if r["ok"] or r["bucket"] not in classify.MY:
            continue
        shape, detail = classify.shape_of(r)
        if shape in shapes:
            r = dict(r)
            r["shape"] = shape
            r["detail"] = detail
            rows.append(r)
    if sample is not None:
        by_shape = {}
        for r in rows:
            by_shape.setdefault(r["shape"], []).append(r)
        picked = []
        for shape, lst in by_shape.items():
            lst.sort(key=lambda r: (r["unit"], r["va"]))
            if len(lst) <= sample:
                picked.extend(lst)
                continue
            # unit-stratified: round-robin over units in sorted order
            units = {}
            for r in lst:
                units.setdefault(r["unit"], []).append(r)
            unit_names = sorted(units)
            take = []
            depth = 0
            while len(take) < sample:
                progressed = False
                for u in unit_names:
                    if depth < len(units[u]):
                        take.append(units[u][depth])
                        progressed = True
                        if len(take) >= sample:
                            break
                if not progressed:
                    break
                depth += 1
            picked.extend(take)
        rows = picked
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
            res["old_bucket"] = r["bucket"]
            res["old_reason"] = r["reason"]
            res["shape"] = r["shape"]
            res["detail"] = r["detail"]
            res["wall"] = time.perf_counter() - t0
            out.write(json.dumps(res, ensure_ascii=False) + "\n")
            out.flush()
            done += 1
            if done % 100 == 0:
                print("... %d" % done, flush=True)
    print("done %d" % done)


if __name__ == "__main__":
    main()
