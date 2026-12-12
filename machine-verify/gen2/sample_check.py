#!/usr/bin/env python3
"""Deterministic seed-42 regression sample from the gen2 baseline.

Selects 8 baseline-ok rows and 22 baseline-fail rows from
out/coverage_baseline.jsonl, reruns the current generator through the
same coverage.attempt path used by coverage.py, and writes a compact
JSON summary to out/sample_check_seed42.json.
"""

import json
import os
import random
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import coverage  # noqa: E402


def main():
    baseline_path = os.path.join(HERE, "out", "coverage_baseline.jsonl")
    rows = [json.loads(line) for line in open(baseline_path, encoding="utf-8")]
    ok_rows = [r for r in rows if r.get("ok")]
    fail_rows = [r for r in rows if not r.get("ok")]

    rng = random.Random(42)
    sample = rng.sample(ok_rows, 8) + rng.sample(fail_rows, 22)

    results = []
    for row in sample:
        started = time.perf_counter()
        result = coverage.attempt(row["unit"], row["va"])
        elapsed = time.perf_counter() - started
        results.append({
            "va": row["va"],
            "unit": row["unit"],
            "baseline_ok": bool(row.get("ok")),
            "baseline_bucket": row.get("bucket"),
            "baseline_reason": row.get("reason"),
            "current_ok": bool(result.get("ok")),
            "current_bucket": result.get("bucket"),
            "current_reason": result.get("reason"),
            "current_cls": result.get("cls"),
            "secs": elapsed,
        })

    summary = {
        "seed": 42,
        "sample_size": len(results),
        "baseline_ok_sampled": sum(1 for r in results if r["baseline_ok"]),
        "baseline_fail_sampled": sum(1 for r in results if not r["baseline_ok"]),
        "regressions": [r for r in results if r["baseline_ok"] and not r["current_ok"]],
        "newly_generated": [r for r in results if not r["baseline_ok"] and r["current_ok"]],
        "still_failing": [r for r in results if not r["baseline_ok"] and not r["current_ok"]],
        "results": results,
    }
    out_path = os.path.join(HERE, "out", "sample_check_seed42.json")
    with open(out_path, "w", encoding="utf-8") as f:
        json.dump(summary, f, ensure_ascii=False, indent=2)
    print(json.dumps({
        "sample_size": summary["sample_size"],
        "regressions": len(summary["regressions"]),
        "newly_generated": len(summary["newly_generated"]),
        "still_failing": len(summary["still_failing"]),
        "regression_vas": [r["va"] for r in summary["regressions"]],
        "newly_generated_vas": [r["va"] for r in summary["newly_generated"]],
    }, ensure_ascii=False))


if __name__ == "__main__":
    main()
