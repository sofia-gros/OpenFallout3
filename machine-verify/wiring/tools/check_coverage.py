#!/usr/bin/env python3
"""Implementation-coverage checker (rebuilt wiring checker).

The old checker (tools/check_wiring.py) diffed the canon call graph against
the skeleton's *declared* graph and reported 32,925 "unwired" edges. The
follow-up analysis (UNWIRED-ANALYSIS.md) showed that count measured a
declaration-graph artifact, not missing wiring: 99.8% of those edges need
no wiring work. This checker therefore measures what F actually needs:

  For every canon call edge (union graph, 216,370 edges), are the
  implementations at BOTH ends present in the port?

Presence source (stated, replaceable): a VA counts as implemented when
data/insertion_report.tsv carries a judged (ledger PASS) implementation
for it in the main tree (821 VAs; extraction by tools/extract_insertions.py).
A second, looser presence set (the 985 annotated VAs incl. non-PASS) is not
recoverable from the saved reports, so only the strict set is used and the
result is a lower bound on coverage.

For the previously-"unwired" 32,925 edges the per-edge class from
analysis/edge_classes2.tsv is joined in, and for V-SLOT edges the vtable
backing is checked against analysis/vtables.json restricted to vtables
already present in the main tree (analysis/main_tree_vtables_hit.json).

Outputs (auto/):
  coverage_summary.txt  headline counts
  edge_coverage.tsv     per-edge: caller, callee, via, class, state
"""
import csv, json, collections, os

BASE = "/home/hatch/workspace/openfallout3/machine-verify/wiring"
OUT = f"{BASE}/auto"

def load_edges(path):
    edges = {}
    with open(path) as fh:
        for row in csv.DictReader(fh, delimiter="\t"):
            edges[(row["caller"], row["callee"])] = row["via"]
    return edges

def main():
    canon = load_edges(f"{BASE}/data/canon_edges_union.tsv")
    declared = load_edges(f"{BASE}/data/canon_edges.tsv")

    impl = set()
    with open(f"{BASE}/data/insertion_report.tsv") as fh:
        for row in csv.DictReader(fh, delimiter="\t"):
            impl.add(row["va"])

    classes = {}
    with open(f"{BASE}/analysis/edge_classes2.tsv") as fh:
        for row in csv.DictReader(fh, delimiter="\t"):
            classes[(row["caller"], row["callee"])] = row["class"]

    vtables = json.load(open(f"{BASE}/analysis/vtables.json"))
    main_vts = {("%08x" % v) if isinstance(v, int) else v.replace("0x", "").zfill(8)
                for v in json.load(open(f"{BASE}/analysis/main_tree_vtables_hit.json"))}
    # (vtable, slot target) pairs whose vtable is present in the main tree
    vt_backed = set()
    for vt in vtables:
        va = vt["va"].replace("0x", "").zfill(8)
        if va in main_vts:
            for tgt in vt["slots"]:
                vt_backed.add(tgt.replace("0x", "").zfill(8))

    states = collections.Counter()
    by_via = collections.defaultdict(collections.Counter)
    by_class = collections.defaultdict(collections.Counter)
    vslot = collections.Counter()
    rows = []
    for (a, b), via in sorted(canon.items()):
        ia, ib = a in impl, b in impl
        state = ("BOTH" if ia and ib else
                 "CALLER_ONLY" if ia else
                 "CALLEE_ONLY" if ib else "NEITHER")
        states[state] += 1
        by_via[via][state] += 1
        cls = classes.get((a, b), "DECLARED" if (a, b) in declared else "UNION_ONLY")
        by_class[cls][state] += 1
        if cls == "V-SLOT":
            vslot["edges"] += 1
            if ib: vslot["callee_implemented"] += 1
            if b in vt_backed: vslot["vtable_present_in_main"] += 1
            if ib and b in vt_backed: vslot["fully_backed"] += 1
        rows.append((a, b, via, cls, state))

    os.makedirs(OUT, exist_ok=True)
    with open(f"{OUT}/edge_coverage.tsv", "w", newline="") as fh:
        w = csv.writer(fh, delimiter="\t")
        w.writerow(["caller", "callee", "via", "class", "state"])
        w.writerows(rows)

    lines = []
    lines.append(f"canon edges (union graph): {len(canon)}")
    lines.append(f"implemented VAs (strict presence, judged main-tree impls): {len(impl)}")
    lines.append("")
    lines.append("edge coverage by implementation state:")
    for s in ("BOTH", "CALLER_ONLY", "CALLEE_ONLY", "NEITHER"):
        lines.append(f"  {s}: {states[s]}")
    lines.append("")
    lines.append("by edge origin (via):")
    for via in sorted(by_via):
        c = by_via[via]
        lines.append(f"  {via}: total {sum(c.values())}, BOTH {c['BOTH']}, "
                     f"CALLER_ONLY {c['CALLER_ONLY']}, CALLEE_ONLY {c['CALLEE_ONLY']}, "
                     f"NEITHER {c['NEITHER']}")
    lines.append("")
    lines.append("by edge class (DECLARED = in skeleton declared graph; rest = the")
    lines.append("32,925 previously-'unwired' edges classified by UNWIRED-ANALYSIS):")
    for cls in sorted(by_class):
        c = by_class[cls]
        lines.append(f"  {cls}: total {sum(c.values())}, BOTH {c['BOTH']}, "
                     f"CALLER_ONLY {c['CALLER_ONLY']}, CALLEE_ONLY {c['CALLEE_ONLY']}, "
                     f"NEITHER {c['NEITHER']}")
    lines.append("")
    lines.append("V-SLOT edges (virtual, slot determined):")
    for k in ("edges", "callee_implemented", "vtable_present_in_main", "fully_backed"):
        lines.append(f"  {k}: {vslot[k]}")
    open(f"{OUT}/coverage_summary.txt", "w").write("\n".join(lines) + "\n")
    print("\n".join(lines))

if __name__ == "__main__":
    main()
