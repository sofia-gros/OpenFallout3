#!/usr/bin/env python3
"""Joint corroboration cells for the va channel on the benchmark:
P(function at embedded VA is the true def) by unit agreement x
signature agreement x marker state.  Decides the apply2 channels.
"""
import json
import os
import sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bench_marker
import candgen
import common

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)


def main():
    corpus = common.Corpus().load()
    markers = json.load(open(os.path.join(MV, "oracle", "markers.json")))
    agg = defaultdict(lambda: [0, 0])
    for line in open(os.path.join(common.TYPEDB, "decl_methods.jsonl")):
        r = json.loads(line)
        if not (r["matched"] and len(r["def_vas"]) == 1):
            continue
        if not common.FUN_VA_RE.match(r["method"] or ""):
            continue
        s = candgen.route_va(corpus, r["method"])
        if not s:
            continue
        va = next(iter(s))
        fn = corpus.functions[va]
        dinfo = corpus.decl_info.get((r["identity"], r["method"]), {})
        ident_units = corpus.identities.get(
            r["identity"], {}).get("units", set())
        decl_units = dinfo.get("units", set()) | ident_units
        funits = {fn.get("unit")} | set(fn.get("def_units") or [])
        unit = bool(funits & decl_units)
        sig = common.sig_score(dinfo.get("sigs"), fn)
        ms = bench_marker.marker_state(markers, va, r["method"])
        ok = 1 if va == r["def_vas"][0] else 0
        for key in (f"unit={unit}|sig07={sig >= 0.7}",
                    f"unit={unit}|sigfull={sig >= 0.999}",
                    f"unit={unit}|sig07={sig >= 0.7}|marker={ms}",
                    f"unit={unit}|sigfull={sig >= 0.999}|marker={ms}"):
            agg[key][0] += 1
            agg[key][1] += ok
    out = {k: {"n": v[0], "correct": v[1],
               "precision": v[1] / v[0] if v[0] else None}
           for k, v in sorted(agg.items())}
    with open(os.path.join(HERE, "bench_joint_results.json"), "w") as f:
        json.dump(out, f, indent=1, ensure_ascii=False)
    print(json.dumps(out, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
