#!/usr/bin/env python3
"""Index v2 full-population run, stage 2: initial candidates, iterative
constraint propagation at the pilot's frozen operating points, and
measurement.  Loads index_v2_fullpop_stage1.pkl (built by
index_v2_fullpop.py).

Scoring/evidence/propagation semantics are copied unchanged from
index_v2_propagate.py (full variant); thresholds are NOT re-tuned here.

Memory layout (the naive layout OOM-killed at 6 GB, so this stage is
organised as a precompute-and-drop pipeline; every drop is of data
whose information has been fully folded into a more compact form, and
no computed value changes):
  1. rare_keys from the row anchor key sets, then anchor keys dropped.
  2. initial candidates + candidate sources built with the file-pool
     index, then the generation sources and the transposed file index
     dropped.
  3. pair_static is evaluated once for every initial pair into the
     pair cache, then the per-pair anchor key lists and candidate
     sources are dropped (expansion-added pairs have no anchor keys
     and no generation sources by construction, exactly as in the
     pilot, so pair_static's lookups for them return empty).
Evidence is carried as a bitmask in the pair cache (E1=1, E2=2, E3=4,
E4=8, E5=16, E6=32); the seed test (popcount >= 2 and any of E1/E2/E3)
is exactly the pilot's set test.  Per-fid sibling-key sets and feature
sets are memoised (pure functions of the fid).

Outputs: index_v2_fullpop_results.tsv, index_v2_fullpop_trajectory.tsv,
         index_v2_fullpop_summary.json
"""
import csv
import difflib
import gc
import json
import math
import os
import pickle
import resource
import sys
import time
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
sys.path.insert(0, MV)
sys.path.insert(0, HERE)
import anchors as A  # noqa: E402
import locate  # noqa: E402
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

T0 = time.time()


def log(msg):
    rss = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024
    print(f"[{time.time() - T0:7.1f}s rss {rss:7.0f}MB] {msg}", flush=True)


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
            "total_pairs": sum(s), "buckets": dict(buckets),
            "le100_share": sum(1 for x in s if x <= 100) / n,
            "le100_nonzero_share":
                sum(1 for x in s if 1 <= x <= 100) /
                max(1, sum(1 for x in s if x >= 1))}


