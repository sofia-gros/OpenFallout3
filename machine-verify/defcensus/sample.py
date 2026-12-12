#!/usr/bin/env python3
"""Deterministic stratified samples from work/classified.jsonl for
hand validation.  Same sampling discipline as correspond2 (fixed
stride over a stable sort, no RNG) so the samples are reproducible.
"""
import json
import os
import sys
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
WORK = os.path.join(HERE, "work")

SIZES = {"absent": 120, "confirmed": 60, "generated": 40,
         "external": 60, "unresolved": 40}


def main():
    rows = defaultdict(list)
    for line in open(os.path.join(WORK, "classified.jsonl")):
        r = json.loads(line)
        rows[r["class"]].append(r)
    for cls, want in SIZES.items():
        pool = sorted(rows.get(cls, []),
                      key=lambda r: (r["identity"], r["method"]))
        if len(pool) <= want:
            sample = pool
        else:
            step = len(pool) / want
            sample = [pool[int(i * step)] for i in range(want)]
        path = os.path.join(WORK, f"sample_{cls}.jsonl")
        with open(path, "w") as f:
            for r in sample:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
        print(cls, "pool", len(pool), "sample", len(sample),
              "->", path)


if __name__ == "__main__":
    main()
