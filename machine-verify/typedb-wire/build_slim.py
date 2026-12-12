#!/usr/bin/env python3
"""Build the slim consumer index for the typedb wiring layer.

Reads typedb/types.jsonl + names.jsonl + functions.jsonl (read-only)
and writes, next to the snapshot's gen.py:
  typedb_slim.jsonl    one line per name: {name, status,
                       identities: [{id, confidence, layout, units,
                       cluster_units}]}
  typedb_slim.idx.json name -> byte offset into typedb_slim.jsonl
  typedb_fns.json      function VA -> census name (for resolve_call)

The full types.jsonl is 225 MB (it carries every identity's method
table); the wiring layer needs layouts and identity metadata only.
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
TYPEDB = os.path.join(HERE, "..", "typedb")
OUT = os.path.join(HERE, "host")


def main():
    idents = {}
    with open(os.path.join(TYPEDB, "types.jsonl")) as f:
        for line in f:
            r = json.loads(line)
            idents[r["id"]] = {
                "id": r["id"],
                "confidence": r.get("confidence"),
                "layout": r.get("layout"),
                "units": r.get("units") or [],
                "cluster_units": r.get("cluster_units"),
            }
    print("identities loaded:", len(idents), flush=True)
    idx = {}
    n_names = 0
    with open(os.path.join(OUT, "typedb_slim.jsonl"), "w") as out:
        with open(os.path.join(TYPEDB, "names.jsonl")) as f:
            for line in f:
                r = json.loads(line)
                rec = {
                    "name": r["name"],
                    "status": r.get("status"),
                    "identities": [idents[i] for i in
                                   (r.get("identity_ids") or [])
                                   if i in idents],
                }
                idx[r["name"]] = out.tell()
                out.write(json.dumps(rec, ensure_ascii=False) + "\n")
                n_names += 1
    with open(os.path.join(OUT, "typedb_slim.idx.json"), "w") as f:
        json.dump(idx, f)
    print("names written:", n_names, flush=True)
    fns = {}
    with open(os.path.join(TYPEDB, "functions.jsonl")) as f:
        for line in f:
            r = json.loads(line)
            if r.get("name"):
                fns[r["va"]] = r["name"]
    with open(os.path.join(OUT, "typedb_fns.json"), "w") as f:
        json.dump(fns, f)
    print("functions written:", len(fns), flush=True)


if __name__ == "__main__":
    main()
