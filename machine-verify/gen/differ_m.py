#!/usr/bin/env python3
"""Differ for GENERATED method rows (build_m.py sample).

Comparison semantics: identical to differ_gen.py (PRINT events with the
real format string + value bits, arena write diff) plus a full-width
RET eax comparison. The canon driver pre-normalizes eax (width masking
for narrow integer returns, fixture-offset normalization for pointer
returns, 0 for void/ctor/dtor), and the Rust adapter prints the
corresponding value, so eax is compared exactly. edx is not compared
(the generated side has no edx dimension, as in the pilot).

Usage: differ_m.py <canon_results> <rust_results> [...]
Prints a JSON object keyed by VA with per-row case/match counts and
diffs, plus a summary line on stderr.
"""
import json
import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
from differ_gen import parse, canon_events, rust_events  # noqa: E402


def compare_case(c, r):
    diffs = []
    for field in ("eax", "f32", "out64"):
        if field in c["ret"] or field in r["ret"]:
            if c["ret"].get(field) != r["ret"].get(field):
                diffs.append("RET-%s canon=%s rust=%s"
                             % (field, c["ret"].get(field),
                                r["ret"].get(field)))
    if c.get("exc"):
        diffs.append("CANON-EXC %s" % c["exc"])
    ce, re_ = canon_events(c), rust_events(r)
    if len(ce) != len(re_):
        diffs.append("EV-count canon=%d rust=%d" % (len(ce), len(re_)))
    else:
        for a, b in zip(ce, re_):
            if a["kind"] != b["kind"]:
                diffs.append("EV-kind canon=%s rust=%s"
                             % (a["kind"], b["kind"]))
            elif a["kind"] == "PRINT":
                if a["value"] != b["value"]:
                    diffs.append("EV-value canon=%s rust=%s"
                                 % (a["value"], b["value"]))
                elif a["str"] != b["str"]:
                    diffs.append("EV-string canon=%r rust=%r"
                                 % (a["str"], b["str"]))
            elif a["str"] != b["str"]:
                diffs.append("EV-call canon=%s rust=%s" % (a["str"], b["str"]))
    if c["wr"] != r["wr"]:
        ck, rk = set(c["wr"]), set(r["wr"])
        diffs.append("WR-arena canon-runs=%s rust-runs=%s"
                     % (sorted(ck), sorted(rk)))
        for off in sorted(ck & rk):
            if c["wr"][off] != r["wr"][off]:
                diffs.append("WR-bytes off=%d canon=%s rust=%s"
                             % (off, c["wr"][off].hex(), r["wr"][off].hex()))
    return diffs


def main():
    pairs = [(sys.argv[i], sys.argv[i + 1])
             for i in range(1, len(sys.argv), 2)]
    all_rows = {}
    for cpath, rpath in pairs:
        canon, rust = parse(cpath), parse(rpath)
        for cid, c in canon.items():
            r = rust.get(cid)
            va = c["va"]
            row = all_rows.setdefault(va, {"cases": 0, "match": 0,
                                           "diffs": []})
            if r is None:
                row["cases"] += 1
                row["diffs"].append("%s: MISSING rust case" % cid)
                continue
            diffs = compare_case(c, r)
            row["cases"] += 1
            if diffs:
                row["diffs"].extend("%s: %s" % (cid, d) for d in diffs)
            else:
                row["match"] += 1
    tot_c = sum(r["cases"] for r in all_rows.values())
    tot_m = sum(r["match"] for r in all_rows.values())
    full = sum(1 for r in all_rows.values() if r["cases"] and r["match"] == r["cases"])
    print("rows=%d full_match=%d cases=%d case_match=%d"
          % (len(all_rows), full, tot_c, tot_m), file=sys.stderr)
    print(json.dumps({"rows": all_rows}, indent=1))


if __name__ == "__main__":
    main()
