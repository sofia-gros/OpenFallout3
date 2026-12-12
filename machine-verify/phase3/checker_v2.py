#!/usr/bin/env python3
"""Static checker v2 prototype.

Same inputs and population as checker v1 (ledger canon_trace x located
Rust fn, 269 rows) so unions with engine v1 + checker v1 are exact.

Signals:
  C1a  CFG path signatures differ (guard clauses / nested if normalized)
  C1b  control-event (kind, depth) sequence differs after normalization
  C1c  condition atom multiset differs in a distinctive atom
  C2a  conversion-chain multiset differs (explicit casts, width classes)
  C2b  conversion-chain sequence differs (same multiset, other order)
  C3a  aligned arithmetic expression trees differ
  C3op operator multiset over all arithmetic expressions differs
  C3num distinctive numeric leaves over all expressions differ
  C4   side-effect leaf sequence (asn/call/ret) differs
"""
import csv
import difflib
import os
import sys
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import common as C  # noqa: E402
import expr as X  # noqa: E402
import engine  # noqa: E402


def seq_ratio(a, b):
    return difflib.SequenceMatcher(None, a, b).ratio()


def check_row(trace, rust_text):
    """Returns dict of sub-signals (1/0, -1 = not applicable) + features."""
    rec = {}
    ct, cinfo = C.parse_canon_tree(trace)
    rt, _ = C.parse_rust_tree(rust_text)
    cfp = C.control_fingerprint(ct, want_paths=cinfo["n_sig"] <= 1)
    rfp = C.control_fingerprint(rt, want_paths=cinfo["n_sig"] <= 1)
    rec["n_sig"] = cinfo["n_sig"]
    rec["ctrl_c"] = len(cfp["ctrl_seq"])
    rec["ctrl_r"] = len(rfp["ctrl_seq"])
    multi = cinfo["n_sig"] > 1
    # ---- C1
    if multi:
        rec["C1a"] = rec["C1b"] = rec["C1c"] = -1
    else:
        cp, rp = cfp["paths"], rfp["paths"]
        if cp is None or rp is None:
            rec["C1a"] = -1
        else:
            has_dec = any(d for d, _ in cp) or any(d for d, _ in rp)
            rec["C1a"] = int(has_dec and cp != rp)
        cs = [f"{k}{d}" for k, d in cfp["ctrl_seq"]]
        rs = [f"{k}{d}" for k, d in rfp["ctrl_seq"]]
        if not cs and not rs:
            rec["C1b"] = 0
        elif bool(cs) != bool(rs):
            rec["C1b"] = int(max(len(cs), len(rs)) >= 2)
        else:
            rec["C1b"] = int(seq_ratio(cs, rs) < 0.8)
        diff_atoms = (cfp["atoms"] - rfp["atoms"]) + \
            (rfp["atoms"] - cfp["atoms"])
        rec["C1c"] = int(any(C.atom_distinctive(a) for a in diff_atoms))
        rec["atom_diff"] = sum(diff_atoms.values())
    # ---- C2
    cc = X.canon_conversions(trace)
    rc = X.rust_conversions(rust_text)
    rec["chain_c"] = len(cc)
    rec["chain_r"] = len(rc)
    if cc and rc:
        rec["C2a"] = int(Counter(cc) != Counter(rc))
        rec["C2b"] = int(cc != rc and Counter(cc) == Counter(rc))
    else:
        rec["C2a"] = rec["C2b"] = -1
    # C2f: float-class set used in conversions (f32/f64 only). The
    # PC=24-sensitive part of the chain; integer casts are idiom-bound.
    cf = {c for c in cc if c in ("f32", "f64")}
    rf = {c for c in rc if c in ("f32", "f64")}
    if cf:
        rec["C2f"] = int(cf != rf)
    else:
        rec["C2f"] = -1
    # ---- C3
    ce = [t for t in X.canon_exprs(ct) if X.tree_features(t)[3] >= 1]
    re_ = [t for t in X.rust_exprs(rt) if X.tree_features(t)[3] >= 1]
    rec["expr_c"] = len(ce)
    rec["expr_r"] = len(re_)
    if ce and re_:
        if len(ce) == len(re_):
            rec["C3a"] = int(any(a != b for a, b in zip(ce, re_)))
        else:
            rec["C3a"] = -1
        cops = Counter()
        cnums = Counter()
        for t in ce:
            o, n, _, _ = X.tree_features(t)
            cops += o
            cnums += n
        rops = Counter()
        rnums = Counter()
        for t in re_:
            o, n, _, _ = X.tree_features(t)
            rops += o
            rnums += n
        rec["C3op"] = int(cops != rops)
        ndiff = (cnums - rnums) + (rnums - cnums)
        rec["C3num"] = int(any(k not in engine.NOISE_CONSTS
                               for k in ndiff))
    else:
        rec["C3a"] = rec["C3op"] = rec["C3num"] = -1
    rec["C3cnt"] = int(bool(ce) and bool(re_) and
                       abs(len(ce) - len(re_)) >= 2)
    # ---- C4
    cl = [k for k in cfp["leaves"] if k in ("asn", "call", "ret")]
    rl = [k for k in rfp["leaves"] if k in ("asn", "call", "ret")]
    rec["se_c"] = len(cl)
    rec["se_r"] = len(rl)
    if min(len(cl), len(rl)) >= 5:
        rec["C4"] = int(seq_ratio(cl, rl) < 0.8)
    else:
        rec["C4"] = -1
    return rec


