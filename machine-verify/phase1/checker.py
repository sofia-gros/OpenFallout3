#!/usr/bin/env python3
"""Static checker v1 prototype.

Population: the 277 rows the calibration lane located (file + fn known,
ground-truth verdict known).  Signals:

  K1 const-missing-fn     distinctive canon constants (bit-exact keys,
                          canon df <= 20) absent from the Rust function
  K2 const-missing-fnfile same, but the whole containing file is the pool
  K3 read-width           canon S_BinRead size sequence vs Rust read_*
                          size sequence (both >= 1, sequences differ)
  K4 float-width          canon SIG says double-only / float-only while the
                          Rust fn uses only f32 / only f64 respectively
  K5 int-width            canon SIG uses 64-bit (or short) ints while the
                          Rust fn has no matching-width int type token

Measured against ground truth and cross-tabulated with engine v1's
verdicts (in particular its 13 false MISMATCH rows, CALIBRATION-REPORT §5).
"""
import csv
import os
import pickle
import re
import sys
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
sys.path.insert(0, MV)
sys.path.insert(0, HERE)
import anchors as A  # noqa: E402
import engine  # noqa: E402
import locate  # noqa: E402


def numeric_keys(text):
    """Bit-exact numeric constant keys of a code text (comments stripped)."""
    out = set()
    for m in A.NUMTOK_RE.finditer(engine.strip_rust(text)):
        tok = m.group(0)
        t = tok.replace("_", "")
        try:
            if t.lower().lstrip("-").startswith("0x"):
                out.add(("i", int(t, 16)))
            elif any(c in t for c in ".eE") and not t.lstrip("-").isdigit():
                out.add(A.float_key(float(t)))
            else:
                out.add(("i", int(t)))
        except ValueError:
            continue
    return out


