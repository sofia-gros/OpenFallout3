#!/usr/bin/env python3
"""Benchmark: decl<->def correspondence scoring.

Ground truth: decl_methods.jsonl records with matched=true and
exactly one def VA (13,544 pairs; the pairs the name+identity join
already determined).  Identities are split dev/test by hash so
weights/thresholds tuned on dev are reported on unseen identities.

Caveat (also in the report): the ground-truth pairs are the stratum
where owner naming did *not* fragment, i.e. the easy stratum.
MASKED mode (owner name/identity features zeroed) simulates the
fragmented population; candidate-count stratification separates
trivial items (a single def carries the method name) from the real
discrimination problem (>=2 candidates).

Outputs: bench_features.jsonl (per item x candidate features),
bench_results.json (all metrics).
"""
import hashlib
import json
import os
import sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common

HERE = os.path.dirname(os.path.abspath(__file__))

GROUPS = {
    "sig": ["sig", "static_match"],
    "unit_va": ["unit_match", "va_same_block", "va_near"],
    "cg": ["cg_caller_ov", "cg_callee_ov", "cg_direct",
           "cg_called_by_known", "cg_calls_known"],
    "vtab": ["vtab", "vtab_cand", "vtab_other"],
    "nameva": ["nameva_eq", "nameva_near"],
    "owner": ["owner_identity", "owner_candidate", "owner_name_eq"],
}
WEIGHTS = {
    "sig": 2.0, "static_match": 0.3,
    "unit_match": 1.0, "va_same_block": 0.8, "va_near": 0.7,
    "cg_caller_ov": 0.5, "cg_callee_ov": 0.5, "cg_direct": 1.2,
    "cg_called_by_known": 1.0, "cg_calls_known": 1.0,
    "vtab": 3.0, "vtab_cand": 1.5, "vtab_other": -2.0,
    "nameva_eq": 4.0, "nameva_near": 0.5,
    "owner_identity": 5.0, "owner_candidate": 1.5, "owner_name_eq": 1.0,
}
CAPS = {"cg_caller_ov": 3.0, "cg_callee_ov": 3.0}


def score(feat, groups, weights=WEIGHTS):
    s = 0.0
    for g in groups:
        for k in GROUPS[g]:
            v = feat.get(k, 0.0)
            if k in CAPS:
                v = min(v, CAPS[k])
            s += weights[k] * v
    return s


def split_of(identity):
    h = hashlib.md5(identity.encode()).hexdigest()
    return "dev" if int(h, 16) % 2 == 0 else "test"


def evaluate(items, groups, theta=None, delta=None, weights=WEIGHTS):
    """items: [{identity, method, def_va, cands: [(va, feat)]}]"""
    n = len(items)
    top1 = 0
    det = det_ok = 0
    strata = defaultdict(lambda: {"n": 0, "top1": 0, "det": 0, "det_ok": 0})
    for it in items:
        scored = sorted(((score(f, groups, weights), va)
                         for va, f in it["cands"]), reverse=True)
        st = strata["cand1" if len(scored) == 1 else "cand2+"]
        st["n"] += 1
        if scored and scored[0][1] == it["def_va"]:
            top1 += 1
            st["top1"] += 1
        if theta is not None and scored:
            best = scored[0][0]
            second = scored[1][0] if len(scored) > 1 else float("-inf")
            if best >= theta and best - second >= delta:
                det += 1
                st["det"] += 1
                if scored[0][1] == it["def_va"]:
                    det_ok += 1
                    st["det_ok"] += 1
    out = {"n": n, "top1_acc": top1 / n if n else 0.0}
    if theta is not None:
        out.update({"determined_rate": det / n if n else 0.0,
                    "precision_when_determined": det_ok / det if det else None,
                    "recall_correct": det_ok / n if n else 0.0})
    out["strata"] = {k: dict(v) for k, v in strata.items()}
    return out


def tune_threshold(items, groups, weights=WEIGHTS, max_err=0.01):
    """Grid-search (theta, delta) on dev: maximise determined-correct
    subject to error rate among determined <= max_err."""
    best = None
    thetas = [0.5 * i for i in range(0, 25)]
    deltas = [0.0, 0.5, 1.0, 1.5, 2.0, 3.0]
    for th in thetas:
        for dl in deltas:
            r = evaluate(items, groups, th, dl, weights)
            det = r["determined_rate"] * r["n"]
            err = 1.0 - (r["precision_when_determined"] or 1.0)
            if det > 0 and err <= max_err:
                ok = r["recall_correct"] * r["n"]
                if best is None or ok > best[0]:
                    best = (ok, th, dl, r)
    return best


def main():
    corpus = common.Corpus().load()
    items = []
    for line in open(os.path.join(common.TYPEDB, "decl_methods.jsonl")):
        r = json.loads(line)
        if r["matched"] and len(r["def_vas"]) == 1:
            items.append(r)
    print("benchmark items:", len(items))

    feat_path = os.path.join(HERE, "bench_features.jsonl")
    built = []
    with open(feat_path, "w") as out:
        for r in items:
            cands = []
            for va in corpus.fn_by_name.get(r["method"], []):
                f = common.features(corpus, r["identity"], r["method"], va)
                cands.append((va, f))
            rec = {"identity": r["identity"], "owner_name": r["owner_name"],
                   "method": r["method"], "def_va": r["def_vas"][0],
                   "split": split_of(r["identity"]),
                   "cands": [[va, f] for va, f in cands]}
            built.append(rec)
            out.write(json.dumps(rec) + "\n")
    print("features written:", feat_path)

    dev = [b for b in built if b["split"] == "dev"]
    test = [b for b in built if b["split"] == "test"]
    print("dev", len(dev), "test", len(test))

    results = {}
    # unique-name rule (no evidence at all): determined iff 1 candidate
    for name, subset in (("dev", dev), ("test", test)):
        n1 = sum(1 for b in subset if len(b["cands"]) == 1)
        ok1 = sum(1 for b in subset
                  if len(b["cands"]) == 1 and b["cands"][0][0] == b["def_va"])
        results[f"unique_name_rule_{name}"] = {
            "n": len(subset), "determined_rate": n1 / len(subset),
            "precision_when_determined": ok1 / n1 if n1 else None}

    ablation = [
        ("sig", ["sig"]),
        ("sig+unit_va", ["sig", "unit_va"]),
        ("sig+unit_va+cg", ["sig", "unit_va", "cg"]),
        ("sig+unit_va+cg+vtab", ["sig", "unit_va", "cg", "vtab"]),
        ("nonowner_all", ["sig", "unit_va", "cg", "vtab", "nameva"]),
        ("full_with_owner", ["sig", "unit_va", "cg", "vtab", "nameva",
                             "owner"]),
    ]
    singles = [("only_" + g, [g]) for g in
               ("sig", "unit_va", "cg", "vtab", "nameva", "owner")]
    for name, groups in singles + ablation:
        results[name + "_test_top1"] = evaluate(test, groups)
    # tuned determination for the two headline configs
    for name, groups in (("nonowner_all", ablation[4][1]),
                         ("full_with_owner", ablation[5][1])):
        tuned = tune_threshold(dev, groups)
        if tuned:
            ok, th, dl, dev_r = tuned
            results[name + "_tuned"] = {
                "theta": th, "delta": dl, "dev": dev_r,
                "test": evaluate(test, groups, th, dl)}
    with open(os.path.join(HERE, "bench_results.json"), "w") as f:
        json.dump(results, f, indent=1, ensure_ascii=False)
    print(json.dumps(results, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
