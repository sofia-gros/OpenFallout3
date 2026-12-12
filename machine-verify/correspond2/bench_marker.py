#!/usr/bin/env python3
"""Independent validation of the va route via canon-text markers.

oracle/markers.json maps VA -> definition sites recorded in the
canon text itself (@fnv/@f3 markers: unit, owner, name, kind).  This
is independent of the typedb name-join that built the benchmark, so
"marker at the embedded VA carries the declaration's method name" is
an independent corroboration channel.

On the benchmark FUN_ items whose embedded VA holds a function
record, measure P(that function is the true def) conditioned on:
  marker name match / marker present with other name / no marker,
  unit agreement, signature agreement, and their combinations.
The same joint rates are then measured on a sample of the real
no-same-name-candidate FUN_ population (where correctness is
unknown, but the corroboration rates bound the channel's yield).
"""
import json
import os
import random
import sys
from collections import Counter, defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import candgen
import common

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)


def marker_state(markers, va, method):
    sites = markers.get(va)
    if not sites:
        return "none"
    if any(s.get("name") == method for s in sites):
        return "name_match"
    return "other_name"


def cond_stats(rows):
    """rows: list of (key, correct_or_None)."""
    agg = defaultdict(lambda: [0, 0])
    for key, ok in rows:
        agg[key][0] += 1
        if ok:
            agg[key][1] += 1
    return {k: {"n": v[0], "correct": v[1],
                "precision": (v[1] / v[0]) if v[0] else None}
            for k, v in sorted(agg.items())}


def main():
    corpus = common.Corpus().load()
    markers = json.load(open(os.path.join(MV, "oracle", "markers.json")))

    def va_row(ident, method, truth):
        s = candgen.route_va(corpus, method)
        if not s:
            return None
        va = next(iter(s))
        fn = corpus.functions[va]
        dinfo = corpus.decl_info.get((ident, method), {})
        ident_units = corpus.identities.get(ident, {}).get("units", set())
        decl_units = dinfo.get("units", set()) | ident_units
        funits = {fn.get("unit")} | set(fn.get("def_units") or [])
        ms = marker_state(markers, va, method)
        unit = bool(funits & decl_units)
        sig = common.sig_score(dinfo.get("sigs"), fn)
        ok = (va == truth) if truth is not None else None
        return {"va": va, "marker": ms, "unit": unit,
                "sig07": sig >= 0.7, "sig_full": sig >= 0.999,
                "ok": ok}

    # --- benchmark FUN_ items ---
    bench_rows = []
    n_fun = 0
    for line in open(os.path.join(common.TYPEDB, "decl_methods.jsonl")):
        r = json.loads(line)
        if not (r["matched"] and len(r["def_vas"]) == 1):
            continue
        if not common.FUN_VA_RE.match(r["method"] or ""):
            continue
        n_fun += 1
        row = va_row(r["identity"], r["method"], r["def_vas"][0])
        if row:
            bench_rows.append(row)
    print("benchmark FUN items:", n_fun, "with va candidate:",
          len(bench_rows))
    res = {"benchmark_fun_items": n_fun,
           "benchmark_with_va_cand": len(bench_rows)}
    for key in ("marker", "unit", "sig07", "sig_full"):
        res[f"bench_by_{key}"] = cond_stats(
            [(str(r[key]), r["ok"]) for r in bench_rows])
    res["bench_by_marker_x_unit"] = cond_stats(
        [(f"{r['marker']}|unit={r['unit']}", r["ok"])
         for r in bench_rows])
    res["bench_by_marker_x_sig07"] = cond_stats(
        [(f"{r['marker']}|sig07={r['sig07']}", r["ok"])
         for r in bench_rows])

    # --- real no-candidate FUN_ population (sample) ---
    rng = random.Random(20261211)
    pool = []
    for line in open(os.path.join(common.TYPEDB, "decl_methods.jsonl")):
        r = json.loads(line)
        if r["matched"]:
            continue
        if not common.FUN_VA_RE.match(r["method"] or ""):
            continue
        if corpus.fn_by_name.get(r["method"]):
            continue
        pool.append(r)
    print("real no-cand FUN decls:", len(pool))
    sample = rng.sample(pool, min(3000, len(pool)))
    srows = []
    for r in sample:
        row = va_row(r["identity"], r["method"], None)
        if row:
            srows.append(row)
    res["real_fun_nocand_total"] = len(pool)
    res["real_sample"] = len(sample)
    res["real_sample_with_va_cand"] = len(srows)
    for key in ("marker", "unit", "sig07", "sig_full"):
        cnt = Counter(str(r[key]) for r in srows)
        res[f"real_by_{key}"] = dict(cnt)
    cnt = Counter(f"{r['marker']}|unit={r['unit']}" for r in srows)
    res["real_by_marker_x_unit"] = dict(cnt)
    cnt = Counter(f"{r['marker']}|sig07={r['sig07']}" for r in srows)
    res["real_by_marker_x_sig07"] = dict(cnt)

    with open(os.path.join(HERE, "bench_marker_results.json"), "w") as f:
        json.dump(res, f, indent=1, ensure_ascii=False)
    print(json.dumps(res, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
