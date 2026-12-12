#!/usr/bin/env python3
"""Stage 1+2 of the pilot: build the Rust function feature index over the
whole VM port corpus, then compute per-row anchor candidates.

Design history (all three discarded designs are recorded in the report):
  1. rg -o enumeration of anchor spellings  -> drowned in match volume
  2. rg -l with boundary regexes            -> far too slow (2,415 patterns)
  3. rg -l fixed strings (+word boundaries) -> generic spellings
     ('reference', 'string', 'state', ...) hit ~95% of all files; canon-side
     document frequency is the wrong distinctiveness measure for them.
Final design: no text pre-filter at all.  Every .rs file in the corpus is
content-hash deduplicated (the 488 draft trees are mostly copies), every
distinct function is feature-extracted once, and candidates are computed
by exact value matching.  The Rust-side document frequency that falls out
of the index is the correct distinctiveness weight.

Outputs (in this folder):
  fns.pkl            - extracted Rust functions with feature key sets
  row_candidates.pkl - va -> {fn_id: [matched anchor keys]}
"""
import hashlib
import os
import pickle
import re
import sys
import time
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
sys.path.insert(0, MV)
sys.path.insert(0, HERE)
import anchors as A  # noqa: E402
import engine  # noqa: E402
import locate  # noqa: E402

ROOTS = [os.path.expanduser("~/workspace/openfallout3/vm-drafts"),
         os.path.expanduser("~/workspace/openfallout3/audit/port")]
MAX_FILE = 2_000_000


def load_cal():
    import csv
    ds = list(csv.DictReader(open(os.path.join(MV, "dataset.tsv"),
                                  encoding="utf-8"), delimiter="\t"))
    byva = {}
    for r in ds:
        byva.setdefault(locate.norm_va(r["va"]), r)
    vas = []
    for fn in ("results.tsv", "results_extra.tsv"):
        for r in csv.DictReader(open(os.path.join(MV, fn), encoding="utf-8"),
                                delimiter="\t"):
            v = locate.norm_va(r["va"])
            if v not in vas:
                vas.append(v)
    return ds, byva, vas


def enumerate_files():
    out = []
    for root in ROOTS:
        for dirpath, dirnames, filenames in os.walk(root):
            if "/target" in dirpath:
                dirnames[:] = []
                continue
            dirnames[:] = [d for d in dirnames if d != "target"]
            for fn in filenames:
                if fn.endswith(".rs"):
                    out.append(os.path.join(dirpath, fn))
    return out


def fn_features(raw_text, span_start, span_end, doc_window):
    """Feature anchor-key set of one Rust function.
    Numeric constants: value-based, from the comment-stripped body.
    Strings / globals / calls: from raw text (body + doc window)."""
    body = raw_text[span_start:span_end]
    feats = set()
    stripped = engine.strip_rust(body)
    for m in A.NUMTOK_RE.finditer(stripped):
        tok = m.group(0)
        t = tok.replace("_", "")
        try:
            if t.lower().lstrip("-").startswith("0x"):
                v = int(t, 16)
                if abs(v) >= 0x10:
                    feats.add(("i", v))
            elif any(c in t for c in ".eE") and not t.lstrip("-").isdigit():
                feats.add(A.float_key(float(t)))
            else:
                v = int(t)
                if abs(v) >= 0x10:
                    feats.add(("i", v))
        except ValueError:
            continue
    raw = doc_window + body
    for s in A.string_anchors(raw):
        feats.add(("s", s))
    for a in A.global_anchors(raw):
        feats.add(("g", a))
    for sq in A.call_anchors(body):
        feats.add(("c", sq))
    return feats


def extract_file_fns(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            text = fh.read()
    except OSError:
        return []
    out = []
    for name, s, e in locate.all_fn_spans(text):
        body = text[s:e]
        h = hashlib.sha1(
            re.sub(r"\s+", " ", engine.strip_rust(body)).encode()).hexdigest()
        doc = text[max(0, s - 800):s]
        feats = fn_features(text, s, e, doc)
        out.append({"name": name, "file": path, "hash": h,
                    "feats": feats, "len": e - s,
                    "is_test": name.startswith("test") or "/tests/" in path})
    return out


def main():
    ds, byva, calvas = load_cal()
    with open(os.path.join(HERE, "cal_anchors.pkl"), "rb") as f:
        cal_anchors = pickle.load(f)

    t0 = time.time()
    all_files = enumerate_files()
    print(f"corpus .rs files: {len(all_files)}", flush=True)
    seen_content = {}
    uniq_files = []
    skipped_big = 0
    for path in all_files:
        try:
            if os.path.getsize(path) > MAX_FILE:
                skipped_big += 1
                continue
            with open(path, "rb") as fh:
                ch = hashlib.sha1(fh.read()).hexdigest()
        except OSError:
            continue
        if ch in seen_content:
            seen_content[ch].append(path)
        else:
            seen_content[ch] = [path]
            uniq_files.append(path)
    print(f"distinct contents: {len(uniq_files)} (skipped >2MB: "
          f"{skipped_big}), hash pass {time.time() - t0:.0f}s", flush=True)

    t0 = time.time()
    fns = []
    fn_id_by_sig = {}
    for i, path in enumerate(uniq_files):
        for rec in extract_file_fns(path):
            sig = (rec["name"], rec["hash"])
            if sig in fn_id_by_sig:
                fn_id_by_sig[sig]["files"].append(path)
                continue
            rec["files"] = [path]
            rec["id"] = len(fns)
            fn_id_by_sig[sig] = rec
            fns.append(rec)
        if (i + 1) % 4000 == 0:
            print(f"  files {i + 1}/{len(uniq_files)}, fns {len(fns)}, "
                  f"{time.time() - t0:.0f}s", flush=True)
    path2all = {}
    for paths in seen_content.values():
        for p in paths:
            path2all[p] = paths
    for rec in fns:
        allp = []
        for p in rec["files"]:
            allp.extend(path2all.get(p, [p]))
        rec["files"] = sorted(set(allp))
    print(f"fn extraction: {time.time() - t0:.0f}s, distinct fns: {len(fns)}",
          flush=True)
    with open(os.path.join(HERE, "fns.pkl"), "wb") as f:
        pickle.dump([{**r, "feats": [A.key_str(k) for k in r["feats"]]}
                     for r in fns], f)

    feat_index = defaultdict(set)
    for r in fns:
        for k in r["feats"]:
            feat_index[k].add(r["id"])
    row_cands = {}
    for va in calvas:
        cands = defaultdict(set)
        for k in cal_anchors[va]:
            for fid in feat_index.get(k, ()):
                cands[fid].add(k)
        row_cands[va] = {fid: sorted(A.key_str(k) for k in ks)
                         for fid, ks in cands.items()}
    with open(os.path.join(HERE, "row_candidates.pkl"), "wb") as f:
        pickle.dump(row_cands, f)
    n_with = sum(1 for v in row_cands.values() if v)
    print(f"rows with >=1 candidate fn: {n_with}/{len(calvas)}", flush=True)


if __name__ == "__main__":
    main()
