#!/usr/bin/env python3
"""Candidate-generation coverage benchmark on the 13,544 ground-truth
pairs (same set/split as ../correspond/bench.py).

For each item (identity I, method M, true def VA):
  * per-route candidate sets (name / va / vtab / cg with filter
    variants), call-graph route computed leave-one-out (the true def
    is removed from I's known-def set before adjacency is gathered);
  * recall: is the true def in the set?  plus set-size stats.

The headline condition is the *fragmented simulation*: routes
va+vtab+cg WITHOUT the name route -- the situation of the 696,382
real declarations that have no same-name candidate.

Outputs: bench_cand_results.json, bench_cand_items.jsonl (per-item
route sets, reused by the scoring benchmark).
"""
import json
import os
import sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import candgen
import common

HERE = os.path.dirname(os.path.abspath(__file__))


def pct(x):
    return round(100.0 * x, 2)


def stats(sets_truth):
    """sets_truth: list of (cand_set, truth_va)."""
    n = len(sets_truth)
    if not n:
        return {"n": 0}
    hit = sum(1 for s, t in sets_truth if t in s)
    sizes = sorted(len(s) for s, _ in sets_truth)
    return {"n": n, "recall": hit / n, "hit": hit,
            "size_mean": sum(sizes) / n,
            "size_median": sizes[n // 2],
            "size_p90": sizes[int(n * 0.9)],
            "size_max": sizes[-1],
            "empty": sum(1 for s in sizes if s == 0)}


def main():
    limit = int(sys.argv[1]) if len(sys.argv) > 1 else None
    corpus = common.Corpus().load()
    cg = candgen.CandGen(corpus)
    items = []
    for line in open(os.path.join(common.TYPEDB, "decl_methods.jsonl")):
        r = json.loads(line)
        if r["matched"] and len(r["def_vas"]) == 1:
            items.append(r)
    if limit:
        items = items[:limit]
    print("benchmark items:", len(items), flush=True)

    routes = ["name", "va", "vtab", "cg", "cg_adj2", "cg_sig",
              "cg_sig07", "cg_adj2_sig"]
    per = {r: [] for r in routes}          # (set, truth)
    unions = {"va+vtab": [], "va+vtab+cg_sig": [],
              "va+vtab+cg": [], "all": []}
    strata = defaultdict(lambda: {r: [] for r in routes + list(unions)})
    out = open(os.path.join(HERE, "bench_cand_items.jsonl"), "w")
    for i, r in enumerate(items):
        ident, method, truth = r["identity"], r["method"], r["def_vas"][0]
        dinfo = corpus.decl_info.get((ident, method), {})
        sigs = dinfo.get("sigs")
        is_fun = bool(common.FUN_VA_RE.match(method or ""))
        is_virt = bool(dinfo.get("virtual"))

        s_name = candgen.route_name(corpus, method)
        s_va = candgen.route_va(corpus, method)
        s_vtab = candgen.route_vtab(corpus, ident)
        pool = cg.cg_pool(ident, loo_va=truth)
        s_cg = set(pool)
        s_cg2 = {va for va, c in pool.items() if c >= 2}
        def sigf(vas, lo):
            return {va for va in vas
                    if common.sig_score(sigs, corpus.functions[va]) >= lo}
        s_cgs = sigf(s_cg, 0.05)
        s_cgs07 = sigf(s_cg, 0.7)
        s_cg2s = sigf(s_cg2, 0.05)
        sets = {"name": s_name, "va": s_va, "vtab": s_vtab, "cg": s_cg,
                "cg_adj2": s_cg2, "cg_sig": s_cgs, "cg_sig07": s_cgs07,
                "cg_adj2_sig": s_cg2s}
        usets = {"va+vtab": s_va | s_vtab,
                 "va+vtab+cg_sig": s_va | s_vtab | s_cgs,
                 "va+vtab+cg": s_va | s_vtab | s_cg,
                 "all": s_name | s_va | s_vtab | s_cg}
        for k, s in sets.items():
            per[k].append((s, truth))
        for k, s in usets.items():
            unions[k].append((s, truth))
        for sname, cond in (("fun", is_fun), ("nonfun", not is_fun),
                            ("virtual", is_virt),
                            ("nonvirtual", not is_virt)):
            if cond:
                for k, s in sets.items():
                    strata[sname][k].append((s, truth))
                for k, s in usets.items():
                    strata[sname][k].append((s, truth))
        import hashlib
        h = int(hashlib.md5(ident.encode()).hexdigest(), 16)
        rec = {"identity": ident, "owner_name": r["owner_name"],
               "method": method, "def_va": truth,
               "split": "dev" if h % 2 == 0 else "test",
               "routes": {k: sorted(s) for k, s in sets.items()
                          if k in ("name", "va", "vtab", "cg_sig")},
               "union_ext": sorted(usets["va+vtab+cg_sig"]),
               "union_all": sorted(s_name | s_va | s_vtab | s_cgs)}
        out.write(json.dumps(rec) + "\n")
        if (i + 1) % 2000 == 0:
            print(" ", i + 1, "items", flush=True)
    out.close()

    res = {"routes": {k: stats(v) for k, v in per.items()},
           "unions": {k: stats(v) for k, v in unions.items()},
           "strata": {sn: {k: stats(v) for k, v in d.items()}
                      for sn, d in strata.items()}}
    with open(os.path.join(HERE, "bench_cand_results.json"), "w") as f:
        json.dump(res, f, indent=1, ensure_ascii=False)
    print(json.dumps(res, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
