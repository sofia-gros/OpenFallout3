#!/usr/bin/env python3
"""Build the calibration dataset from the official ledger chunks (read-only).

Outputs dataset.tsv with one row per ledger entry:
va, verdict, canon_file, canon_symbol, port_location, canon_trace, port_trace, difference, chunk
"""
import glob
import os
import csv
import sys

CHUNK_DIR = os.path.expanduser("~/workspace/openfallout3/audit/chunks")
OUT = os.path.expanduser("~/workspace/openfallout3/machine-verify/dataset.tsv")

rows = []
for path in sorted(glob.glob(os.path.join(CHUNK_DIR, "ledger-*.tsv"))):
    chunk = os.path.basename(path)
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            line = line.rstrip("\n")
            if not line or line.startswith("va\t"):
                continue
            parts = line.split("\t")
            if len(parts) < 8:
                parts += [""] * (8 - len(parts))
            va, sym, cfile, ploc, verdict, ctrace, ptrace, diff = parts[:8]
            rows.append({
                "va": va, "verdict": verdict, "canon_file": cfile,
                "canon_symbol": sym, "port_location": ploc,
                "canon_trace": ctrace, "port_trace": ptrace,
                "difference": diff, "chunk": chunk,
            })

with open(OUT, "w", encoding="utf-8", newline="") as f:
    w = csv.DictWriter(f, fieldnames=["va", "verdict", "canon_file", "canon_symbol",
                                      "port_location", "canon_trace", "port_trace",
                                      "difference", "chunk"], delimiter="\t")
    w.writeheader()
    w.writerows(rows)

from collections import Counter
c = Counter(r["verdict"] for r in rows)
print(f"total rows: {len(rows)}")
for k, v in c.most_common():
    print(f"  {k!r}: {v}")
print(f"wrote {OUT}")
