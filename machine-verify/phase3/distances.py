#!/usr/bin/env python3
"""Continuous-distance view of the v2 signals.

The binary v2 verdicts saturate: on structured PASS rows they already
fire (see mutants.tsv control rates), so a single-site mutation rarely
flips a verdict.  This script measures the underlying distances

  d_paths  Jaccard distance of canon/rust path-signature sets (C1a)
  d_atoms  multiset distance of condition-atom fingerprints (C1c)
  d_ops    multiset distance of expression operator bags (C3op)

on (a) the calibration population (PASS vs MISMATCH separation) and
(b) M1/M2 mutants vs their controls (paired distance response).
Multiset distance: 1 - sum(min)/sum(max) over the union of keys.
"""
import csv
import os
import sys
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import common as C  # noqa: E402
import expr as X  # noqa: E402
import mutants as M  # noqa: E402


def mdist(a, b):
    keys = set(a) | set(b)
    if not keys:
        return None
    lo = sum(min(a.get(k, 0), b.get(k, 0)) for k in keys)
    hi = sum(max(a.get(k, 0), b.get(k, 0)) for k in keys)
    return 1.0 - (lo / hi if hi else 1.0)


def distances(trace, rust_text):
    ct, cinfo = C.parse_canon_tree(trace)
    rt, _ = C.parse_rust_tree(rust_text)
    single = cinfo["n_sig"] <= 1
    cfp = C.control_fingerprint(ct, want_paths=single)
    rfp = C.control_fingerprint(rt, want_paths=single)
    out = {}
    if single and cfp["paths"] is not None and rfp["paths"] is not None:
        cs = set(cfp["paths"])
        rs = set(rfp["paths"])
        out["d_paths"] = 1.0 - len(cs & rs) / len(cs | rs) \
            if (cs | rs) else 0.0
    else:
        out["d_paths"] = None
    out["d_atoms"] = mdist(cfp["atoms"], rfp["atoms"])
    ce = [t for t in X.canon_exprs(ct) if X.tree_features(t)[3] >= 1]
    re_ = [t for t in X.rust_exprs(rt) if X.tree_features(t)[3] >= 1]
    if ce and re_:
        def bag(ts):
            ops = Counter()
            for t in ts:
                ops.update(X.tree_features(t)[0])
            return ops
        out["d_ops"] = mdist(bag(ce), bag(re_))
    else:
        out["d_ops"] = None
    return out


def pct(vals, q):
    if not vals:
        return float("nan")
    s = sorted(vals)
    return s[min(len(s) - 1, int(q * len(s)))]


def separation(name, dp, dm):
    if not dp or not dm:
        print(f"{name}: insufficient data")
        return
    tau = pct(dp, 0.9)
    det = sum(1 for v in dm if v > tau) / len(dm)
    med_p, med_m = pct(dp, 0.5), pct(dm, 0.5)
    print(f"{name}: PASS n={len(dp)} median {med_p:.2f} p90 {tau:.2f} | "
          f"MISMATCH n={len(dm)} median {med_m:.2f} | "
          f"detection at PASS-p90 threshold: {det:.0%}")


def main():
    pop = C.load_population()
    rows = []
    for va in sorted(pop):
        ent = pop[va]
        d = distances(ent["trace"], ent["rust_text"])
        d.update({"va": va, "op": "CAL",
                  "ground_truth": ent["ground_truth"]})
        rows.append(d)
    for name in ("d_paths", "d_atoms", "d_ops"):
        dp = [r[name] for r in rows
              if r["ground_truth"] == "PASS" and r[name] is not None]
        dm = [r[name] for r in rows
              if r["ground_truth"] == "MISMATCH" and r[name] is not None]
        separation(name, dp, dm)
    # paired mutant response
    base = {va: e for va, e in pop.items()
            if e["ground_truth"] == "PASS"}
    mut_rows = []
    for va in sorted(base):
        ent = base[va]
        tree, info = C.parse_canon_tree(ent["trace"])
        ser = C.serialize_canon_tree(tree, info["sigs"])
        d_ctrl = distances(ser, ent["rust_text"])
        for op, fn, ctrl_trace in (
                ("M1", M.mut_term_delete, ent["trace"]),
                ("M2", M.mut_nesting_move, ser)):
            if op == "M1":
                mt, _site = fn(ent["trace"])
                dc = distances(ent["trace"], ent["rust_text"])
            else:
                mt, _site = fn(ent["trace"])
                dc = d_ctrl
            if not mt:
                continue
            d_mut = distances(mt, ent["rust_text"])
            rec = {"va": va, "op": op}
            for name in ("d_paths", "d_atoms", "d_ops"):
                rec[name + "_ctrl"] = dc[name]
                rec[name + "_mut"] = d_mut[name]
            mut_rows.append(rec)
    for op in ("M1", "M2"):
        sub = [r for r in mut_rows if r["op"] == op]
        print(f"== {op} paired distance response (n rows={len(sub)}) ==")
        for name in ("d_paths", "d_atoms", "d_ops"):
            pairs = [(r[name + "_ctrl"], r[name + "_mut"]) for r in sub
                     if r[name + "_ctrl"] is not None
                     and r[name + "_mut"] is not None]
            if not pairs:
                print(f"  {name}: no applicable pairs")
                continue
            up = sum(1 for a, b in pairs if b > a + 1e-9)
            same = sum(1 for a, b in pairs if abs(b - a) <= 1e-9)
            mean_d = sum(b - a for a, b in pairs) / len(pairs)
            print(f"  {name}: applicable {len(pairs)}, distance "
                  f"increases {up} ({up / len(pairs):.0%}), unchanged "
                  f"{same}, mean delta {mean_d:+.3f}")
    with open(os.path.join(HERE, "distances.tsv"), "w", encoding="utf-8",
              newline="") as f:
        w = csv.DictWriter(f, fieldnames=["va", "op", "ground_truth",
                                          "d_paths", "d_atoms", "d_ops"],
                           delimiter="\t", extrasaction="ignore")
        w.writeheader()
        w.writerows(rows)
    with open(os.path.join(HERE, "mutant_distances.tsv"), "w",
              encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, fieldnames=["va", "op", "d_paths_ctrl",
                                          "d_paths_mut", "d_atoms_ctrl",
                                          "d_atoms_mut", "d_ops_ctrl",
                                          "d_ops_mut"],
                           delimiter="\t", extrasaction="ignore")
        w.writeheader()
        w.writerows(mut_rows)


if __name__ == "__main__":
    main()
