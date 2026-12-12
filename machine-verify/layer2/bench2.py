#!/usr/bin/env python3
"""Tiered evaluation: which evidence combinations determine identity
at >=99% precision on the bench.py ground truth (body-method channel)?

Tiers (layout compatibility is required by all):
  base  layout delta rule only (bench.py's classifier)
  sig   typedb sig exactly equal
  meth  + >=1 shared method key (name, ret, params), any body flag
  methb + >=1 shared method key with body=True on both sides
  skel  + both views' skeletons land in one typedb cluster for the
        name and that skeleton is the name's only skeleton matching
        either view (cluster uniqueness)
  near  + field (name,type,offset) sets differ in <=1 entry and
        sizes are equal
"""
import collections
import itertools
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def method_keys(rec, body_only=False):
    out = set()
    for mname, ret, params, body in rec["methods"]:
        if body_only and not body:
            continue
        out.add((mname, ret, tuple(params)))
    return out


def skeleton(rec):
    return repr((rec["size"], rec["align"], tuple(sorted(
        (f[0], f[1]) for f in rec["fields"]))))


def layout_compat(a, b):
    if a["sig"] is not None and a["sig"] == b["sig"]:
        return True
    oa = {(f[0], f[2]): f[1] for f in a["fields"]}
    ob = {(f[0], f[2]): f[1] for f in b["fields"]}
    shared = set(oa) & set(ob)
    if not shared:
        return False
    deltas = collections.Counter(oa[k] - ob[k] for k in shared)
    d0, c0 = deltas.most_common(1)[0]
    if len(shared) - c0:
        return False
    return c0 >= 3 or (d0 == 0 and a["size"] == b["size"])


def main():
    defs = [json.loads(l) for l in open(os.path.join(
        HERE, "defs_compact.jsonl"))]
    clusters = json.load(open(os.path.join(HERE, "clusters.json")))
    by_name = collections.defaultdict(list)
    for d in defs:
        by_name[d["name"]].append(d)
    name_of_method = collections.defaultdict(set)
    for d in defs:
        for k in method_keys(d, body_only=True):
            name_of_method[k[0]].add(d["name"])
    specific = {m for m, ns in name_of_method.items() if len(ns) <= 3}

    pairs = []
    for name, ds in by_name.items():
        if len(ds) < 2 or len(ds) > 60:
            continue
        for a, b in itertools.combinations(ds, 2):
            ka = method_keys(a, body_only=True)
            kb = method_keys(b, body_only=True)
            shared = {k for k in ka & kb if k[0] in specific}
            fa = {(f[0], f[2]) for f in a["fields"]}
            fb = {(f[0], f[2]) for f in b["fields"]}
            if shared:
                pairs.append(("SAME", a, b))
            elif ka and kb and (a["size"] != b["size"] or not (fa & fb)):
                pairs.append(("DIFF", a, b))

    tiers = ["base", "sig", "meth", "methb", "skel", "near",
             "meth_or_skel", "meth_and_skel"]
    st = {t: collections.Counter() for t in tiers}

    def verdicts(a, b):
        lc = layout_compat(a, b)
        out = {"base": lc}
        out["sig"] = a["sig"] is not None and a["sig"] == b["sig"]
        ma, mb = method_keys(a), method_keys(b)
        out["meth"] = lc and bool(ma & mb)
        out["methb"] = lc and bool(method_keys(a, True)
                                   & method_keys(b, True))
        sa, sb = skeleton(a), skeleton(b)
        sk = clusters.get(a["name"], {}).get("skeletons", {})
        out["skel"] = (lc and sa == sb and sk.get(sa, 0) >= 2)
        fa = {(f[0], f[2], f[1]) for f in a["fields"]}
        fb = {(f[0], f[2], f[1]) for f in b["fields"]}
        out["near"] = (lc and a["size"] == b["size"]
                       and len(fa ^ fb) <= 2)
        out["meth_or_skel"] = out["meth"] or out["skel"]
        out["meth_and_skel"] = out["meth"] and out["skel"]
        return out

    for label, a, b in pairs:
        v = verdicts(a, b)
        for t in tiers:
            if v[t]:
                st[t]["hit" if label == "SAME" else "false"] += 1
            elif label == "SAME":
                st[t]["miss"] += 1
    res = {}
    nsame = sum(1 for p in pairs if p[0] == "SAME")
    for t in tiers:
        h, f = st[t]["hit"], st[t]["false"]
        res[t] = {"determined": h + f,
                  "precision": (h / (h + f)) if h + f else None,
                  "recall": h / nsame if nsame else None}
    print(json.dumps(res, indent=1))
    with open(os.path.join(HERE, "bench2_results.json"), "w") as fh:
        json.dump(res, fh, indent=1)


if __name__ == "__main__":
    main()
