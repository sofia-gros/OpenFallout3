#!/usr/bin/env python3
"""Index v2, full-population run: candidate generation + BinDiff-style
iterative constraint propagation over ALL target ledger rows (not just
the 593-row calibration sample), with the thresholds frozen from the
pilot (no re-tuning on the full population).

Purpose: the pilot's propagation never ignited, plausibly because the
593-row calibration set is a sparse 2% sample (390/593 rows have no
call-graph neighbour inside the set).  This run separates that
explanation from a genuine failure of propagation by running the same
machinery on the full population, where the call graph is dense, and
re-measuring the same adjudicated truth rows under both conditions.

Frozen operating points (from index_v2_summary.json of the pilot):
  REF   theta_s=4.0, theta_m=0.25, w_nb=1.0  (pilot headline numbers:
        inclusion 26.2%, confirmation precision 20%)
  TUNED theta_s=6.0, theta_m=0.25, w_nb=1.0  (grid-tuned on half A,
        frozen, measured on half B in the pilot)

Scoring / evidence / propagation semantics are copied unchanged from
index_v2_propagate.py (full variant).  The official ledger is never
touched.

Outputs: index_v2_fullpop_results.tsv, index_v2_fullpop_trajectory.tsv,
         index_v2_fullpop_summary.json
"""
import csv
import difflib
import json
import math
import os
import pickle
import re
import resource
import sys
import time
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
sys.path.insert(0, MV)
sys.path.insert(0, HERE)
import anchors as A  # noqa: E402
import engine  # noqa: E402
import locate  # noqa: E402
import pilot as P  # noqa: E402
import index_v2 as V2  # noqa: E402

# ---- frozen scoring weights (identical to index_v2_propagate.py) ----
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

TARGET_VERDICTS = {"合格", "PASS", "関数がない未実装",
                   "関数あるが中身が違う", "データ差異", "バグ修正済み"}

T0 = time.time()


def log(msg):
    rss = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024
    print(f"[{time.time() - T0:7.1f}s rss {rss:7.0f}MB] {msg}", flush=True)


