#!/usr/bin/env python3
"""Calibration runner: machine verdicts vs known verdicts.

Sets:
  PASS240   - seeded random sample of ledger verdict=合格
  MISMATCH  - all ledger verdict=関数あるが中身が違う (294)
  RA104     - the 62 rows of ra-104/verdicts.tsv (ground truth for the
              current code = current ledger verdict; historical RA-104
              verdict kept as a column)
  SPECIAL   - 004f6b40 probe (ledger: 未実装; brief: PASS-quality impl)
Writes results.tsv and prints a summary. Read-only wrt the ledger.
"""
import csv
import os
import random
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
csv.field_size_limit(10 ** 9)
import engine
import locate

HERE = os.path.dirname(os.path.abspath(__file__))
DATASET = os.path.join(HERE, "dataset.tsv")
RA104 = os.path.expanduser("~/workspace/openfallout3/ra-104/verdicts.tsv")
OUT = os.path.join(HERE, "results.tsv")
SEED = 20261210

_file_const_cache = {}


def file_consts(path):
    if path not in _file_const_cache:
        with open(path, encoding="utf-8", errors="replace") as fh:
            _file_const_cache[path] = engine.extract_constants(
                engine.strip_rust(fh.read()))
    return _file_const_cache[path]


def run_row(row, set_name, ground_truth, extra_note=""):
    t0 = time.time()
    rec = {"va": row["va"], "set": set_name, "ground_truth": ground_truth,
           "machine": "", "how": "", "file": "", "fn": "", "fn_len": "",
           "seam": "", "hard": "", "soft": "", "note": extra_note,
           "canon_ev": "", "rust_ev": "", "kinds_equal": "",
           "consts_equal": "", "depth_diffs": "", "loops_c": "", "loops_r": "",
           "ifs_c": "", "ifs_r": "", "reads_c": "", "reads_r": "",
           "missing_cond": "", "secs": ""}
    res, how = locate.locate(row)
    rec["how"] = how
    if not res:
        rec["machine"] = "UNLOCATED"
        rec["secs"] = f"{time.time() - t0:.2f}"
        return rec
    path, name, text = res
    rec["file"] = path
    rec["fn"] = name
    rec["fn_len"] = len(text)
    canon = engine.parse_canon(row["canon_trace"])
    rust = engine.extract_rust(text)
    verdict, sig = engine.compare(canon, rust, file_consts(path))
    rec["machine"] = verdict
    rec["seam"] = "1" if sig["seam_style"] else "0"
    rec["hard"] = ",".join(sig["hard_signals"])
    rec["soft"] = ",".join(sig["soft_signals"])
    rec["canon_ev"] = sig["canon_events"]
    rec["rust_ev"] = sig["rust_events"]
    rec["kinds_equal"] = "1" if sig["kinds_equal"] else "0"
    rec["consts_equal"] = "1" if sig["consts_equal"] else "0"
    rec["depth_diffs"] = sig["depth_diffs"]
    rec["loops_c"] = sig["canon_loops"]
    rec["loops_r"] = sig["rust_loops"]
    rec["ifs_c"] = sig["canon_ifs"]
    rec["ifs_r"] = sig["rust_ifs"]
    rec["reads_c"] = "/".join(map(str, sig["canon_reads"]))
    rec["reads_r"] = "/".join(map(str, sig["rust_reads"]))
    rec["missing_cond"] = "/".join(f"{k[0]}:{k[1]}" for k in sig["missing_cond_consts"][:6])
    rec["kind_seq_ratio"] = f"{sig['kind_seq_ratio']:.3f}"
    rec["const_coverage"] = f"{sig['const_coverage']:.3f}"
    rec["ev_ratio"] = f"{sig['ev_ratio']:.2f}"
    rec["call_overlap"] = sig["call_overlap"]
    rec["canon_calls_named"] = sig["canon_calls_named"]
    rec["secs"] = f"{time.time() - t0:.2f}"
    return rec


def main():
    with open(DATASET, encoding="utf-8") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    byva = {locate.norm_va(r["va"]): r for r in rows}
    pass_rows = [r for r in rows if r["verdict"] == "合格"]
    mm_rows = [r for r in rows if r["verdict"] == "関数あるが中身が違う"]
    rng = random.Random(SEED)
    pass_sample = rng.sample(pass_rows, 240)

    ra104 = {}
    with open(RA104, encoding="utf-8") as f:
        for r in csv.DictReader(f, delimiter="\t"):
            ra104[r["addr"]] = r["verdict"]

    jobs = []
    for r in pass_sample:
        jobs.append((r, "PASS240", "PASS", ""))
    for r in mm_rows:
        note = "special:FLT_MAX" if r["va"] == "00ac5a20" else ""
        jobs.append((r, "MISMATCH", "MISMATCH", note))
    for va, hist in ra104.items():
        nva = locate.norm_va(va)
        if nva in byva:
            jobs.append((byva[nva], "RA104", byva[nva]["verdict"], f"ra104={hist}"))
    jobs.append((byva["004f6b40"], "SPECIAL", "PASS(per-brief)", "boundary-threshold"))

    out = []
    t_start = time.time()
    for i, (row, set_name, gt, note) in enumerate(jobs):
        gt_norm = {"合格": "PASS", "関数あるが中身が違う": "MISMATCH"}.get(gt, gt)
        rec = run_row(row, set_name, gt_norm, note)
        out.append(rec)
        if (i + 1) % 50 == 0:
            print(f"  {i + 1}/{len(jobs)} rows, {time.time() - t_start:.0f}s",
                  flush=True)
    total_secs = time.time() - t_start

    fields = ["va", "set", "ground_truth", "machine", "how", "file", "fn",
              "fn_len", "seam", "hard", "soft", "canon_ev", "rust_ev",
              "kinds_equal", "consts_equal", "depth_diffs", "loops_c",
              "loops_r", "ifs_c", "ifs_r", "reads_c", "reads_r",
              "missing_cond", "kind_seq_ratio", "const_coverage", "ev_ratio",
              "call_overlap", "canon_calls_named", "note", "secs"]
    with open(OUT, "w", encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, fieldnames=fields, delimiter="\t",
                           extrasaction="ignore")
        w.writeheader()
        w.writerows(out)
    print(f"total {len(out)} rows in {total_secs:.0f}s "
          f"({len(out) / total_secs * 3600:.0f} rows/hour incl. location)")
    from collections import Counter
    for set_name in ("PASS240", "MISMATCH", "RA104", "SPECIAL"):
        sub = [r for r in out if r["set"] == set_name]
        c = Counter(r["machine"] for r in sub)
        print(f"{set_name}: n={len(sub)} " +
              " ".join(f"{k}={v}" for k, v in sorted(c.items())))


if __name__ == "__main__":
    main()
