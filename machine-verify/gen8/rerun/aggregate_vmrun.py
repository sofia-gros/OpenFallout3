#!/usr/bin/env python3
"""Aggregate the VM full re-run results for FULL-RERUN-REPORT.md.

Equivalent of the analyze_rerun.py tally, applied to the VM-side results
(the canonical full-population run: same frozen snapshot as the PC run,
all 17,396 rows completed on the VM after the PC became unreachable).
The per-row old-vs-new diff is NOT done here: the old pipeline's per-row
results file exists only on the PC (out/full-prev-20261210).

Inputs:
  vmrun results.jsonl, triage classes.jsonl (per-row difficulty class)
Output: prints the tally and writes aggregate_vmrun.json.
"""
import collections
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from analyze_rerun import norm_reason  # noqa: E402

BASE = os.path.dirname(os.path.abspath(__file__))
NEW = os.path.join(BASE, "vmrun", "gen8", "out", "full", "results.jsonl")
CLASSES = os.path.join(BASE, "..", "..", "triage", "classes.jsonl")


def main():
    rows = []
    for l in open(NEW, encoding="utf-8"):
        l = l.strip()
        if l:
            rows.append(json.loads(l))
    by_key = {}
    dup_keys = 0
    for r in rows:
        k = (r["va"].lower(), r["unit"])
        if k in by_key:
            dup_keys += 1
        by_key[k] = r
    va_count = collections.Counter(r["va"].lower() for r in rows)
    dup_vas = {v: c for v, c in va_count.items() if c > 1}

    cls = {}
    for l in open(CLASSES, encoding="utf-8"):
        r = json.loads(l)
        cls[(r["va"].lower(), r["unit"])] = r

    total = len(by_key)
    stages = collections.Counter(r["stage"] for r in by_key.values())
    ok = stages.get("ok", 0)
    print("rows_in_file=%d unique(va,unit)=%d dup_key_rows=%d "
          "dup_vas=%d (excess %d)"
          % (len(rows), total, dup_keys, len(dup_vas),
             sum(c - 1 for c in dup_vas.values())))
    print("TOTAL ok=%d (%.2f%%) of %d" % (ok, 100.0 * ok / total, total))
    print("stages:", dict(stages.most_common()))

    # class breakdown
    cls_order = ["易", "中", "難", "S"]
    cls_tot = collections.Counter()
    cls_ok = collections.Counter()
    cls_stage = collections.defaultdict(collections.Counter)
    why_tot = collections.Counter()
    why_ok = collections.Counter()
    unmatched = 0
    for k, r in by_key.items():
        c = cls.get(k)
        if c is None:
            unmatched += 1
            name = "?"
        else:
            name = c["cls"]
            why_tot[c["why"]] += 1
            if r["stage"] == "ok":
                why_ok[c["why"]] += 1
        cls_tot[name] += 1
        cls_stage[name][r["stage"]] += 1
        if r["stage"] == "ok":
            cls_ok[name] += 1
    print("class rows unmatched with triage:", unmatched)
    print("--- by class ---")
    for name in cls_order + ["?"]:
        if cls_tot[name]:
            print("  %s total=%d ok=%d (%.2f%%) stages=%s"
                  % (name, cls_tot[name], cls_ok[name],
                     100.0 * cls_ok[name] / cls_tot[name],
                     dict(cls_stage[name].most_common())))
    print("--- by subclass (why) ---")
    for w in sorted(why_tot):
        print("  %-24s total=%5d ok=%5d (%.2f%%)"
              % (w, why_tot[w], why_ok[w], 100.0 * why_ok[w] / why_tot[w]))

    # ok rows by kind
    kinds = collections.Counter(r.get("kind", "?") for r in by_key.values()
                                if r["stage"] == "ok")
    print("ok by kind:", dict(kinds.most_common()))

    # residue classification (non-ok): stage x normalized reason
    res = [r for r in by_key.values() if r["stage"] != "ok"]
    print("--- residue by stage x reason ---")
    residue = {}
    for st, cnt in collections.Counter(r["stage"] for r in res).most_common():
        sub = collections.Counter(norm_reason(r.get("reason"))
                                  for r in res if r["stage"] == st)
        residue[st] = sub.most_common()
        print("  stage %s: %d" % (st, cnt))
        for rs, c2 in sub.most_common(20):
            print("      %5d  %s" % (c2, rs))

    # timeout rows
    to = [r for r in by_key.values() if r["stage"] == "timeout"]
    to_cls = collections.Counter(
        (cls.get((r["va"].lower(), r["unit"])) or {}).get("cls", "?")
        for r in to)
    print("--- timeout rows: %d, by class %s ---"
          % (len(to), dict(to_cls.most_common())))

    summary = {
        "source": "vmrun/gen8/out/full/results.jsonl (VM, frozen snapshot)",
        "rows_in_file": len(rows), "unique_rows": total,
        "dup_key_rows": dup_keys,
        "dup_vas": len(dup_vas),
        "dup_va_excess": sum(c - 1 for c in dup_vas.values()),
        "ok": ok, "ok_rate": ok / total,
        "stages": dict(stages),
        "by_class": {n: {"total": cls_tot[n], "ok": cls_ok[n],
                         "stages": dict(cls_stage[n])}
                     for n in cls_tot},
        "by_subclass": {w: {"total": why_tot[w], "ok": why_ok[w]}
                        for w in why_tot},
        "ok_by_kind": dict(kinds),
        "residue": {st: [[rs, c] for rs, c in v]
                    for st, v in residue.items()},
        "timeout_rows": len(to),
        "timeout_by_class": dict(to_cls),
        "dup_va_list": sorted(dup_vas.items(), key=lambda kv: -kv[1])[:30],
    }
    out = os.path.join(BASE, "aggregate_vmrun.json")
    with open(out, "w", encoding="utf-8") as f:
        json.dump(summary, f, ensure_ascii=False, indent=1)
    print("wrote", out)


if __name__ == "__main__":
    main()
