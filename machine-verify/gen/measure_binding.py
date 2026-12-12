#!/usr/bin/env python3
"""Measure how often a generatable M row's resolved (owner, name)
disagrees with the units.json mangled symbol for the same VA
(neighbor-binding risk of the block/marker fallback).

Reads out/coverage_*.jsonl (located/mismatch/remaining), takes every
ok cls-M row, re-runs transpile_target, and compares ti owner/name
against the demangled symbol. Writes out/binding_check.jsonl and
prints a summary. Measurement only; changes nothing.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen  # noqa: E402
import extract  # noqa: E402

GEN_DIR = os.path.dirname(os.path.abspath(__file__))
img = extract.Image()


def main():
    cand = []
    seen = set()
    for pop in ("located", "mismatch", "remaining"):
        path = os.path.join(GEN_DIR, "out", "coverage_%s.jsonl" % pop)
        for line in open(path):
            r = json.loads(line)
            if r.get("ok") and r.get("cls") == "M" and r["va"] not in seen:
                seen.add(r["va"])
                cand.append((pop, r["unit"], r["va"]))
    print("M-ok rows:", len(cand))
    out = open(os.path.join(GEN_DIR, "out", "binding_check.jsonl"), "w")
    n_match = n_mismatch = n_nodem = n_fail = 0
    for pop, unit, va in cand:
        rec = {"pop": pop, "unit": unit, "va": va}
        try:
            _text, _em, ti = gen.transpile_target(unit, va, img)
        except Exception as e:  # noqa: BLE001
            rec["result"] = "transpile-fail: %s" % e
            n_fail += 1
            out.write(json.dumps(rec) + "\n")
            continue
        dem = ti["dem"]
        rec["owner"], rec["name"] = ti["owner"], ti["name"]
        if dem is None or dem.get("kind") not in ("method", "ctor", "dtor"):
            rec["result"] = "no-demangle"
            n_nodem += 1
        else:
            rec["dem_owner"] = dem["scopes"][0] if dem.get("scopes") else None
            rec["dem_name"] = dem.get("name")
            # FUN_<va> symbol names are uninformative (the build could
            # not name the function); only the owner is checked then.
            name_ok = dem.get("name") == "FUN_" + va \
                or ti["name"] == dem.get("name")
            owner_ok = not rec["dem_owner"] \
                or ti["owner"] == rec["dem_owner"]
            if name_ok and owner_ok:
                rec["result"] = "match"
                n_match += 1
            else:
                rec["result"] = "MISMATCH"
                n_mismatch += 1
        out.write(json.dumps(rec) + "\n")
    out.close()
    print("match=%d mismatch=%d no-demangle=%d transpile-fail=%d"
          % (n_match, n_mismatch, n_nodem, n_fail))


if __name__ == "__main__":
    main()