def main():
    # ------------------------------------------------------------ load
    with open(os.path.join(HERE, "fns.pkl"), "rb") as f:
        fns = pickle.load(f)
    fn_by_id = {r["id"]: r for r in fns}
    sig2fid = {(r["name"], r["hash"]): r["id"] for r in fns}
    log(f"fns loaded: {len(fns)}")

    # target population: ledger rows in the step-2 work queue,
    # deduplicated by VA (first occurrence wins, as in the pilot's ds)
    ds = {}
    n_rows_raw = 0
    for r in csv.DictReader(open(os.path.join(MV, "dataset.tsv"),
                                 encoding="utf-8"), delimiter="\t"):
        if r["verdict"] not in TARGET_VERDICTS:
            continue
        n_rows_raw += 1
        ds.setdefault(locate.norm_va(r["va"]), r)
    vas = sorted(ds)
    log(f"target rows: raw {n_rows_raw}, unique VA {len(vas)}")

    # ------------------------------------------------- canon features
    canon = {}
    sig_index = defaultdict(set)
    for va in vas:
        trace = ds[va]["canon_trace"]
        info = engine.parse_canon(trace)
        edges_va, edges_call = P.canon_edges(trace)
        sn = P.sig_name(trace)
        canon[va] = {
            "ifs": info["ifs"], "loops": info["loops"],
            "nstmt": info["n_stmt"],
            "consts": {V2.ckey(k) for k in info["constants"]
                       if k not in engine.NOISE_CONSTS},
            "evkinds": [k for k, _d in info["events"]],
            "condconsts": {V2.ckey(k) for k in info["cond_constants"]
                           if k not in engine.NOISE_CONSTS},
            "edges_va": {q for q in edges_va if q in ds},
            "edges_call": edges_call,
            "sig": sn,
        }
        if sn:
            sig_index[sn].add(va)
    for va in vas:
        tgts = set(canon[va]["edges_va"])
        for c in canon[va]["edges_call"]:
            tgts |= sig_index.get(c, set())
        canon[va]["callees"] = tgts - {va}
    callers = defaultdict(set)
    for va in vas:
        for q in canon[va]["callees"]:
            callers[q].add(va)
    for va in vas:
        canon[va]["callers"] = callers.get(va, set())
    log("canon features done; rows with >=1 neighbour in full pop: "
        f"{sum(1 for va in vas if canon[va]['callees'] or canon[va]['callers'])}"
        f"/{len(vas)}")

    # ------------------------------------------- anchors + candidates
    feat_index = defaultdict(set)  # anchor key tuple -> fids
    for r in fns:
        for ks in r["feats"]:
            feat_index[P.parse_key(ks)].add(r["id"])
    row_anchors = {}  # va -> set of anchor key tuples (keys only;
    # stage 2 needs nothing but the key set for rare-key computation)
    row_cands = {}
    for va in vas:
        ad = A.row_anchors(ds[va]["canon_trace"])
        row_anchors[va] = set(ad)
        cands = defaultdict(set)
        for k in ad:
            for fid in feat_index.get(k, ()):
                cands[fid].add(k)
        row_cands[va] = {fid: sorted(A.key_str(k) for k in ks)
                         for fid, ks in cands.items()}
    log(f"anchor candidates done; total pairs "
        f"{sum(len(v) for v in row_cands.values())}")

    rust_df = Counter()
    for r in fns:
        for ks in r["feats"]:
            rust_df[ks] += 1
    name_index = defaultdict(set)
    for r in fns:
        name_index[A.squash(r["name"])].add(r["id"])
    suffix_index = defaultdict(set)
    for r in fns:
        nm = r["name"].lower()
        seg = nm.rsplit("_", 1)[-1]
        if seg != nm and 4 <= len(seg) <= 8 and \
                all(c in "0123456789abcdef" for c in seg):
            suffix_index[seg].add(r["id"])
        if 4 <= len(nm) <= 8 and \
                all(c in "0123456789abcdef" for c in nm):
            suffix_index[nm].add(r["id"])

    def va_suffix_fids(va):
        for ln in (8, 7, 6, 5, 4):
            out = suffix_index.get(va[8 - ln:], set())
            if out:
                return set(out)
        return set()

    gen_src = {}
    for va in vas:
        src = defaultdict(set)
        for fid in row_cands.get(va, {}):
            src[fid].add("anchor")
        sn = canon[va]["sig"]
        if sn:
            for fid in name_index.get(sn, ()):
                src[fid].add("signame")
        for fid in va_suffix_fids(va):
            src[fid].add("vasuffix")
        gen_src[va] = src
    log("generation sources done")

    # ------------------------------------------------------------ truth
    cal = P.load_calibration_locations()
    truth, cal_id, p1_pick = V2.load_truth(fns, cal)
    truth_in_pop = {va: t for va, t in truth.items() if va in ds}
    log(f"gold truth rows: {len(truth)} total, "
        f"{len(truth_in_pop)} inside target population, "
        f"fid-known {sum(1 for t in truth_in_pop.values() if t['fid'] is not None)}")
    # pilot neighbourhood (within the 593 calibration rows), from the
    # pilot's static stage artefact
    pilot_static = pickle.load(open(os.path.join(
        HERE, "index_v2_static.pkl"), "rb"))
    cal_nb = {}
    for va, c in pilot_static["canon"].items():
        cal_nb[va] = bool(c.get("callees") or c.get("callers"))

    # ----------------------- secondary truth: ledger port_location
    # file:line entries resolvable to exactly one fn under strict rules
    # (single location only; path suffix matches files of exactly one
    # distinct fn; the line falls inside that fn's span).
    loc_re = re.compile(r"^(.+\.rs):(\d+)$")
    g2 = {}
    file_text = {}
    span_cache = {}

    def spans_of(path):
        if path not in span_cache:
            if path not in file_text:
                try:
                    with open(path, encoding="utf-8",
                              errors="replace") as fh:
                        file_text[path] = fh.read()
                except OSError:
                    file_text[path] = None
            txt = file_text[path]
            span_cache[path] = (locate.all_fn_spans(txt)
                                if txt is not None else [])
        return span_cache[path]

    by_suffix = defaultdict(set)
    for r in fns:
        for p in r["files"]:
            by_suffix[p].add(r["id"])
    suffix_paths = defaultdict(set)
    for p in by_suffix:
        parts = p.split("/crates/")
        if len(parts) == 2:
            suffix_paths[parts[1]].add(p)
    n_loc_rows = 0
    for va in vas:
        pl = (ds[va].get("port_location") or "").strip()
        m = loc_re.match(pl)
        if not m:
            continue
        n_loc_rows += 1
        rel, line = m.group(1), int(m.group(2))
        paths = suffix_paths.get(rel, set())
        found = set()
        for p in paths:
            txt = file_text.get(p)
            if txt is None:
                spans_of(p)
                txt = file_text.get(p)
            if txt is None:
                continue
            off = 0
            for i, ln in enumerate(txt.splitlines(keepends=True), 1):
                if i == line:
                    break
                off += len(ln)
            for nm, s, e in spans_of(p):
                if s <= off < e:
                    h = V2.hashlib.sha1(
                        re.sub(r"\s+", " ", engine.strip_rust(
                            txt[s:e])).encode()).hexdigest()
                    fid = sig2fid.get((nm, h))
                    if fid is not None:
                        found.add(fid)
        if len(found) == 1:
            g2[va] = next(iter(found))
    log(f"port_location file:line rows {n_loc_rows}, "
        f"strictly resolved to one fn: {len(g2)}")

    # ---------------------------------------------------- rust feats
    wanted = set()
    for va in vas:
        wanted |= set(gen_src[va])
    wanted |= {t["fid"] for t in truth.values() if t["fid"] is not None}
    wanted |= set(g2.values())
    feats = V2.build_rust_feats(fns, wanted)
    call_names = set()
    for fid in wanted:
        if fid in feats:
            call_names |= set(feats[fid]["calls"])
    wanted2 = set()
    for nm in call_names:
        wanted2 |= name_index.get(nm, set())
    feats = V2.build_rust_feats(fns, wanted | wanted2)
    log(f"rust feats available for {len(feats)} fns")

    with open(os.path.join(HERE, "index_v2_fullpop_stage1.pkl"),
              "wb") as f:
        pickle.dump({"canon": canon, "gen_src": gen_src,
                     "row_cands": row_cands, "row_anchors": row_anchors,
                     "truth": truth, "cal_id": cal_id, "g2": g2,
                     "cal_nb": cal_nb}, f)
    log("stage 1 artefacts saved; next: index_v2_fullpop_run.py")


if __name__ == "__main__":
    main()
