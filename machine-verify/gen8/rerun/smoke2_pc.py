import json, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import e2e
e2e._worker_init("cfg")

PREV = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..",
                    "out", "full-prev-20261210", "results.jsonl")
rows = [json.loads(l) for l in open(PREV)]
picks = []
conv = [r for r in rows if r["stage"] == "convert"][:3]
dele = [r for r in rows if r["stage"] == "emit"
        and "delete" in (r.get("reason") or "")][:3]
for r in conv + dele:
    picks.append((r["va"], r["unit"], r["stage"]))
for va, unit, old_stage in picks:
    res = e2e.attempt({"va": va, "unit": unit}, keep_module=True)
    print(va, "old=", old_stage, "-> new=", res["stage"],
          (res.get("reason") or "")[:90], flush=True)
print("SMOKE2_DONE", flush=True)
