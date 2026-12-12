#!/usr/bin/env python3
"""Index v2, stage 2: iterative constraint propagation + measurement.

Loads the static stage (index_v2.py), tunes (theta_s, theta_m, w_nb) on
stratified half A, measures on held-out half B, and also runs the full
population with the frozen parameters for the Phase-1 error analysis.

Outputs: index_v2_results.tsv, index_v2_trajectory.tsv,
         index_v2_tuning.tsv, index_v2_summary.json
"""
import csv
import difflib
import json
import math
import os
import pickle
import random
import sys
import time
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
sys.path.insert(0, MV)
sys.path.insert(0, HERE)
import anchors as A  # noqa: E402
import locate  # noqa: E402
import pilot as P  # noqa: E402
import index_v2 as V2  # noqa: E402

CLS_W = {"float": 1.0, "string": 0.8, "int": 0.6, "call": 0.3,
         "global": 0.0}
CLS_CAP = {"float": 2.5, "string": 1.6, "int": 1.8, "call": 0.6,
           "global": 0.0}
W_CONST, W_CFG, W_NAME = 1.5, 0.8, 1.2
W_SEQ, W_COND, W_CALLOV = 1.5, 1.0, 1.0
CALLOV_CAP = 1.0
W_FILE = 0.7
FILE_CAP = 1.5
RARE_DF = 30
TIE_EPS = 0.05
MAX_ITER = 15
NAME_POOL_CAP = 500


VARIANT = sys.argv[1] if len(sys.argv) > 1 else "full"
# "strict": the first scoring cut - evidence {E1,E2,E3} only, no
# filepool generation, no file bonus, no sequence/cond/callov terms,
# seed = >= 2 evidence types, name-pool expansion only.
# "full": everything (default).