def main():
    with open(os.path.join(HERE, "cal_anchors.pkl"), "rb") as f:
        cal_anchors = pickle.load(f)
    with open(os.path.join(HERE, "corpus_df.pkl"), "rb") as f:
        canon_df = pickle.load(f)

    ds = {}
    for r in csv.DictReader(open(os.path.join(MV, "dataset.tsv"),
                                 encoding="utf-8"), delimiter="\t"):
        ds.setdefault(locate.norm_va(r["va"]), r)

    cal = {}
    for fn_ in ("results.tsv", "results_extra.tsv"):
        for r in csv.DictReader(open(os.path.join(MV, fn_), encoding="utf-8"),
                                delimiter="\t"):
            va = locate.norm_va(r["va"])
            ent = cal.setdefault(va, {"ground_truth": "", "machine": "",
                                      "file": "", "fn": ""})
            if r.get("ground_truth"):
                ent["ground_truth"] = r["ground_truth"]
            if r.get("machine"):
                ent["machine"] = r["machine"]
            if r.get("fn"):
                ent["file"], ent["fn"] = r["file"], r["fn"]
    pop = {va: e for va, e in cal.items() if e["fn"]}
    print(f"population (calibration-located): {len(pop)}")
    print("ground truth:", Counter(e["ground_truth"] for e in pop.values()))

    file_pool = {}

    def pool(path):
        if path not in file_pool:
            with open(path, encoding="utf-8", errors="replace") as fh:
                file_pool[path] = numeric_keys(fh.read())
        return file_pool[path]

    out = []
    for va in sorted(pop):
        ent = pop[va]
        with open(ent["file"], encoding="utf-8", errors="replace") as fh:
            text = fh.read()
        nm, fn_text = locate.extract_fn(text, name=ent["fn"])
        if nm is None:
            continue
        trace = ds[va]["canon_trace"]
        fn_keys = numeric_keys(fn_text)
        strong = [k for k in cal_anchors[va]
                  if k[0] in ("f32", "f64", "i")
                  and canon_df.get(A.key_str(k), 0) <= 20
                  and canon_df.get(A.key_str(k), 0) > 0]
        miss_fn = [k for k in strong if k not in fn_keys]
        miss_file = [k for k in miss_fn if k not in pool(ent["file"])]
        canon = engine.parse_canon(trace)
        rust = engine.extract_rust(fn_text)
        k3 = bool(canon["read_sizes"] and rust["read_sizes"]
                  and canon["read_sizes"] != rust["read_sizes"])
        sig = trace.split(" ; ")[0]
        c_double = bool(re.search(r"\bdouble\b", sig))
        c_float = bool(re.search(r"\bfloat\b", sig))
        r_f32 = len(re.findall(r"\bf32\b", fn_text))
        r_f64 = len(re.findall(r"\bf64\b", fn_text))
        k4 = (c_double and not c_float and r_f64 == 0 and r_f32 > 0) or \
             (c_float and not c_double and r_f32 == 0 and r_f64 > 0)
        c_64 = ("long long" in sig) or ("__int64" in sig) or ("int64" in sig)
        c_short = bool(re.search(r"\bshort\b", sig))
        r_64 = bool(re.search(r"\b[ui]64\b|\b[ui]128\b", fn_text))
        r_16 = bool(re.search(r"\b[ui]16\b", fn_text))
        k5 = (c_64 and not r_64) or (c_short and not r_16)
        rec = {"va": va, "ground_truth": ent["ground_truth"],
               "engine": ent["machine"],
               "K1": int(bool(miss_fn)), "K2": int(bool(miss_file)),
               "K3": int(k3), "K4": int(k4), "K5": int(k5),
               "miss_fn": ",".join(A.key_str(k) for k in miss_fn[:6]),
               "miss_file": ",".join(A.key_str(k) for k in miss_file[:6]),
               "reads_c": "/".join(map(str, canon["read_sizes"])),
               "reads_r": "/".join(map(str, rust["read_sizes"]))}
        rec["ANY"] = int(any(rec[k] for k in ("K1", "K2", "K3", "K4", "K5")))
        rec["ANY_noK2"] = int(any(rec[k] for k in ("K1", "K3", "K4", "K5")))
        out.append(rec)

    fields = list(out[0].keys())
    with open(os.path.join(HERE, "checker_results.tsv"), "w",
              encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, fieldnames=fields, delimiter="\t")
        w.writeheader()
        w.writerows(out)

    mm = [r for r in out if r["ground_truth"] == "MISMATCH"]
    ps = [r for r in out if r["ground_truth"] == "PASS"]
    print(f"located with truth: MISMATCH {len(mm)}, PASS {len(ps)}")
    for sig in ("K1", "K2", "K3", "K4", "K5", "ANY", "ANY_noK2"):
        print(f"{sig}: recall on MISMATCH {sum(r[sig] for r in mm)}/{len(mm)}"
              f" ({sum(r[sig] for r in mm) / max(1, len(mm)):.0%}), "
              f"false alarms on PASS {sum(r[sig] for r in ps)}/{len(ps)}")
    eng_false = [r for r in out
                 if r["ground_truth"] == "PASS" and r["engine"] == "MISMATCH"]
    print(f"engine v1 false-MISMATCH rows in population: {len(eng_false)}")
    for r in eng_false:
        print(f"  {r['va']}: K1={r['K1']} K2={r['K2']} K3={r['K3']} "
              f"K4={r['K4']} K5={r['K5']} miss_fn={r['miss_fn']}")
    eng_det = [r for r in out if r["ground_truth"] == "MISMATCH"
               and r["engine"] == "MISMATCH"]
    print(f"engine v1 detected MISMATCH: {len(eng_det)}, of which checker ANY "
          f"{sum(r['ANY'] for r in eng_det)}, checker-only detections "
          f"{sum(1 for r in mm if r['ANY'] and r['engine'] != 'MISMATCH')}")


if __name__ == "__main__":
    main()