def main():
    with open(os.path.join(HERE, "fns.pkl"), "rb") as f:
        fns = pickle.load(f)
    fn_by_id = {r["id"]: r for r in fns}
    st = pickle.load(open(os.path.join(
        HERE, "index_v2_fullpop_stage1.pkl"), "rb"))
    canon = st["canon"]
    truth = st["truth"]
    cal_id = st["cal_id"]
    g2 = st["g2"]
    cal_nb = st["cal_nb"]
    with open(os.path.join(HERE, "index_v2_rustfeats.pkl"), "rb") as f:
        feats = pickle.load(f)
    vas = sorted(canon)
    log(f"loaded: {len(vas)} rows, feats {len(feats)}")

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

    test_excl_truth = [va for va, t in truth.items()
                       if t["fid"] is not None and is_test(t["fid"])]
    log(f"truth fns excluded as test: {len(test_excl_truth)}")

    # rare keys per row (only use of the anchor key sets)
    rare_keys = {}
    for va in vas:
        rk = set()
        for k in st["row_anchors"].get(va, ()):
            ks = A.key_str(k)
            if V2.cls_of(ks) in ("float", "int", "string") \
                    and rust_df.get(ks, 0) <= RARE_DF:
                rk.add(ks)
        rare_keys[va] = rk
    del st["row_anchors"]
    gc.collect()
    log("rare keys done")

    # --------------------------------------- file-level structures
    file_fids = defaultdict(set)
    file_keys = defaultdict(set)
    for r in fns:
        file_fids[r["file"]].add(r["id"])
        file_keys[r["file"]] |= set(r["feats"])
    key_files = defaultdict(set)
    for path, ks in file_keys.items():
        for k in ks:
            key_files[k].add(path)
    log("file structures done")

    # ------------------------------------------------ initial candidates
    gen_src = {va: {int(fid): set(s) for fid, s in d.items()}
               for va, d in st["gen_src"].items()}
    del st["gen_src"]
    init_cands = {}
    cand_src = {}
    for va in vas:
        src = {fid: set(gen_src[va].get(fid, ()))
               for fid in gen_src[va]}
        pool_files = set()
        for k in rare_keys[va]:
            pool_files |= key_files.get(k, set())
        for path in pool_files:
            for fid in file_fids[path]:
                src.setdefault(fid, set()).add("filepool")
        init_cands[va] = {fid for fid in src if not is_test(fid)}
        cand_src[va] = src
    del gen_src, key_files
    gc.collect()
    n_init_pairs = sum(len(v) for v in init_cands.values())
    log(f"initial candidates done; pairs {n_init_pairs}")

    row_cands = st["row_cands"]
    del st["row_cands"]

    extra_cache = {}

    def file_extra_score(va, fid):
        extra = extra_cache.get(fid)
        if extra is None:
            rec = fn_by_id[fid]
            extra = file_keys[rec["file"]] - set(rec["feats"])
            extra_cache[fid] = extra
        hit = rare_keys[va] & extra
        return min(FILE_CAP, sum(CLS_W[V2.cls_of(k)]
                                 / math.sqrt(max(1, rust_df.get(k, 1)))
                                 for k in hit)), bool(hit)

    fderive = {}

    def fid_sets(fid):
        out = fderive.get(fid)
        if out is None:
            f = feats[fid]
            out = (set(f["consts"]), set(f["condconsts"]),
                   set(f["calls"]))
            fderive[fid] = out
        return out

    # -------------------------------------------------- static pair score
    pair_cache = {}

    def pair_static(va, fid):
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
        ev = 0
        if fid == cal_id.get(va) or "vasuffix" in srcs:
            ev |= 1
        if e2_strong >= 1 or e2_mid >= 2:
            ev |= 2
        if "signame" in srcs:
            ev |= 4
        f = feats.get(fid)
        if f is not None:
            cc = canon[va]["consts"]
            rc_, rccc, fcalls = fid_sets(fid)
            union = cc | rc_
            jac = len(cc & rc_) / len(union) if union else 0.0
            inter = canon[va]["edges_call"] & fcalls
            if len(cc) >= 4 and (cc <= rc_
                                 or len(cc & rc_) / len(cc) >= 0.8):
                ev |= 16
            if len(inter) >= 2 or any(len(name_index[nm]) <= 20
                                      for nm in inter):
                ev |= 8
            callov = min(CALLOV_CAP, sum(
                1.0 / math.sqrt(max(1, len(name_index[nm])))
                for nm in inter))
            seq = difflib.SequenceMatcher(
                None, canon[va]["evkinds"], f["evkinds"]).ratio()
            ccc = canon[va]["condconsts"]
            cunion = ccc | rccc
            condj = len(ccc & rccc) / len(cunion) if cunion else 0.0

            def close(a, b):
                return 1.0 - abs(a - b) / max(1, a + b)
            g = (close(canon[va]["ifs"], f["ifs"])
                 + close(canon[va]["loops"], f["loops"])
                 + close(canon[va]["nstmt"], f["nstmt"])) / 3.0
        else:
            jac, g, seq, condj, callov = 0.0, 0.0, 0.0, 0.0, 0.0
        fscore, fhit = file_extra_score(va, fid)
        if fhit:
            ev |= 32
        s0 = a_score + W_CONST * jac + W_CFG * g \
            + (W_NAME if ev & 4 else 0.0) + W_FILE * fscore \
            + W_SEQ * seq + W_COND * condj + W_CALLOV * callov
        out = (s0, ev)
        pair_cache[key] = out
        return out

    # precompute every initial pair, then drop the bulky per-pair data
    done = 0
    for va in vas:
        for fid in init_cands[va]:
            pair_static(va, fid)
            done += 1
        if done and done % 1000000 < len(init_cands[va]) + 1:
            log(f"pair precompute {done}/{n_init_pairs}")
    log(f"pair precompute done: {len(pair_cache)} pairs")
    del row_cands, cand_src
    row_cands = {}
    cand_src = defaultdict(dict)
    gc.collect()
    log("bulky pair data dropped")

    # ------------------------------------------------------ propagation
    truth_pop = {va: t for va, t in truth.items() if va in canon}

    def propagate(theta_s, theta_m, w_nb):
        rows = set(vas)
        cands = {va: set(init_cands[va]) for va in vas}
        confirmed = {}
        claimed = {}
        conf_iter = {}
        traj = []

        def snapshot(it):
            tk = [va for va in truth_pop
                  if truth_pop[va]["fid"] is not None]
            incl = sum(1 for va in tk if truth_pop[va]["fid"] in cands[va])
            cor = wr = kw = unv = 0
            for va, fid in confirmed.items():
                t = truth_pop.get(va)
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
                "iter": it, "truth_known": len(tk), "inclusion": incl,
                "inclusion_rate": incl / len(tk) if tk else 0.0,
                "confirmed": len(confirmed), "correct": cor,
                "wrong": wr, "known_wrong": kw, "unverifiable": unv,
                "pairs": sum(len(c) for c in cands.values()),
            })

        snapshot(0)
        for it in range(1, MAX_ITER + 1):
            t_it = time.time()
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
                    s0, ev = pair_static(va, fid)
                    b = support.get((va, fid), 0.0)
                    scored.append((s0 + w_nb * b, fid, ev,
                                   (va, fid) in support))
                if not scored:
                    continue
                scored.sort(key=lambda x: -x[0])
                top_s, top_fid, top_ev, top_sup = scored[0]
                second = scored[1][0] if len(scored) > 1 else 0.0
                seed_ok = bin(top_ev).count("1") >= 2 and \
                    bool(top_ev & 0b111)
                if top_s >= theta_s and top_s - second >= theta_m \
                        and (seed_ok or top_sup) \
                        and top_fid not in claimed:
                    proposals.append((top_s, va, top_fid))
            by_fid = defaultdict(list)
            for s, va, fid in proposals:
                by_fid[fid].append((s, va))
            new_conf = []
            for fid, lst in by_fid.items():
                lst.sort(key=lambda x: -x[0])
                if len(lst) > 1 and lst[0][0] - lst[1][0] <= TIE_EPS:
                    continue
                new_conf.append((lst[0][1], fid))
            if not new_conf:
                snapshot(it)
                log(f"  iter {it}: no new confirmations, stop "
                    f"({time.time() - t_it:.0f}s)")
                break
            for va, fid in new_conf:
                confirmed[va] = fid
                claimed[fid] = va
                conf_iter[va] = it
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
                pool |= file_fids[fn_by_id[fid]["file"]]
                pool = {d for d in pool if not is_test(d)}
                for q in targets:
                    cands[q] |= pool
            snapshot(it)
            log(f"  iter {it}: +{len(new_conf)} confirmed "
                f"(total {len(confirmed)}), pairs "
                f"{sum(len(c) for c in cands.values())} "
                f"({time.time() - t_it:.0f}s)")
            if len(confirmed) == len(rows):
                break
        return confirmed, conf_iter, cands, traj

    # ------------------------------------------------------------- runs
    runs = {}
    for label, params in (("REF", (4.0, 0.25, 1.0)),
                          ("TUNED", (6.0, 0.25, 1.0))):
        log(f"propagate {label} theta={params}")
        runs[label] = propagate(*params)
        last = runs[label][3][-1]
        log(f"run {label}: confirmed {last['confirmed']} "
            f"correct {last['correct']} wrong {last['wrong']} "
            f"known-wrong {last['known_wrong']} "
            f"unverifiable {last['unverifiable']} "
            f"inclusion {last['inclusion']}/{last['truth_known']}")

    with open(os.path.join(HERE, "index_v2_fullpop_trajectory.tsv"),
              "w", encoding="utf-8", newline="") as fh:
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
    conf_ref, ci_ref, cands_ref, _ = runs["REF"]
    conf_tun, ci_tun, cands_tun, _ = runs["TUNED"]
    verdict_of = {}
    for r in csv.DictReader(open(os.path.join(MV, "dataset.tsv"),
                                 encoding="utf-8"), delimiter="\t"):
        verdict_of.setdefault(locate.norm_va(r["va"]), r["verdict"])
    out_rows = []
    for va in vas:
        t = truth_pop.get(va)
        out_rows.append({
            "va": va,
            "verdict": verdict_of.get(va, ""),
            "truth_kind": t["kind"] if t else "",
            "truth_fn": fn_by_id[t["fid"]]["name"]
            if t and t["fid"] is not None else "",
            "nb_full": 1 if (canon[va]["callees"]
                             or canon[va]["callers"]) else 0,
            "nb_cal": 1 if cal_nb.get(va) else 0,
            "n_cand_init": len(init_cands[va]),
            "n_cand_final_ref": len(cands_ref[va]),
            "truth_in_init": 1 if t and t["fid"] is not None
            and t["fid"] in init_cands[va] else "",
            "truth_in_final_ref": 1 if t and t["fid"] is not None
            and t["fid"] in cands_ref[va] else "",
            "confirmed_ref": fn_by_id[conf_ref[va]]["name"]
            if va in conf_ref else "",
            "confirmed_ref_iter": ci_ref.get(va, ""),
            "confirmed_tuned": fn_by_id[conf_tun[va]]["name"]
            if va in conf_tun else "",
            "g2_fn": fn_by_id[g2[va]]["name"] if va in g2 else "",
            "g2_in_init": 1 if va in g2 and g2[va] in init_cands[va]
            else "",
            "g2_in_final_ref": 1 if va in g2
            and g2[va] in cands_ref[va] else "",
            "g2_confirmed_ref": 1 if va in g2
            and conf_ref.get(va) == g2[va] else "",
        })
    with open(os.path.join(HERE, "index_v2_fullpop_results.tsv"), "w",
              encoding="utf-8", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(out_rows[0].keys()),
                           delimiter="\t")
        w.writeheader()
        w.writerows(out_rows)

    # ---------------------------------------------------------- summary
    def run_stats(conf):
        cor = wr = kw = unv = 0
        for va, fid in conf.items():
            t = truth_pop.get(va)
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
        ver = cor + wr + kw
        return {"confirmed": len(conf), "correct": cor, "wrong": wr,
                "known_wrong": kw, "unverifiable": unv,
                "precision_on_verifiable": cor / ver if ver else None}

    tk = [va for va in truth_pop if truth_pop[va]["fid"] is not None]
    tk_nt = [va for va in tk if va not in test_excl_truth]
    summary = {
        "rows": len(vas),
        "truth_known_in_pop": len(tk),
        "truth_known_nontest": len(tk_nt),
        "rows_with_neighbour_fullpop":
            sum(1 for va in vas
                if canon[va]["callees"] or canon[va]["callers"]),
        "inclusion_init": sum(1 for va in tk
                              if truth_pop[va]["fid"] in init_cands[va]),
        "inclusion_final_ref": sum(1 for va in tk
                                   if truth_pop[va]["fid"]
                                   in cands_ref[va]),
        "inclusion_final_tuned": sum(1 for va in tk
                                     if truth_pop[va]["fid"]
                                     in cands_tun[va]),
        "inclusion_init_nontest": sum(
            1 for va in tk_nt if truth_pop[va]["fid"] in init_cands[va]),
        "inclusion_final_ref_nontest": sum(
            1 for va in tk_nt if truth_pop[va]["fid"] in cands_ref[va]),
        "cand_sizes_init": size_stats([len(init_cands[va])
                                       for va in vas]),
        "cand_sizes_final_ref": size_stats([len(cands_ref[va])
                                            for va in vas]),
        "runs": {label: run_stats(runs[label][0]) for label in runs},
        "g2": {"resolved_rows": len(g2),
               "in_init": sum(1 for va in g2
                              if g2[va] in init_cands[va]),
               "in_final_ref": sum(1 for va in g2
                                   if g2[va] in cands_ref[va]),
               "confirmed_ref_agree": sum(
                   1 for va in g2 if conf_ref.get(va) == g2[va]),
               "confirmed_ref_any": sum(
                   1 for va in g2 if va in conf_ref)},
        "pair_cache_entries": len(pair_cache),
        "elapsed_s_stage2": time.time() - T0,
        "peak_rss_mb_stage2":
            resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024,
    }
    with open(os.path.join(HERE, "index_v2_fullpop_summary.json"), "w",
              encoding="utf-8") as fh:
        json.dump(summary, fh, ensure_ascii=False, indent=1)
    print(json.dumps(summary, ensure_ascii=False, indent=1))
    log("stage 2 done")


if __name__ == "__main__":
    main()
