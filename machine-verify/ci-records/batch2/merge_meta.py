#!/usr/bin/env python3
"""Merge free + method casemeta, emit the placeholder gb_tables.json,
and split the population into CI batches by def_unit.

- calib/casemeta.json (casegen, free) is backed up to
  casemeta_free.json, then replaced by the union with
  casemeta_m.json (build_m_tl); the same union is written to
  casemeta_all.json (differ/assemble input).
- calib/gb_tables.json: stage-1 placeholder; every used global is
  {"name": ..., "unresolved": "not-in-stubmap"} (batch-1 format), so
  stage-1 drivers carry no GB readback.  The real tables come back
  from the stage-1 CI runs.
- work/batches.json: units assigned whole to batches, largest units
  first, each to the currently smallest batch (rows), max 30 units
  per batch.
"""
import json
import os
import re
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
CALIB = os.path.join(HERE, "calib")
N_BATCHES = 6
MAX_UNITS = 30


def tag_of(unit):
    return re.sub(r"[^A-Za-z0-9]+", "_", unit).strip("_")


def main():
    free = json.load(open(os.path.join(CALIB, "casemeta.json"),
                          encoding="utf-8"))
    json.dump(free, open(os.path.join(CALIB, "casemeta_free.json"), "w"),
              indent=0)
    meth = {}
    mp = os.path.join(CALIB, "casemeta_m.json")
    if os.path.exists(mp):
        meth = json.load(open(mp, encoding="utf-8"))
    both = dict(free)
    for va, m in meth.items():
        if va in both:
            print("WARN overlap (kept free):", va)
            continue
        both[va] = m
    json.dump(both, open(os.path.join(CALIB, "casemeta.json"), "w"),
              indent=0)
    json.dump(both, open(os.path.join(CALIB, "casemeta_all.json"), "w"),
              indent=0)
    gbt = {}
    for va, m in both.items():
        gbt[va] = [{"name": g["name"], "unresolved": "not-in-stubmap"}
                   for g in m.get("used_globals", [])]
    json.dump(gbt, open(os.path.join(CALIB, "gb_tables.json"), "w"),
              indent=0)
    print("casemeta: free=%d method=%d total=%d"
          % (len(free), len(meth), len(both)))

    by_unit = defaultdict(list)
    for va, m in both.items():
        by_unit[m["unit"]].append(va)
    units = sorted(by_unit.items(), key=lambda kv: -len(kv[1]))
    batches = [{"units": [], "rows": 0} for _ in range(N_BATCHES)]
    for unit, vas in units:
        cand = [b for b in batches if len(b["units"]) < MAX_UNITS]
        b = min(cand, key=lambda b: b["rows"])
        b["units"].append(unit)
        b["rows"] += len(vas)
    out = {}
    for i, b in enumerate(batches):
        name = "b%02d" % (i + 1)
        out[name] = {"units": sorted(b["units"],
                                     key=lambda u: tag_of(u)),
                     "rows": b["rows"]}
        print("%s: units=%d rows=%d" % (name, len(b["units"]), b["rows"]))
    json.dump(out, open(os.path.join(HERE, "work", "batches.json"), "w"),
              indent=1)


if __name__ == "__main__":
    main()
