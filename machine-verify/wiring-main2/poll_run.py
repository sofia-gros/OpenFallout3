#!/usr/bin/env python3
"""Poll build-windows for the fix commit until it completes; then list artifacts."""
import sys
import time

sys.path.insert(0, ".")
import push_wiring as pw

TARGET_SHA = "bda94eb63f0488d2e6e7b4567b6bbce2abd12378"
REPO = pw.REPO

run_id = None
deadline = time.time() + 2400  # 40 min cap
while time.time() < deadline:
    status, data = pw.api(
        "GET",
        f"/repos/{REPO}/actions/runs?branch=ci/windows-build&per_page=10")
    if status != 200:
        print(f"runs list HTTP {status}: {data}", flush=True)
        sys.exit(1)
    for r in data.get("workflow_runs", []):
        if r["head_sha"] == TARGET_SHA and r["name"] == "build-windows":
            run_id = r["id"]
            print(f"run {run_id}: status={r['status']} "
                  f"conclusion={r['conclusion']}", flush=True)
            if r["status"] == "completed":
                status2, arts = pw.api(
                    "GET", f"/repos/{REPO}/actions/runs/{run_id}/artifacts")
                if status2 == 200:
                    for a in arts.get("artifacts", []):
                        print(f"artifact: {a['name']} id={a['id']} "
                              f"size={a['size_in_bytes']} "
                              f"expired={a['expired']}", flush=True)
                else:
                    print(f"artifacts HTTP {status2}: {arts}", flush=True)
                sys.exit(0 if r["conclusion"] == "success" else 2)
            break
    if run_id is None:
        print("run not visible yet", flush=True)
    time.sleep(60)

print("TIMEOUT waiting for run completion", flush=True)
sys.exit(3)
