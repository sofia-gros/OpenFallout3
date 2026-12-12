#!/usr/bin/env python3
"""Diff old vs new full-run results for FULL-RERUN-REPORT.md.

Usage: analyze_rerun.py <old_results.jsonl> <new_results.jsonl> [out.json]

Prints: stage distributions, ok counts/rates, gained rows (old not-ok ->
new ok, by old stage), lost rows (old ok -> new not-ok, grouped by new
stage + normalized reason), the old->new stage transition matrix, and the
new residue classification (stage x normalized reason class).
"""
import collections
import json
import re
import sys


def load(path):
    out = {}
    for l in open(path, encoding="utf-8"):
        l = l.strip()
        if not l:
            continue
        r = json.loads(l)
        out[(r["va"].lower(), r["unit"])] = r
    return out


def norm_reason(reason):
    s = reason or ""
    s = re.sub(r"FUN_[0-9a-fA-F]+", "FUN_*", s)
    s = re.sub(r"DAT_[0-9a-fA-F]+", "DAT_*", s)
    s = re.sub(r"0x[0-9a-fA-F]+", "0x*", s)
    s = re.sub(r"\b[0-9a-f]{8}\b", "VA", s)
    s = re.sub(r"\d+", "#", s)
    return s[:100]


def main():
    old = load(sys.argv[1])
    new = load(sys.argv[2])
    pop = set(old) | set(new)
    print("population(union)=%d old=%d new=%d" % (len(pop), len(old), len(new)))

    def dist(d):
        c = collections.Counter(r["stage"] for r in d.values())
        ok = c.get("ok", 0)
        return c, ok

    oc, ook = dist(old)
    nc, nok = dist(new)
    print("OLD stages:", dict(oc), "ok=%d (%.2f%%)" % (ook, 100.0 * ook / len(old)))
    print("NEW stages:", dict(nc), "ok=%d (%.2f%%)" % (nok, 100.0 * nok / len(new)))

    gained = [(k, old[k], new[k]) for k in pop
              if k in old and k in new
              and old[k]["stage"] != "ok" and new[k]["stage"] == "ok"]
    lost = [(k, old[k], new[k]) for k in pop
            if k in old and k in new
            and old[k]["stage"] == "ok" and new[k]["stage"] != "ok"]
    print("gained=%d lost=%d net=%+d" % (len(gained), len(lost),
                                         len(gained) - len(lost)))
    print("gained by old stage:",
          dict(collections.Counter(o["stage"] for _, o, _ in gained)))

    print("--- lost rows (regressions), grouped by new stage+reason ---")
    lg = collections.Counter((n["stage"], norm_reason(n.get("reason")))
                             for _, _, n in lost)
    for (st, rs), cnt in lg.most_common():
        print("  %4d  %s  %s" % (cnt, st, rs))
    print("--- lost rows, individual ---")
    for (va, unit), o, n in sorted(lost):
        print("  %s %s -> %s: %s" % (va, unit, n["stage"],
                                     (n.get("reason") or "")[:100]))

    print("--- transition matrix (old stage -> new stage) ---")
    tm = collections.Counter((old[k]["stage"], new[k]["stage"])
                             for k in pop if k in old and k in new)
    for (a, b), cnt in sorted(tm.items()):
        print("  %-8s -> %-8s %d" % (a, b, cnt))

    print("--- new residue classification (non-ok) ---")
    res = [r for r in new.values() if r["stage"] != "ok"]
    by_stage = collections.Counter(r["stage"] for r in res)
    for st, cnt in by_stage.most_common():
        print("  stage %-8s %d" % (st, cnt))
        sub = collections.Counter(
            norm_reason(r.get("reason")) for r in res if r["stage"] == st)
        for rs, c2 in sub.most_common(15):
            print("      %5d  %s" % (c2, rs))

    if len(sys.argv) > 3:
        summary = {
            "old_ok": ook, "new_ok": nok,
            "old_total": len(old), "new_total": len(new),
            "gained": len(gained), "lost": len(lost),
            "old_stages": dict(oc), "new_stages": dict(nc),
            "lost_rows": [{"va": k[0], "unit": k[1], "new_stage": n["stage"],
                           "new_reason": n.get("reason") or ""}
                          for k, _, n in sorted(lost)],
        }
        with open(sys.argv[3], "w", encoding="utf-8") as f:
            json.dump(summary, f, ensure_ascii=False, indent=1)
        print("wrote", sys.argv[3])


if __name__ == "__main__":
    main()
