#!/usr/bin/env python3
"""Layer2 benchmark: can layout fingerprints determine struct identity?

Ground truth channel (independent of layout): body-method identity.
Two laid definitions of the same name are labelled
  SAME  - they share >=1 body-method key (name, ret, params) whose
          method name is specific (appears as a body method under
          <=3 distinct struct names globally);
  DIFF  - both have >=1 body method, share none, and their sizes
          differ or their (field-name, type) sets are disjoint;
  UNKNOWN otherwise (excluded).

Classifier channel (layout only): typedb sig equality, or delta
concentration over shared (field-name, type) fields (the generator's
own soft-arbitration statistic, tightened): predict SAME when the
top offset delta covers >=3 shared fields (or all shared fields when
fewer) with 0 anomalies, or sig is equal. Otherwise predict NOT-SAME
(abstain/different are merged: the resolver only acts on SAME).

The safety number is precision of SAME predictions against the DIFF
labels; the utility number is recall against the SAME labels.
"""
import collections
import itertools
import json
import os
import random

HERE = os.path.dirname(os.path.abspath(__file__))
random.seed(20261211)


def method_keys(rec, body_only=True):
    out = set()
    for mname, ret, params, body in rec["methods"]:
        if body_only and not body:
            continue
        out.add((mname, ret, tuple(params)))
    return out


def main():
    defs = [json.loads(l) for l in open(os.path.join(
        HERE, "defs_compact.jsonl"))]
    by_name = collections.defaultdict(list)
    for d in defs:
        by_name[d["name"]].append(d)

    # method-name specificity across struct names
    name_of_method = collections.defaultdict(set)
    for d in defs:
        for k in method_keys(d):
            name_of_method[k[0]].add(d["name"])
    specific = {m for m, ns in name_of_method.items() if len(ns) <= 3}

    pairs = []  # (label, rec_a, rec_b)
    for name, ds in by_name.items():
        if len(ds) < 2 or len(ds) > 60:
            continue
        for a, b in itertools.combinations(ds, 2):
            ka, kb = method_keys(a), method_keys(b)
            shared = {k for k in ka & kb if k[0] in specific}
            fa = {(f[0], f[2]) for f in a["fields"]}
            fb = {(f[0], f[2]) for f in b["fields"]}
            if shared:
                pairs.append(("SAME", a, b))
            elif ka and kb and (a["size"] != b["size"] or not (fa & fb)):
                pairs.append(("DIFF", a, b))
    print("labelled pairs: SAME=%d DIFF=%d" % (
        sum(1 for p in pairs if p[0] == "SAME"),
        sum(1 for p in pairs if p[0] == "DIFF")))

    def predict_same(a, b):
        if a["sig"] is not None and a["sig"] == b["sig"]:
            return True
        oa = {(f[0], f[2]): f[1] for f in a["fields"]}
        ob = {(f[0], f[2]): f[1] for f in b["fields"]}
        shared = set(oa) & set(ob)
        if not shared:
            return False
        deltas = collections.Counter(oa[k] - ob[k] for k in shared)
        d0, c0 = deltas.most_common(1)[0]
        anomalies = len(shared) - c0
        if anomalies:
            return False
        if c0 >= 3:
            return True
        # few shared fields: require identical placement and size
        return d0 == 0 and a["size"] == b["size"] and c0 == len(shared)

    stats = collections.Counter()
    examples = {"false_same": [], "missed_same": []}
    for label, a, b in pairs:
        pred = predict_same(a, b)
        if label == "SAME" and pred:
            stats["same_hit"] += 1
        elif label == "SAME":
            stats["same_miss"] += 1
            if len(examples["missed_same"]) < 10:
                examples["missed_same"].append(
                    [a["name"], a["unit"], b["unit"]])
        elif label == "DIFF" and pred:
            stats["diff_false_same"] += 1
            if len(examples["false_same"]) < 10:
                examples["false_same"].append(
                    [a["name"], a["unit"], b["unit"]])
        else:
            stats["diff_ok"] += 1
    res = {"labelled": {"SAME": sum(1 for p in pairs if p[0] == "SAME"),
                        "DIFF": sum(1 for p in pairs if p[0] == "DIFF")},
           "stats": dict(stats), "examples": examples}
    nsame = res["labelled"]["SAME"]
    ndiff = res["labelled"]["DIFF"]
    if nsame:
        res["recall_same"] = stats["same_hit"] / nsame
    det = stats["same_hit"] + stats["diff_false_same"]
    if det:
        res["precision_same"] = stats["same_hit"] / det
    with open(os.path.join(HERE, "bench_results.json"), "w") as f:
        json.dump(res, f, indent=1, ensure_ascii=False)
    print(json.dumps({k: res[k] for k in
                      ("labelled", "stats", "recall_same",
                       "precision_same") if k in res}, indent=1))


if __name__ == "__main__":
    main()
