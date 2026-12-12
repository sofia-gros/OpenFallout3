#!/usr/bin/env python3
"""Scoring benchmark on extended candidate sets.

Reads bench_cand_items.jsonl (per-item candidate sets from the
extended routes), computes the v1 feature set for every candidate,
and evaluates the MASKED logistic-regression scorer under two
conditions:

  EXT   candidates = va + vtab + cg(sig-filtered)   -- the fragmented
        simulation: no name route, matching the 696,382 real
        declarations that have no same-name candidate.
  ALL   candidates = name + va + vtab + cg(sig)     -- regression
        check against v1 (name-only: test det 98.1%, precision 100%).

Thresholds are tuned on dev identities only (dev error <= 0.5%),
reported on test identities.  Also measured: per-route singleton
precision and the precision of LR determinations attributed to the
route(s) that proposed the chosen candidate.

Outputs: bench_ext_features.jsonl, bench_score_results.json.
"""
import json
import os
import sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                "..", "correspond"))
import bench2
import candgen
import common

HERE = os.path.dirname(os.path.abspath(__file__))


def route_map(rec):
    m = {}
    for route, vas in rec["routes"].items():
        for va in vas:
            m.setdefault(va, set()).add(route)
    return m


def main():
    corpus = common.Corpus().load()
    recs = [json.loads(l) for l in
            open(os.path.join(HERE, "bench_cand_items.jsonl"))]
    print("items:", len(recs), flush=True)
    out = open(os.path.join(HERE, "bench_ext_features.jsonl"), "w")
    items = {"EXT": [], "ALL": []}
    for i, rec in enumerate(recs):
        ident, method = rec["identity"], rec["method"]
        rmap = route_map(rec)
        feat = {}
        for va in rec["union_all"]:
            feat[va] = common.features(corpus, ident, method, va)
        for cond, key in (("EXT", "union_ext"), ("ALL", "union_all")):
            items[cond].append({
                "identity": ident, "method": method,
                "def_va": rec["def_va"], "split": rec["split"],
                "cands": [[va, feat[va]] for va in rec[key]],
                "routes": {va: sorted(rmap.get(va, ()))
                           for va in rec[key]}})
        rec2 = dict(rec)
        rec2["feats"] = feat
        out.write(json.dumps(rec2) + "\n")
        if (i + 1) % 2000 == 0:
            print(" ", i + 1, flush=True)
    out.close()

    results = {}
    for cond in ("EXT", "ALL"):
        its_all = items[cond]
        its = [x for x in its_all if x["cands"]]
        dev = [x for x in its if x["split"] == "dev"]
        test = [x for x in its if x["split"] == "test"]
        Xd, yd, _ = bench2.design(dev, bench2.NONOWNER)
        w, mu, sd = bench2.fit_lr(Xd, yd)
        entry = {"n_items": len(its_all),
                 "n_with_candidates": len(its),
                 "n_empty": len(its_all) - len(its),
                 "weights": {k: float(v) for k, v in
                             zip(bench2.NONOWNER, w[:-1])},
                 "test_top1": bench2.eval_lr(test, bench2.NONOWNER,
                                             w, mu, sd)}
        tuned = bench2.tune(dev, bench2.NONOWNER, w, mu, sd)
        if tuned:
            ok, th, dl, dev_r = tuned
            entry["tuned"] = {"theta": th, "delta": dl, "dev": dev_r,
                              "test": bench2.eval_lr(
                                  test, bench2.NONOWNER, w, mu, sd,
                                  th, dl)}
            # route-attributed precision of determinations on test
            Xt, _, groups = bench2.design(test, bench2.NONOWNER)
            probs = bench2.predict(w, mu, sd, Xt)
            by_item = defaultdict(list)
            for p, gi in zip(probs, groups):
                by_item[gi].append(p)
            attr = defaultdict(lambda: {"det": 0, "ok": 0})
            for idx, it in enumerate(test):
                ps = by_item[idx]
                if not ps:
                    continue
                order = sorted(range(len(ps)), key=lambda j: -ps[j])
                best = ps[order[0]]
                second = ps[order[1]] if len(order) > 1 else 0.0
                if best >= th and best - second >= dl:
                    va = it["cands"][order[0]][0]
                    key = "+".join(it["routes"].get(va, ())) or "none"
                    attr[key]["det"] += 1
                    if va == it["def_va"]:
                        attr[key]["ok"] += 1
            entry["determination_by_route"] = {
                k: {"det": v["det"], "ok": v["ok"],
                    "precision": v["ok"] / v["det"] if v["det"] else None}
                for k, v in sorted(attr.items())}
        results[cond] = entry

    # per-route singleton precision (deterministic-channel view)
    sing = {}
    for route in ("va", "vtab", "cg_sig", "name"):
        for stratum, subset in (
                ("all", recs),
                ("name_empty", [r for r in recs if not r["routes"].get(
                    "name")]),
                ("test", [r for r in recs if r["split"] == "test"])):
            n = ok = 0
            for r in subset:
                s = r["routes"].get(route) or []
                if len(s) == 1:
                    n += 1
                    if s[0] == r["def_va"]:
                        ok += 1
            sing[f"{route}|{stratum}"] = {
                "singleton_items": n, "correct": ok,
                "precision": ok / n if n else None}
    results["singleton_precision"] = sing

    with open(os.path.join(HERE, "bench_score_results.json"), "w") as f:
        json.dump(results, f, indent=1, ensure_ascii=False)
    print(json.dumps(results, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
