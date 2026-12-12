#!/usr/bin/env python3
"""Call-graph wiring diff: canon graph vs skeleton-declared graph.

Canon graph = union of source-extracted edges and binary-derived (Ghidra)
edges, both restricted to the decomp census (data/canon_edges_union.tsv).
Skeleton graph = the edges packed into the generated skeleton
(data/canon_edges.tsv, emitted as call_edges.bin).
Also verifies slot coverage against the census and spine coverage against
data/entry_sequence.tsv.
Outputs data/wiring_diff_summary.txt and data/unwired_edges.tsv.
"""
import csv, collections, os, re

BASE = "/home/hatch/workspace/openfallout3/machine-verify/wiring"

def load_edges(path):
    edges = {}
    with open(path) as fh:
        for row in csv.DictReader(fh, delimiter='\t'):
            edges[(row['caller'], row['callee'])] = row['via']
    return edges

canon = load_edges(f"{BASE}/data/canon_edges_union.tsv")
skel = load_edges(f"{BASE}/data/canon_edges.tsv")
unwired = {e: v for e, v in canon.items() if e not in skel}
extra = {e: v for e, v in skel.items() if e not in canon}

with open(f"{BASE}/data/unwired_edges.tsv", 'w', newline='') as fh:
    w = csv.writer(fh, delimiter='\t')
    w.writerow(['caller', 'callee', 'via'])
    for (a, b), v in sorted(unwired.items()):
        w.writerow([a, b, v])

# slot coverage: count generated slot functions
slot_count = 0
slot_re = re.compile(r'pub fn slot_([0-9a-f]{8})\(')
for root, _dirs, files in os.walk(f"{BASE}/skeleton/src"):
    for f in files:
        if f.endswith('.rs'):
            slot_count += len(slot_re.findall(open(os.path.join(root, f)).read()))
census = sum(1 for _ in open(f"{BASE}/data/canon_functions.tsv")) - 1

# spine coverage
seq_vas = set()
with open(f"{BASE}/data/entry_sequence.tsv") as fh:
    for row in csv.DictReader(fh, delimiter='\t'):
        if row['callee_va']:
            seq_vas.add(row['callee_va'])
wiring_rs = open(f"{BASE}/skeleton/src/wiring.rs").read()
spine_vas = set(re.findall(r'0x([0-9a-f]{8})', wiring_rs))

lines = [
    f"canon edges (union): {len(canon)}",
    f"skeleton declared edges: {len(skel)}",
    f"unwired (in canon, not declared): {len(unwired)}",
    f"extra (declared, not in canon): {len(extra)}",
    f"unwired callers: {len({a for a, _ in unwired})}",
    f"slots generated: {slot_count} / census functions: {census}",
    f"entry-sequence distinct resolved callees: {len(seq_vas)}",
    f"entry-sequence callees present in spine tables: {len(seq_vas & spine_vas)}",
]
open(f"{BASE}/data/wiring_diff_summary.txt", 'w').write("\n".join(lines) + "\n")
print("\n".join(lines))
