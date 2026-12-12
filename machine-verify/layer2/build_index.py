#!/usr/bin/env python3
"""Build the layer2 fingerprint index from typedb defs_parsed.jsonl.

Outputs:
  defs_compact.jsonl - one line per laid struct definition:
    {name, unit, sig, size, align, vt, fields:[[fname, off, typerepr],...],
     methods:[[mname, ret, [params], body], ...]}
  clusters.json - {name: {"skeletons": {skeleton_str: n_defs},
                          "sigs": {sig_str: n_defs}}}
  skeleton = (size, align, sorted (fname, offset) pairs) - type-free
  layout skeleton; sig = typedb's own layout signature string.
"""
import json
import os
import collections

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/typedb/defs_parsed.jsonl")


def main():
    by_name = collections.defaultdict(
        lambda: {"skeletons": collections.Counter(),
                 "sigs": collections.Counter()})
    n = 0
    with open(os.path.join(HERE, "defs_compact.jsonl"), "w") as out:
        for line in open(SRC):
            d = json.loads(line)
            if d.get("status") != "laid" or not d.get("layout"):
                continue
            lay = d["layout"]
            fields = [[f[0], f[1], repr(f[2])] for f in lay["fields"]]
            methods = []
            for mname, variants in (d.get("methods") or {}).items():
                for v in variants:
                    methods.append([mname, v.get("ret"),
                                    v.get("params") or [],
                                    bool(v.get("body"))])
            rec = {"name": d["name"], "unit": d["unit"],
                   "sig": d.get("sig"), "size": lay["size"],
                   "align": lay["align"],
                   "vt": bool(lay.get("has_vtable")),
                   "fields": fields, "methods": methods}
            out.write(json.dumps(rec) + "\n")
            skel = repr((lay["size"], lay["align"], tuple(sorted(
                (f[0], f[1]) for f in lay["fields"]))))
            by_name[d["name"]]["skeletons"][skel] += 1
            by_name[d["name"]]["sigs"][d.get("sig")] += 1
            n += 1
    clusters = {name: {"skeletons": dict(v["skeletons"]),
                       "sigs": dict(v["sigs"])}
                for name, v in by_name.items()}
    with open(os.path.join(HERE, "clusters.json"), "w") as f:
        json.dump(clusters, f)
    print("laid defs:", n, "names:", len(clusters))


if __name__ == "__main__":
    main()