def main():
    t00 = time.time()
    strict = VARIANT == "strict"
    tag = "_strict" if strict else ""
    with open(os.path.join(HERE, "fns.pkl"), "rb") as f:
        fns = pickle.load(f)
    with open(os.path.join(HERE, "row_candidates.pkl"), "rb") as f:
        row_cands = pickle.load(f)
    with open(os.path.join(HERE, "index_v2_rustfeats.pkl"), "rb") as f:
        feats = pickle.load(f)
    static = pickle.load(open(os.path.join(HERE, "index_v2_static.pkl"),
                              "rb"))
    fn_by_id = {r["id"]: r for r in fns}
    canon = {}
    for va, c in static["canon"].items():
        canon[va] = {k: (set(v) if isinstance(v, list) and k != "evkinds"
                         else v)
                     for k, v in c.items()}
    gen_src = {va: {int(fid): set(s) for fid, s in d.items()}
               for va, d in static["gen_src"].items()}
    vas = sorted(canon)

    cal = P.load_calibration_locations()
    truth, cal_id, p1_pick = V2.load_truth(fns, cal)
    sets_of = {va: "/".join(sorted(cal[va]["sets"])) for va in vas}
    gt_of = {va: cal[va]["ground_truth"] for va in vas}

    rust_df = Counter()
    for r in fns:
        for ks in r["feats"]:
            rust_df[ks] += 1
    name_index = defaultdict(set)
    for r in fns:
        name_index[A.squash(r["name"])].add(r["id"])

    def is_test(fid):
        f = feats.get(fid)
        return bool(f and f["is_test_v2"])

    # test-exclusion audit: truth fns must survive
    test_excl_truth = [va for va, t in truth.items()
                       if t["fid"] is not None and is_test(t["fid"])]
    print(f"truth fns excluded as test: {len(test_excl_truth)} "
          f"{test_excl_truth}")

    # --------------------------------------- file-level structures
    # File pools: seam-style code pushes constants into sibling functions
    # and tests of the same file, so the file is a candidate source and
    # a scoring signal.  Keys are the union of member fns' feature keys.
    with open(os.path.join(HERE, "cal_anchors.pkl"), "rb") as f:
        cal_anchors = pickle.load(f)
    file_fids = defaultdict(set)
    file_keys = defaultdict(set)
    for r in fns:
        file_fids[r["file"]].add(r["id"])
        file_keys[r["file"]] |= set(r["feats"])
    key_files = defaultdict(set)
    for path, ks in file_keys.items():
        for k in ks:
            key_files[k].add(path)
    rare_keys = {}
    for va in vas:
        rk = set()
        for k in cal_anchors.get(va, {}):
            ks = A.key_str(k)
            if V2.cls_of(ks) in ("float", "int", "string") \
                    and rust_df.get(ks, 0) <= RARE_DF:
                rk.add(ks)
        rare_keys[va] = rk

    def file_extra_score(va, fid):
        """idf mass of the row's rare anchors present in fid's file but
        NOT in fid itself (sibling content: callers, tests, tables)."""
        rec = fn_by_id[fid]
        extra = file_keys[rec["file"]] - set(rec["feats"])
        hit = rare_keys[va] & extra
        return min(FILE_CAP, sum(CLS_W[V2.cls_of(k)]
                                 / math.sqrt(max(1, rust_df.get(k, 1)))
                                 for k in hit)), bool(hit)

    # ------------------------------------------------ initial candidates
    init_cands = {}
    cand_src = {}
    for va in vas:
        src = {fid: set(gen_src[va].get(fid, ()))
               for fid in gen_src[va]}
        if not strict:
            pool_files = set()
            for k in rare_keys[va]:
                pool_files |= key_files.get(k, set())
            for path in pool_files:
                for fid in file_fids[path]:
                    src.setdefault(fid, set()).add("filepool")
        init_cands[va] = {fid for fid in src if not is_test(fid)}
        cand_src[va] = src

    # -------------------------------------------------- static pair score
    pair_cache = {}

    def pair_static(va, fid):
        """(S0, evidence frozenset, detail dict) without neighbourhood."""
        key = (va, fid)
        if key in pair_cache:
            return pair_cache[key]
        keys = row_cands.get(va, {}).get(fid, [])
        per_cls = defaultdict(float)
        e2_strong = 0
        e2_mid = 0
        for ks in keys:
            cls = V2.cls_of(ks)
            d = max(1, rust_df.get(ks, 1))
            per_cls[cls] += CLS_W[cls] / math.sqrt(d)
            if (cls == "float" and d <= 8) or \
                    (cls == "string" and d <= 20):
                e2_strong += 1
            if cls in ("float", "int") and d <= 30:
                e2_mid += 1
        a_score = sum(min(per_cls[c], CLS_CAP[c]) for c in per_cls)
        srcs = cand_src[va].get(fid, ())
        ev = set()
        if fid == cal_id.get(va) or "vasuffix" in srcs:
            ev.add("E1")
        if e2_strong >= 1 or e2_mid >= 2:
            ev.add("E2")
        if "signame" in srcs:
            ev.add("E3")
        f = feats.get(fid)
        if f is not None:
            cc = canon[va]["consts"]
            rc_ = set(f["consts"])
            union = cc | rc_
            jac = len(cc & rc_) / len(union) if union else 0.0
            # E5: constant-set (near-)containment.  Only counts as
            # evidence when the canon side has enough constants for
            # containment to mean something (>= 4): with 1-3 constants
            # it fires on hundreds of unrelated functions (measured).
            inter = canon[va]["edges_call"] & set(f["calls"])
            if not strict:
                if len(cc) >= 4 and (cc <= rc_
                                      or len(cc & rc_) / len(cc) >= 0.8):
                    ev.add("E5")
                # E4: call-set agreement on a rare name, or >= 2 names
                if len(inter) >= 2 or any(len(name_index[nm]) <= 20
                                          for nm in inter):
                    ev.add("E4")
            # graded call overlap (rarity-weighted)
            callov = min(CALLOV_CAP, sum(
                1.0 / math.sqrt(max(1, len(name_index[nm])))
                for nm in inter))
            # CFG similarity as event-kind sequence agreement
            seq = difflib.SequenceMatcher(
                None, canon[va]["evkinds"], f["evkinds"]).ratio()
            # condition-constant agreement
            ccc = canon[va]["condconsts"]
            rccc = set(f["condconsts"])
            cunion = ccc | rccc
            condj = len(ccc & rccc) / len(cunion) if cunion else 0.0

            def close(a, b):
                return 1.0 - abs(a - b) / max(1, a + b)
            g = (close(canon[va]["ifs"], f["ifs"])
                 + close(canon[va]["loops"], f["loops"])
                 + close(canon[va]["nstmt"], f["nstmt"])) / 3.0
        else:
            jac, g, seq, condj, callov = 0.0, 0.0, 0.0, 0.0, 0.0
        if strict:
            fscore, fhit = 0.0, False
        else:
            fscore, fhit = file_extra_score(va, fid)
        if fhit:
            ev.add("E6")
        if strict:
            s0 = a_score + W_CONST * jac + W_CFG * g \
                + (W_NAME if "E3" in ev else 0.0)
        else:
            s0 = a_score + W_CONST * jac + W_CFG * g \
                + (W_NAME if "E3" in ev else 0.0) + W_FILE * fscore \
                + W_SEQ * seq + W_COND * condj + W_CALLOV * callov
        out = (s0, frozenset(ev), {"A": a_score, "J": jac, "G": g,
                                   "F": fscore, "SEQ": seq,
                                   "COND": condj, "COV": callov})
        pair_cache[key] = out
        return out

    # ------------------------------------------------------ propagation
    def propagate(rows, theta_s, theta_m, w_nb):
        rows = set(rows)
        cands = {va: set(init_cands[va]) for va in rows}
        confirmed = {}
        claimed = {}
        conf_iter = {}
        traj = []

        def snapshot(it):
            tk = [va for va in rows
                  if truth.get(va, {}).get("fid") is not None]
            incl = sum(1 for va in tk if truth[va]["fid"] in cands[va])
            cor = wr = kw = unv = 0
            for va, fid in confirmed.items():
                t = truth.get(va)
                if t is None:
                    unv += 1
                elif t["fid"] is not None:
                    if fid == t["fid"]:
                        cor += 1
                    else:
                        wr += 1
                elif fid in t["wrong_fids"]:
                    kw += 1
                else:
                    unv += 1
            traj.append({
                "iter": it, "rows": len(rows), "truth_known": len(tk),
                "inclusion": incl,
                "inclusion_rate": incl / len(tk) if tk else 0.0,
                "confirmed": len(confirmed), "correct": cor,
                "wrong": wr, "known_wrong": kw, "unverifiable": unv,
                "pairs": sum(len(c) for c in cands.values()),
            })

        snapshot(0)
        for it in range(1, MAX_ITER + 1):
            # neighbourhood support per (va, fid)
            support = {}
            for va in rows:
                if va in confirmed:
                    continue
                conf_callees = [q for q in canon[va]["callees"]
                                if q in confirmed]
                conf_callers = [p for p in canon[va]["callers"]
                                if p in confirmed]
                if not conf_callees and not conf_callers:
                    continue
                for fid in cands[va]:
                    f = feats.get(fid)
                    if f is None:
                        continue
                    parts = []
                    if conf_callees:
                        sat = sum(1 for q in conf_callees
                                  if fn_by_id[confirmed[q]]["name"]
                                  and A.squash(fn_by_id[confirmed[q]]
                                               ["name"]) in f["calls"])
                        parts.append(sat / len(conf_callees))
                    if conf_callers:
                        myname = A.squash(fn_by_id[fid]["name"])
                        sat = sum(1 for p in conf_callers
                                  if feats.get(confirmed[p]) and
                                  myname in feats[confirmed[p]]["calls"])
                        parts.append(sat / len(conf_callers))
                    b = sum(parts) / len(parts)
                    if b > 0:
                        support[(va, fid)] = b
            proposals = []
            for va in rows:
                if va in confirmed:
                    continue
                scored = []
                for fid in cands[va]:
                    s0, ev, _d = pair_static(va, fid)
                    b = support.get((va, fid), 0.0)
                    scored.append((s0 + w_nb * b, fid, ev,
                                   (va, fid) in support))
                if not scored:
                    continue
                scored.sort(key=lambda x: -x[0])
                top_s, top_fid, top_ev, top_sup = scored[0]
                second = scored[1][0] if len(scored) > 1 else 0.0
                # seed gate (full variant): >= 2 evidence types AND at
                # least one identity-class type (annotation / strong
                # anchor / SIG name).  Similarity-only combos
                # (E4/E5/E6) rank candidates but cannot seed alone:
                # measured, they fire on sibling functions en masse.
                # strict variant: >= 2 types out of {E1,E2,E3} only.
                if strict:
                    seed_ok = len(top_ev) >= 2
                else:
                    seed_ok = len(top_ev) >= 2 and \
                        not top_ev.isdisjoint({"E1", "E2", "E3"})
                if top_s >= theta_s and top_s - second >= theta_m \
                        and (seed_ok or top_sup) \
                        and top_fid not in claimed:
                    proposals.append((top_s, va, top_fid))
            # 1-to-1 conflict resolution; ties demote all contenders
            by_fid = defaultdict(list)
            for s, va, fid in proposals:
                by_fid[fid].append((s, va))
            new_conf = []
            for fid, lst in by_fid.items():
                lst.sort(key=lambda x: -x[0])
                if len(lst) > 1 and lst[0][0] - lst[1][0] <= TIE_EPS:
                    continue  # tie -> both stay candidates
                new_conf.append((lst[0][1], fid))
            if not new_conf:
                snapshot(it)
                break
            for va, fid in new_conf:
                confirmed[va] = fid
                claimed[fid] = va
                conf_iter[va] = it
            # candidate expansion along confirmed edges
            for va, fid in new_conf:
                f = feats.get(fid)
                if f is None:
                    continue
                targets = set()
                for q in canon[va]["callees"]:
                    if q in rows and q not in confirmed:
                        targets.add(q)
                for p in canon[va]["callers"]:
                    if p in rows and p not in confirmed:
                        targets.add(p)
                if not targets:
                    continue
                pool = set()
                for cname in f["calls"]:
                    ids = name_index.get(cname, set())
                    if 0 < len(ids) <= NAME_POOL_CAP:
                        pool |= ids
                # file locality: neighbours of a confirmed row are
                # likely implemented in the same file
                if not strict:
                    pool |= file_fids[fn_by_id[fid]["file"]]
                pool = {d for d in pool if not is_test(d)}
                for q in targets:
                    cands[q] |= pool
            snapshot(it)
            if len(confirmed) == len(rows):
                break
        return confirmed, conf_iter, cands, traj

    # ------------------------------------------------------------- split
    rng = random.Random(20261210)
    strata = defaultdict(list)
    for va in vas:
        key = (sets_of[va], 1 if va in cal_id else 0, gt_of[va],
               truth.get(va, {}).get("kind", "none"))
        strata[key].append(va)
    half_a, half_b = [], []
    for key in sorted(strata):
        lst = sorted(strata[key])
        rng.shuffle(lst)
        for i, va in enumerate(lst):
            (half_a if i % 2 == 0 else half_b).append(va)
    print(f"split: A {len(half_a)} rows, B {len(half_b)} rows")

    # ------------------------------------------------------------ tuning
    grid = []
    for theta_s in (2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0):
        for theta_m in (0.25, 0.5, 1.0):
            for w_nb in (1.0, 2.0, 3.0):
                conf, _ci, _c, traj = propagate(half_a, theta_s, theta_m,
                                                w_nb)
                last = traj[-1]
                grid.append({"theta_s": theta_s, "theta_m": theta_m,
                             "w_nb": w_nb, "confirmed": last["confirmed"],
                             "correct": last["correct"],
                             "wrong": last["wrong"],
                             "known_wrong": last["known_wrong"],
                             "errors": last["wrong"] + last["known_wrong"],
                             "inclusion_rate": last["inclusion_rate"]})
                print(f"  tune ts={theta_s} tm={theta_m} wnb={w_nb}: "
                      f"conf {last['confirmed']} cor {last['correct']} "
                      f"err {last['wrong'] + last['known_wrong']}",
                      flush=True)
    grid.sort(key=lambda g: (g["errors"], -g["correct"], -g["confirmed"]))
    best = grid[0]
    print(f"BEST on A: {best}")
    with open(os.path.join(HERE, "index_v2_tuning" + tag + ".tsv"), "w",
              encoding="utf-8", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(grid[0].keys()),
                           delimiter="\t")
        w.writeheader()
        w.writerows(grid)
    ts, tm, wnb = best["theta_s"], best["theta_m"], best["w_nb"]

    # -------------------------------------------------------- final runs
    runs = {}
    for label, rows in (("A", half_a), ("B", half_b), ("FULL", vas)):
        conf, ci, cands, traj = propagate(rows, ts, tm, wnb)
        runs[label] = (conf, ci, cands, traj)
        last = traj[-1]
        print(f"run {label}: confirmed {last['confirmed']} "
              f"correct {last['correct']} wrong {last['wrong']} "
              f"known-wrong {last['known_wrong']} "
              f"unverifiable {last['unverifiable']} "
              f"inclusion {last['inclusion']}/{last['truth_known']}")
    # reference operating point: the grid point with the most correct
    # confirmations on A (theta_s=4.0).  The tuned point collapses to
    # ~zero confirmations, so per-row analysis uses this run; both are
    # reported.
    ref_params = (ts, tm, wnb) if strict else (4.0, 0.25, 1.0)
    conf, ci, cands, traj = propagate(vas, *ref_params)
    runs["FULL_REF"] = (conf, ci, cands, traj)
    print(f"run FULL_REF (theta_s=4.0): confirmed {traj[-1]['confirmed']} "
          f"correct {traj[-1]['correct']} wrong {traj[-1]['wrong']} "
          f"unverifiable {traj[-1]['unverifiable']}")

    with open(os.path.join(HERE, "index_v2_trajectory" + tag + ".tsv"), "w",
              encoding="utf-8", newline="") as fh:
        w = None
        for label, (_c, _i, _cd, traj) in runs.items():
            for row in traj:
                row = {"run": label, **row}
                if w is None:
                    w = csv.DictWriter(fh, fieldnames=list(row.keys()),
                                       delimiter="\t")
                    w.writeheader()
                w.writerow(row)

    # ------------------------------------------------ per-row results
    # (from the FULL_REF run; inclusion columns are threshold-independent
    # except for the +expansion rows, which FULL_REF shares)
    conf_full, ci_full, cands_full, _ = runs["FULL_REF"]
    split_of = {va: ("A" if va in set(half_a) else "B") for va in vas}
    out_rows = []
    for va in vas:
        t = truth.get(va, {"fid": None, "kind": "none",
                           "wrong_fids": set()})
        fid = conf_full.get(va)
        if fid is None:
            verdict = ""
        elif t["fid"] is not None:
            verdict = "correct" if fid == t["fid"] else "wrong"
        elif fid in t["wrong_fids"]:
            verdict = "known-wrong"
        else:
            verdict = "unverifiable"
        ev = ""
        top_detail = ""
        if fid is not None:
            _s0, evset, det = pair_static(va, fid)
            ev = ",".join(sorted(evset))
            top_detail = f"A={det['A']:.2f},J={det['J']:.2f},G={det['G']:.2f}"
        out_rows.append({
            "va": va, "split": split_of[va], "sets": sets_of[va],
            "ground_truth": gt_of[va], "truth_kind": t["kind"],
            "truth_fn": fn_by_id[t["fid"]]["name"]
            if t["fid"] is not None else "",
            "n_cand_init": len(init_cands[va]),
            "n_cand_final": len(cands_full[va]),
            "truth_in_init": 1 if t["fid"] is not None
            and t["fid"] in init_cands[va] else "",
            "truth_in_final": 1 if t["fid"] is not None
            and t["fid"] in cands_full[va] else "",
            "confirmed_fn": fn_by_id[fid]["name"] if fid is not None
            else "",
            "confirmed_verdict": verdict,
            "confirmed_iter": ci_full.get(va, ""),
            "evidence": ev, "score_detail": top_detail,
            "p1_pick_fn": fn_by_id[p1_pick[va]]["name"]
            if va in p1_pick else "",
        })
    with open(os.path.join(HERE, "index_v2_results" + tag + ".tsv"), "w",
              encoding="utf-8", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(out_rows[0].keys()),
                           delimiter="\t")
        w.writeheader()
        w.writerows(out_rows)

    # ------------------------------------------------------- baselines
    tk = [va for va in vas if truth.get(va, {}).get("fid") is not None]
    tk_nt = [va for va in tk if va not in test_excl_truth]
    p1_incl = sum(1 for va in tk if truth[va]["fid"] in row_cands.get(va, {}))
    v2_init_incl = sum(1 for va in tk if truth[va]["fid"] in init_cands[va])
    v2_fin_incl = sum(1 for va in tk if truth[va]["fid"] in cands_full[va])

    def size_stats(sizes):
        s = sorted(sizes)
        n = len(s)
        buckets = Counter()
        for x in s:
            buckets["0" if x == 0 else "1" if x == 1 else
                    "2-5" if x <= 5 else "6-20" if x <= 20 else
                    "21-100" if x <= 100 else "101-500" if x <= 500
                    else ">500"] += 1
        return {"mean": sum(s) / n, "median": s[n // 2],
                "p90": s[int(n * 0.9)], "max": s[-1],
                "total_pairs": sum(s), "buckets": dict(buckets)}

    p1_sizes = []
    for r in csv.DictReader(open(os.path.join(HERE, "results_phase1.tsv"),
                                 encoding="utf-8"), delimiter="\t"):
        p1_sizes.append(int(r["n_candidates"]))
    summary = {
        "params": {"theta_s": ts, "theta_m": tm, "w_nb": wnb,
                   "w_const": W_CONST, "w_cfg": W_CFG, "w_name": W_NAME,
                   "w_file": W_FILE, "reference_theta_s": ref_params[0],
                   "reference_theta_m": ref_params[1],
                   "reference_w_nb": ref_params[2]},
        "rows": len(vas), "truth_known": len(tk),
        "truth_known_nontest": len(tk_nt),
        "p1_candidate_existence": sum(1 for va in vas
                                      if row_cands.get(va)),
        "p1_truth_inclusion": p1_incl,
        "v2_init_truth_inclusion": v2_init_incl,
        "v2_final_truth_inclusion": v2_fin_incl,
        "v2_init_inclusion_nontest": sum(
            1 for va in tk_nt if truth[va]["fid"] in init_cands[va]),
        "v2_final_inclusion_nontest": sum(
            1 for va in tk_nt if truth[va]["fid"] in cands_full[va]),
        "test_excluded_truth": test_excl_truth,
        "cand_sizes_p1": size_stats(p1_sizes),
        "cand_sizes_v2_init": size_stats([len(init_cands[va])
                                          for va in vas]),
        "cand_sizes_v2_final": size_stats([len(cands_full[va])
                                           for va in vas]),
        "runs": {label: traj[-1] for label, (_c, _i, _cd, traj)
                 in runs.items()},
    }
    with open(os.path.join(HERE, "index_v2_summary" + tag + ".json"), "w",
              encoding="utf-8") as fh:
        json.dump(summary, fh, ensure_ascii=False, indent=1)
    print(json.dumps(summary, ensure_ascii=False, indent=1))
    print(f"total {time.time() - t00:.0f}s")


if __name__ == "__main__":
    main()
