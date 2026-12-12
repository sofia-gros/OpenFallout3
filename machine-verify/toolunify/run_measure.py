#!/usr/bin/env python3
"""Unified-tool batch measurement: each row in its own subprocess
(per-row timeout + address-space cap), resumable by VA.

Usage: run_measure.py <rows.jsonl> <out.jsonl> [timeout_secs] [parallel]
Each result records own_stage (the own generator alone) and the final
stage/engine after the Cpp2Rust fallback, so one run yields both the
pre-unification and post-unification numbers under identical
conditions.
"""
import json, os, resource, subprocess, sys
from concurrent.futures import ThreadPoolExecutor, as_completed

HERE = os.path.dirname(os.path.abspath(__file__))
PY = os.path.join(HERE, "host", "venv", "bin", "python")
RUN_ONE = os.path.join(HERE, "unify_one.py")
RLIMIT_AS = 3 * 1024 * 1024 * 1024


def _limits():
    resource.setrlimit(resource.RLIMIT_AS, (RLIMIT_AS, RLIMIT_AS))


def run_row(row, timeout):
    va, unit = row["va"], row["unit"]
    try:
        p = subprocess.run(
            [PY, RUN_ONE, va, unit], capture_output=True, text=True,
            timeout=timeout, preexec_fn=_limits)
        for line in reversed(p.stdout.strip().splitlines()):
            if line.startswith("{"):
                return json.loads(line)
        return {"va": va, "unit": unit, "stage": "emit",
                "own_stage": "emit", "engine": None,
                "reason": "no result (rc=%d): %s"
                          % (p.returncode, p.stderr.strip()[-300:])}
    except subprocess.TimeoutExpired:
        return {"va": va, "unit": unit, "stage": "timeout",
                "own_stage": "timeout", "engine": None,
                "reason": "exceeded %ds per-row timeout" % timeout}


def main():
    rows_path, out_path = sys.argv[1], sys.argv[2]
    timeout = int(sys.argv[3]) if len(sys.argv) > 3 else 600
    par = int(sys.argv[4]) if len(sys.argv) > 4 else 2
    rows = [json.loads(l) for l in open(rows_path)]
    done = set()
    if os.path.exists(out_path):
        for l in open(out_path):
            done.add(json.loads(l)["va"])
    todo = [r for r in rows if r["va"] not in done]
    print("rows=%d done=%d todo=%d timeout=%ds par=%d"
          % (len(rows), len(done), len(todo), timeout, par), flush=True)
    ok = own_ok = 0
    with open(out_path, "a") as f, ThreadPoolExecutor(par) as ex:
        futs = {ex.submit(run_row, r, timeout): r for r in todo}
        for fut in as_completed(futs):
            res = fut.result()
            f.write(json.dumps(res, ensure_ascii=False) + "\n")
            f.flush()
            if res.get("stage") == "ok":
                ok += 1
            if res.get("own_stage") == "ok":
                own_ok += 1
            print("%s own=%s final=%s engine=%s" % (
                res["va"], res.get("own_stage"), res.get("stage"),
                res.get("engine")), flush=True)
    print("batch ok=%d own_ok=%d" % (ok, own_ok), flush=True)


if __name__ == "__main__":
    main()
