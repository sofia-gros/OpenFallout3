#!/usr/bin/env python3
"""Apply the correspondence scorer to the real unmatched population
(decl_methods.jsonl records the name+identity join left unmatched:
748,862 declarations) and emit typedb write-back records.

Determination is layered and conservative; every channel used was
precision-measured on the benchmark (bench2_results.json):
  lr            LR(masked features) prob >= 0.98 and margin >= 0.3
  vtab          unique candidate inside the identity's own
                (determined) vtable, LR prob >= 0.5
                [benchmark unique-mark precision 1.000, n=134]
  nameva+corrob unique candidate at the FUN_-embedded VA, plus
                unit or signature corroboration, LR prob >= 0.5
                [nameva alone is only 0.44 precise in contested sets,
                hence the corroboration requirement]
  owner_cand    unique candidate whose unresolved owner-identity
                candidate set contains the declaration's identity,
                plus call-graph or unit corroboration

Confidence follows the typedb convention: machine inference is
never labelled determined; records carry confidence "推定"
(inferred) with a grade and the numeric score, so typedb can
re-threshold on import.

Output: correspond_out.jsonl (determined records only),
apply_summary.json (population counts).
"""
import json
import os
import sys
from collections import Counter, defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common
import bench2

HERE = os.path.dirname(os.path.abspath(__file__))
MAX_CANDS = 300


def cg_any(f):
    return (f["cg_direct"] > 0 or f["cg_called_by_known"] > 0
            or f["cg_calls_known"] > 0 or f["cg_caller_ov"] > 0
            or f["cg_callee_ov"] > 0)


def main():
    corpus = common.Corpus().load()
    # train LR (masked feature set) on the full benchmark
    bench_items = bench2.load()
    X, y, _ = bench2.design(bench_items, bench2.NONOWNER)
    w, mu, sd = bench2.fit_lr(X, y)

    decls = [json.loads(l) for l in
             open(os.path.join(common.TYPEDB, "decl_methods.jsonl"))]
    unmatched = [d for d in decls if not d["matched"]]
    print("decls", len(decls), "unmatched", len(unmatched))

    summary = Counter()
    by_channel = Counter()
    out = open(os.path.join(HERE, "correspond_out.jsonl"), "w")
    for d in unmatched:
        identity, method = d["identity"], d["method"]
        cand_vas = corpus.fn_by_name.get(method, [])
        if not cand_vas:
            summary["cand0_no_def"] += 1
            continue
        if len(cand_vas) > MAX_CANDS:
            summary["skipped_huge_candidate_set"] += 1
            continue
        summary["cand1" if len(cand_vas) == 1 else "cand2+"] += 1
        feats = {}
        for va in cand_vas:
            feats[va] = common.features(corpus, identity, method, va)
        Xc, _, _ = bench2.design(
            [{"cands": [[va, feats[va]] for va in cand_vas],
              "def_va": None}], bench2.NONOWNER)
        probs = bench2.predict(w, mu, sd, Xc)
        prob = {va: float(p) for va, p in zip(cand_vas, probs)}
        order = sorted(cand_vas, key=lambda v: -prob[v])
        best = order[0]
        margin = prob[best] - (prob[order[1]] if len(order) > 1 else 0.0)

        def unique_mark(key):
            marked = [v for v in cand_vas if feats[v][key] > 0]
            return marked[0] if len(marked) == 1 else None

        channel = None
        chosen = None
        if prob[best] >= 0.98 and margin >= 0.3:
            channel, chosen = "lr", best
        else:
            v = unique_mark("vtab")
            if v and prob[v] >= 0.5:
                channel, chosen = "vtab", v
            else:
                v = unique_mark("nameva_eq")
                if (v and prob[v] >= 0.5
                        and (feats[v]["unit_match"] > 0
                             or feats[v]["sig"] >= 0.7)):
                    channel, chosen = "nameva+corrob", v
                else:
                    v = unique_mark("owner_candidate")
                    if v and (cg_any(feats[v])
                              or feats[v]["unit_match"] > 0):
                        channel, chosen = "owner_cand+corrob", v
        if chosen is None:
            summary["undetermined"] += 1
            continue
        by_channel[channel] += 1
        summary["determined"] += 1
        f = feats[chosen]
        ev = {k: (round(v, 3) if isinstance(v, float) else v)
              for k, v in f.items() if v}
        rec = {"identity": identity, "owner_name": d["owner_name"],
               "method": method, "def_va": chosen,
               "score": round(prob[chosen], 4), "margin": round(margin, 4),
               "confidence": "推定",
               "grade": "high" if (channel in ("lr", "vtab")
                                   and prob[chosen] >= 0.995) else "medium",
               "channel": channel, "evidence": ev,
               "source": "correspond-proto-v1"}
        out.write(json.dumps(rec, ensure_ascii=False) + "\n")
    out.close()
    result = {"unmatched_total": len(unmatched),
              "summary": dict(summary), "by_channel": dict(by_channel)}
    with open(os.path.join(HERE, "apply_summary.json"), "w") as fh:
        json.dump(result, fh, indent=1, ensure_ascii=False)
    print(json.dumps(result, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
