#!/usr/bin/env python3
"""Analysis for the index-v2 full-population run: pilot-vs-fullpop
comparison on the same adjudicated truth rows, neighbourhood strata,
candidate-size distribution on the calibration subset, and the G2
(port_location) group composition.  Reads only the TSV/JSON artefacts
of both runs.  Prints tables used verbatim in INDEX-V2-FULLPOP-REPORT.md.
"""
import csv
import json
import os
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))


def load_tsv(name):
    with open(os.path.join(HERE, name), encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def pct(a, b):
    return f"{a}/{b} ({100.0 * a / b:.1f}%)" if b else f"{a}/0 (-)"


def main():
    fp = {r["va"]: r for r in load_tsv("index_v2_fullpop_results.tsv")}
    p1 = {r["va"]: r for r in load_tsv("index_v2_results.tsv")}
    fsum = json.load(open(os.path.join(
        HERE, "index_v2_fullpop_summary.json"), encoding="utf-8"))
    psum = json.load(open(os.path.join(
        HERE, "index_v2_summary.json"), encoding="utf-8"))

    truth = {va: r for va, r in fp.items() if r["truth_kind"]}
    tk = {va: r for va, r in truth.items() if r["truth_fn"]}
    print(f"gold truth rows in pop: {len(truth)}, fid-known {len(tk)}")

    # ---- headline comparison, same 267 rows, REF operating point ----
    def pilot_stats(rows):
        incl = sum(1 for va in rows if p1[va]["truth_in_final"] == "1")
        conf = [p1[va] for va in rows if p1[va]["confirmed_verdict"]]
        cor = sum(1 for r in conf if r["confirmed_verdict"] == "correct")
        wr = sum(1 for r in conf if r["confirmed_verdict"] == "wrong")
        kw = sum(1 for r in conf
                 if r["confirmed_verdict"] == "known-wrong")
        unv = sum(1 for r in conf
                  if r["confirmed_verdict"] == "unverifiable")
        return incl, len(conf), cor, wr, kw, unv

    def full_stats(rows):
        incl = sum(1 for va in rows
                   if fp[va]["truth_in_final_ref"] == "1")
        incl0 = sum(1 for va in rows if fp[va]["truth_in_init"] == "1")
        conf = [fp[va] for va in rows if fp[va]["confirmed_ref"]]
        cor = sum(1 for va in rows
                  if fp[va]["confirmed_ref"]
                  and fp[va]["confirmed_ref"] == fp[va]["truth_fn"])
        wr = len(conf) - cor
        return incl0, incl, len(conf), cor, wr

    pi, pc, pcor, pwr, pkw, punv = pilot_stats(tk)
    fi0, fi, fc, fcor, fwr = full_stats(tk)
    print("\n== headline (267 gold rows, REF theta_s=4.0) ==")
    print(f"pilot(cal-set): inclusion {pct(pi, len(tk))}, "
          f"confirmed-among-truth {pc}, correct {pcor}, wrong {pwr}, "
          f"known-wrong {pkw}, unverifiable {punv}, "
          f"precision {pcor}/{pcor + pwr + pkw}")
    print(f"fullpop       : inclusion init {pct(fi0, len(tk))} -> "
          f"final {pct(fi, len(tk))}, confirmed-among-truth {fc}, "
          f"correct {fcor}, wrong {fwr}, "
          f"precision {fcor}/{fcor + fwr}")

    # ---- strata by neighbourhood ----
    print("\n== strata (gold 267): nb within cal set vs full pop ==")
    strata = defaultdict(list)
    for va in tk:
        if fp[va]["nb_cal"] == "1":
            strata["C: nb in cal set"].append(va)
        elif fp[va]["nb_full"] == "1":
            strata["B: nb only in full pop"].append(va)
        else:
            strata["A: no nb even in full pop"].append(va)
    for name in sorted(strata):
        rows = strata[name]
        pi, pc, pcor, pwr, pkw, punv = pilot_stats(rows)
        fi0, fi, fc, fcor, fwr = full_stats(rows)
        print(f"{name}: n={len(rows)}")
        print(f"   pilot : incl {pct(pi, len(rows))}, conf {pc}, "
              f"cor {pcor}, wr {pwr + pkw}")
        print(f"   full  : incl {pct(fi0, len(rows))} -> "
              f"{pct(fi, len(rows))}, conf {fc}, cor {fcor}, wr {fwr}")

    # neighbourhood prevalence
    cal593 = [va for va in fp if va in p1]
    print(f"\ncal rows with nb inside cal set: "
          f"{sum(1 for va in cal593 if fp[va]['nb_cal'] == '1')}"
          f"/{len(cal593)}; with nb in full pop: "
          f"{sum(1 for va in cal593 if fp[va]['nb_full'] == '1')}"
          f"/{len(cal593)}")
    print(f"all pop rows with nb in full pop: "
          f"{fsum['rows_with_neighbour_fullpop']}/{fsum['rows']}")

    # ---- candidate sizes on the calibration subset (comparable) ----
    def size_stats(sizes):
        s = sorted(sizes)
        n = len(s)
        b = Counter()
        for x in s:
            b["0" if x == 0 else "1" if x == 1 else
              "2-5" if x <= 5 else "6-20" if x <= 20 else
              "21-100" if x <= 100 else "101-500" if x <= 500
              else ">500"] += 1
        return (f"mean {sum(s) / n:.0f}, median {s[n // 2]}, "
                f"p90 {s[int(n * 0.9)]}, max {s[-1]}, "
                f"pairs {sum(s)}, buckets {dict(b)}, "
                f"<=100 {pct(sum(1 for x in s if x <= 100), n)}")

    print("\n== candidate sizes, calibration 593 rows ==")
    print("pilot v2 init :", size_stats(
        [int(p1[va]["n_cand_init"]) for va in cal593]))
    print("fullpop init  :", size_stats(
        [int(fp[va]["n_cand_init"]) for va in cal593]))
    print("fullpop final :", size_stats(
        [int(fp[va]["n_cand_final_ref"]) for va in cal593]))

    # ---- G2 composition ----
    g2rows = [r for r in fp.values() if r["g2_fn"]]
    print(f"\n== G2 (port_location resolved): {len(g2rows)} rows, "
          f"distinct resolved fns: {len({r['g2_fn'] for r in g2rows})}, "
          f"top: {Counter(r['g2_fn'] for r in g2rows).most_common(5)}")
    print(f"G2 verdicts: {Counter(r['verdict'] for r in g2rows)}")

    # ---- trajectories ----
    print("\n== trajectories ==")
    for r in load_tsv("index_v2_fullpop_trajectory.tsv"):
        print("fullpop", r)
    for r in load_tsv("index_v2_trajectory.tsv"):
        if r["run"] == "FULL_REF":
            print("pilot  ", r)


if __name__ == "__main__":
    main()