SUBS = ("C1a", "C1b", "C1c", "C2a", "C2b", "C2f", "C3a", "C3op", "C3num",
        "C3cnt", "C4")
COMPOSITES = {
    "C1": ("C1a", "C1b", "C1c"),
    "C2": ("C2a", "C2b"),
    "C3": ("C3a", "C3op", "C3num", "C3cnt"),
    "C4": ("C4",),
}


def any_of(rec, names):
    vals = [rec.get(n, -1) for n in names]
    return int(any(v == 1 for v in vals))


def load_seam():
    import locate
    seam = {}
    for fn_ in ("results.tsv", "results_extra.tsv"):
        for r in csv.DictReader(open(os.path.join(C.MV, fn_),
                                     encoding="utf-8"), delimiter="\t"):
            seam[locate.norm_va(r["va"])] = r.get("seam", "0")
    return seam


def main():
    pop = C.load_population()
    v1 = C.load_v1_results()
    seam = load_seam()
    print(f"population: {len(pop)} rows; v1 results: {len(v1)} rows")
    out = []
    for va in sorted(pop):
        ent = pop[va]
        rec = check_row(ent["trace"], ent["rust_text"])
        rec["va"] = va
        rec["ground_truth"] = ent["ground_truth"]
        rec["engine"] = ent["engine"]
        rec["v1_any"] = int(v1.get(va, {}).get("ANY", 0))
        rec["seam"] = seam.get(va, "0")
        for name, subs in COMPOSITES.items():
            rec[name] = any_of(rec, subs)
        # C1g: C1 gated off on seam-style rows (structure lives in callees)
        rec["C1g"] = int(rec["C1"] == 1 and rec["seam"] != "1")
        rec["V2"] = int(rec["C1"] == 1 or rec["C3"] == 1)
        rec["V2_all"] = any_of(rec, SUBS)
        rec["union_e_v1"] = int(ent["engine"] == "MISMATCH" or
                                rec["v1_any"] == 1)
        rec["union_all"] = int(rec["union_e_v1"] or rec["V2"] == 1)
        rec["union_all_g"] = int(rec["union_e_v1"] or rec["C1g"] == 1
                                 or rec["C3"] == 1)
        out.append(rec)
    fields = ["va", "ground_truth", "engine", "v1_any", "seam"] + \
        list(SUBS) + list(COMPOSITES) + ["C1g", "V2", "V2_all",
                            "union_e_v1", "union_all", "union_all_g",
                            "n_sig", "ctrl_c", "ctrl_r", "atom_diff",
                            "chain_c", "chain_r", "expr_c", "expr_r",
                            "se_c", "se_r"]
    with open(os.path.join(HERE, "checker_v2_results.tsv"), "w",
              encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, fieldnames=fields, delimiter="\t",
                           extrasaction="ignore")
        w.writeheader()
        w.writerows(out)

    mm = [r for r in out if r["ground_truth"] == "MISMATCH"]
    ps = [r for r in out if r["ground_truth"] == "PASS"]
    print(f"truth: MISMATCH {len(mm)}, PASS {len(ps)}")

    def stat(name, key):
        det = sum(1 for r in mm if r[key] == 1)
        fa = sum(1 for r in ps if r[key] == 1)
        app = sum(1 for r in out if r[key] != -1)
        print(f"{name:10s} applicable {app:3d}  detect {det:3d}/{len(mm)} "
              f"({det / len(mm):.0%})  false-alarm {fa:3d}/{len(ps)} "
              f"({fa / len(ps):.0%})")

    print("--- sub-signals ---")
    for s in SUBS:
        stat(s, s)
    print("--- composites ---")
    for s in COMPOSITES:
        stat(s, s)
    stat("V2 ANY", "V2")
    print("--- unions ---")
    eng = sum(1 for r in mm if r["engine"] == "MISMATCH")
    print(f"engine v1 alone: {eng}/{len(mm)} ({eng / len(mm):.0%}), "
          f"false {sum(1 for r in ps if r['engine'] == 'MISMATCH')}/{len(ps)}")
    for name, key in (("engine+v1", "union_e_v1"),
                      ("engine+v1+v2(C1|C3)", "union_all"),
                      ("engine+v1+v2(seam-gated)", "union_all_g")):
        det = sum(1 for r in mm if r[key] == 1)
        fa = sum(1 for r in ps if r[key] == 1)
        print(f"{name:26s} detect {det}/{len(mm)} ({det / len(mm):.0%})  "
              f"false-alarm {fa}/{len(ps)} ({fa / len(ps):.0%})  "
              f"precision {det / (det + fa):.0%}")
    inc = [r["va"] for r in mm if r["V2"] == 1 and not r["union_e_v1"]]
    print(f"v2-only new detections: {len(inc)}: {','.join(inc[:20])}")
    inc_fa = [r["va"] for r in ps if r["V2"] == 1 and not r["union_e_v1"]]
    print(f"v2-only new false alarms: {len(inc_fa)}: {','.join(inc_fa[:20])}")


if __name__ == "__main__":
    main()
