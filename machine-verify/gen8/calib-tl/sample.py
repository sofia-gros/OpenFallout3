#!/usr/bin/env python3
"""Stratified sample of the 1,315 gen8 products for calibration.

Strata: kind x return class (from module signatures). Allocation is
proportional to stratum size with a floor of 3 (or the whole stratum
when smaller); ctor/dtor strata are taken in full (17 products) as
rare kinds. Fixed seed for reproducibility. The population estimate in
the report re-weights by stratum shares, so the ctor/dtor oversample
does not bias the headline number.
"""
import collections
import json
import os
import random

HERE = os.path.dirname(os.path.abspath(__file__))
TARGET = 384
SEED = 20261210

feats = [json.loads(l) for l in open(os.path.join(HERE, "features.jsonl"))]
strata = collections.defaultdict(list)
for r in feats:
    strata[(r["kind"], r["ret_class"])].append(r)

pop = len(feats)
alloc = {}
for k, v in strata.items():
    if k[0] in ("ctor", "dtor"):
        alloc[k] = len(v)
    else:
        alloc[k] = max(3, round(TARGET * len(v) / pop))
        alloc[k] = min(alloc[k], len(v))
# trim or top up to TARGET on the largest strata
diff = TARGET - sum(alloc.values())
keys = sorted(strata, key=lambda k: -len(strata[k]))
i = 0
while diff != 0 and keys:
    k = keys[i % len(keys)]
    if diff > 0 and alloc[k] < len(strata[k]):
        alloc[k] += 1
        diff -= 1
    elif diff < 0 and alloc[k] > 3 and k[0] not in ("ctor", "dtor"):
        alloc[k] -= 1
        diff += 1
    i += 1
    if i > 10000:
        break

rng = random.Random(SEED)
sample = []
for k in sorted(strata):
    rows = sorted(strata[k], key=lambda r: r["va"])
    picked = rng.sample(rows, alloc[k]) if alloc[k] < len(rows) else list(rows)
    for r in picked:
        r = dict(r)
        r["stratum"] = "%s/%s" % k
        r["stratum_pop"] = len(rows)
        sample.append(r)

sample.sort(key=lambda r: r["va"])
with open(os.path.join(HERE, "sample.json"), "w") as f:
    json.dump({"seed": SEED, "target": TARGET, "pop": pop,
               "alloc": {"%s/%s" % k: v for k, v in sorted(alloc.items())},
               "rows": sample}, f, ensure_ascii=False, indent=1)
print("sample:", len(sample))
print("alloc:", {"%s/%s" % k: v for k, v in sorted(alloc.items())})
print("sample units:", len(set(r["def_unit"] for r in sample)))
print("sample synth:", sum(1 for r in sample if r["synth"]))
