#!/usr/bin/env python3
"""Second-stage benchmark analysis on bench_features.jsonl:

1. Per-channel reliability: for each single decisive channel
   (exactly one candidate carries the signal), how often is that
   candidate the true definition?  This is the precision the
   write-back confidence labels rest on.
2. Logistic regression (numpy, L2) fitted on dev identities,
   evaluated on test identities, in MASKED (no owner features) and
   FULL variants.  Determination = predicted prob >= theta and
   margin over runner-up >= delta, tuned on dev.
"""
import json
import os
import sys
from collections import defaultdict

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))

FEATS = ["sig", "static_match", "unit_match", "va_same_block", "va_near",
         "cg_caller_ov", "cg_callee_ov", "cg_direct", "cg_called_by_known",
         "cg_calls_known", "vtab", "vtab_cand", "vtab_other",
         "nameva_eq", "nameva_near",
         "owner_identity", "owner_candidate", "owner_name_eq"]
NONOWNER = FEATS[:15]


def load():
    items = []
    for line in open(os.path.join(HERE, "bench_features.jsonl")):
        items.append(json.loads(line))
    return items


def channel_stats(items):
    channels = {
        "nameva_eq": lambda f: f["nameva_eq"] > 0,
        "vtab": lambda f: f["vtab"] > 0,
        "owner_candidate": lambda f: f["owner_candidate"] > 0,
        "owner_name_eq": lambda f: f["owner_name_eq"] > 0,
        "cg_any": lambda f: (f["cg_direct"] > 0 or f["cg_called_by_known"] > 0
                             or f["cg_calls_known"] > 0
                             or f["cg_caller_ov"] > 0 or f["cg_callee_ov"] > 0),
        "unit_match": lambda f: f["unit_match"] > 0,
        "sig_full": lambda f: f["sig"] >= 0.999,
    }
    out = {}
    for name, pred in channels.items():
        for stratum, subset in (("all", items),
                                ("cand2+", [i for i in items
                                            if len(i["cands"]) >= 2])):
            hits = ok = 0
            for it in subset:
                marked = [va for va, f in it["cands"] if pred(f)]
                if len(marked) == 1:
                    hits += 1
                    if marked[0] == it["def_va"]:
                        ok += 1
            out[f"{name}|{stratum}"] = {
                "unique_marked": hits,
                "correct": ok,
                "precision": (ok / hits) if hits else None,
                "coverage_of_stratum": hits / len(subset) if subset else 0.0}
    return out


def design(items, feats):
    X, y, groups = [], [], []
    for idx, it in enumerate(items):
        for va, f in it["cands"]:
            X.append([min(f[k], 3.0) if k.startswith("cg_") else f[k]
                      for k in feats])
            y.append(1.0 if va == it["def_va"] else 0.0)
            groups.append(idx)
    return np.array(X), np.array(y), groups


def fit_lr(X, y, l2=1.0, iters=300, lr=0.3):
    mu, sd = X.mean(0), X.std(0) + 1e-9
    Xn = (X - mu) / sd
    Xn = np.hstack([Xn, np.ones((len(Xn), 1))])
    w = np.zeros(Xn.shape[1])
    for _ in range(iters):
        z = Xn @ w
        p = 1.0 / (1.0 + np.exp(-z))
        g = Xn.T @ (p - y) / len(y) + l2 * np.r_[w[:-1], 0.0] / len(y)
        w -= lr * g
    return w, mu, sd


def predict(w, mu, sd, X):
    Xn = (X - mu) / sd
    Xn = np.hstack([Xn, np.ones((len(Xn), 1))])
    return 1.0 / (1.0 + np.exp(-(Xn @ w)))


def eval_lr(items, feats, w, mu, sd, theta=None, delta=None):
    X, y, groups = design(items, feats)
    p = predict(w, mu, sd, X)
    by_item = defaultdict(list)
    for prob, idx in zip(p, groups):
        by_item[idx].append(prob)
    n = len(items)
    top1 = det = det_ok = 0
    c2 = {"n": 0, "top1": 0, "det": 0, "det_ok": 0}
    for idx, it in enumerate(items):
        probs = by_item[idx]
        order = np.argsort([-q for q in probs])
        best_va = it["cands"][int(order[0])][0]
        is2 = len(it["cands"]) >= 2
        if is2:
            c2["n"] += 1
        if best_va == it["def_va"]:
            top1 += 1
            if is2:
                c2["top1"] += 1
        if theta is not None:
            best = probs[int(order[0])]
            second = probs[int(order[1])] if len(order) > 1 else 0.0
            if best >= theta and best - second >= delta:
                det += 1
                if is2:
                    c2["det"] += 1
                if best_va == it["def_va"]:
                    det_ok += 1
                    if is2:
                        c2["det_ok"] += 1
    out = {"n": n, "top1_acc": top1 / n, "cand2+": c2}
    if theta is not None:
        out.update({"determined_rate": det / n,
                    "precision_when_determined": det_ok / det if det else None,
                    "recall_correct": det_ok / n})
    return out


def tune(items, feats, w, mu, sd, max_err=0.005):
    best = None
    for th in (0.5, 0.7, 0.8, 0.9, 0.95, 0.98, 0.99):
        for dl in (0.0, 0.1, 0.2, 0.3, 0.5):
            r = eval_lr(items, feats, w, mu, sd, th, dl)
            det = r["determined_rate"] * r["n"]
            err = 1.0 - (r["precision_when_determined"] or 1.0)
            if det > 0 and err <= max_err:
                ok = r["recall_correct"] * r["n"]
                if best is None or ok > best[0]:
                    best = (ok, th, dl, r)
    return best


def main():
    items = load()
    dev = [i for i in items if i["split"] == "dev"]
    test = [i for i in items if i["split"] == "test"]
    results = {"channels": channel_stats(items)}
    for name, feats in (("lr_masked", NONOWNER), ("lr_full", FEATS)):
        Xd, yd, _ = design(dev, feats)
        w, mu, sd = fit_lr(Xd, yd)
        entry = {"weights": {k: float(v) for k, v in zip(feats, w[:-1])},
                 "test_top1": eval_lr(test, feats, w, mu, sd)}
        tuned = tune(dev, feats, w, mu, sd)
        if tuned:
            ok, th, dl, dev_r = tuned
            entry["tuned"] = {"theta": th, "delta": dl, "dev": dev_r,
                              "test": eval_lr(test, feats, w, mu, sd, th, dl)}
        results[name] = entry
    with open(os.path.join(HERE, "bench2_results.json"), "w") as f:
        json.dump(results, f, indent=1, ensure_ascii=False)
    print(json.dumps(results, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
