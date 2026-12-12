#!/usr/bin/env python3
"""Dump canon-text hits for each row of a sample file, for hand
validation.  One section per row: header + up to N hit lines
(path:line: text, truncated).  Uses rg with word boundaries.
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CANON = os.path.expanduser("~/workspace/openfallout3/f3_decomp")
MAXHITS = 25


def main(path):
    rows = [json.loads(l) for l in open(path)]
    for i, r in enumerate(rows):
        name = r["method"]
        print(f"=== [{i}] {r['class']}/{r.get('subtype')} "
              f"owner={r['owner_name']} method={name} "
              f"identity={r['identity']}")
        if name.startswith("FUN_"):
            va = name[4:].lower()
            print(f"    (FUN_ va={va})")
        p = subprocess.run(
            ["rg", "-n", "-w", "--max-count", str(MAXHITS), "-e",
             name, os.path.join(CANON, "src"),
             os.path.join(CANON, "include")],
            capture_output=True, text=True)
        hits = [l for l in p.stdout.splitlines() if l.strip()]
        print(f"    hits={len(hits)}"
              f"{' (capped)' if len(hits) >= MAXHITS else ''}")
        for h in hits[:MAXHITS]:
            print("    " + h[:210])


if __name__ == "__main__":
    main(sys.argv[1])
