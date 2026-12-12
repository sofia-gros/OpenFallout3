#!/usr/bin/env python3
"""Analyze convert-stage runs: baseline validation + patched effect.

Compares, per row (va, unit):
  pc-results-full.jsonl  (the production full run's convert failures)
  baseline_out.jsonl      (this lane's baseline reproduction)
  patched_out.jsonl       (patched adapter)
and prints the per-class transition table.
"""
import collections
import json
import sys

HERE = "data"


def load(path):
    out = {}
    try:
        for l in open(path, encoding="utf-8"):
            r = json.loads(l)
            out[(r["va"], r["unit"])] = r
    except FileNotFoundError:
        pass
    return out


def cls(reason):
    if reason is None:
        return "(past)"
    if reason.startswith("transparent wrapper arity"):
        return "transparent wrapper arity"
    return reason


def main():
    pc = {}
    for l in open(HERE + "/pc-results-full.jsonl", encoding="utf-8"):
        r = json.loads(l)
        if r.get("stage") == "convert":
            pc[(r["va"], r["unit"])] = r
    base = load(sys.argv[1] if len(sys.argv) > 1 else HERE + "/baseline_out.jsonl")
    pat = load(sys.argv[2] if len(sys.argv) > 2 else HERE + "/patched_out.jsonl")
    print("population:", len(pc), "baseline rows:", len(base),
          "patched rows:", len(pat))
    # baseline validation
    mism = []
    for k, r in pc.items():
        b = base.get(k)
        if b is None:
            mism.append((k, r["reason"], "MISSING"))
        elif b["stage"] != "convert" or b.get("reason") != r["reason"]:
            mism.append((k, r["reason"],
                         "%s/%s" % (b["stage"], b.get("reason"))))
    print("baseline mismatches vs PC full run:", len(mism))
    for m in mism[:15]:
        print("  ", m)
    if not pat:
        return
    # transitions
    trans = collections.Counter()
    resolved_by_class = collections.Counter()
    total_by_class = collections.Counter()
    for k, r in pc.items():
        c = cls(r["reason"])
        total_by_class[c] += 1
        p = pat.get(k)
        if p is None:
            trans[(c, "MISSING")] += 1
            continue
        if p["stage"] == "past":
            trans[(c, "PAST")] += 1
            resolved_by_class[c] += 1
        else:
            trans[(c, "still: " + cls(p.get("reason")))] += 1
    print("\nper-class (total -> past / transitions):")
    for c, tot in total_by_class.most_common():
        parts = {k2[1]: v for k2, v in trans.items() if k2[0] == c}
        print("  %-42s %5d  past=%-5d %s" % (
            c, tot, resolved_by_class[c],
            {k: v for k, v in parts.items() if k != "PAST"}))
    tot_past = sum(resolved_by_class.values())
    print("\nTOTAL past convert: %d / %d (%.1f%% of convert failures)"
          % (tot_past, len(pc), 100.0 * tot_past / len(pc)))
    print("convert-stage pass over all 17,396 rows: before %d (7.6%%) "
          "-> after %d (%.1f%%) reaching past-convert"
          % (1318, 1318 + tot_past,
             100.0 * (1318 + tot_past) / 17396))


if __name__ == "__main__":
    main()
