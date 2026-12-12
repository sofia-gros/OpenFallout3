#!/usr/bin/env python3
"""Phase-1 pilot: anchor-based location scoring, call-graph sandwiching,
and measurement against the calibration lane's known locations.

Tiers per row:
  UNIQUE  - exactly one qualifying candidate function
  SET     - two or more qualifying candidates (kept as a candidate set)
  WEAK    - candidates exist but none qualifies (not counted as located)
  NONE    - no candidate at all
After sandwiching, SET rows may be promoted to UNIQUE (marked sandwich=1).
"""
import csv
import hashlib
import math
import os
import pickle
import re
import sys
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
sys.path.insert(0, MV)
sys.path.insert(0, HERE)
import anchors as A  # noqa: E402
import engine  # noqa: E402
import locate  # noqa: E402


def parse_key(s):
    cls, rest = s.split(":", 1)
    if cls in ("f32", "f64", "g"):
        return (cls, int(rest, 16))
    if cls == "i":
        return ("i", int(rest))
    return (cls, rest)


def body_hash(text):
    return hashlib.sha1(
        re.sub(r"\s+", " ", engine.strip_rust(text)).encode()).hexdigest()


def load_calibration_locations():
    """va -> dict(set, ground_truth, file, fn) from the calibration lane."""
    out = {}
    for fn_ in ("results.tsv", "results_extra.tsv"):
        for r in csv.DictReader(open(os.path.join(MV, fn_), encoding="utf-8"),
                                delimiter="\t"):
            va = locate.norm_va(r["va"])
            ent = out.setdefault(va, {"sets": set(), "ground_truth": "",
                                      "file": "", "fn": ""})
            ent["sets"].add(r["set"])
            if r.get("ground_truth"):
                ent["ground_truth"] = r["ground_truth"]
            if r.get("fn"):
                ent["file"], ent["fn"] = r["file"], r["fn"]
    return out


def cal_fn_identity(ent):
    """(name, body hash) of the calibration lane's located function."""
    if not ent["fn"] or not os.path.isfile(ent["file"]):
        return (ent["fn"], None)
    with open(ent["file"], encoding="utf-8", errors="replace") as fh:
        text = fh.read()
    nm, out = locate.extract_fn(text, name=ent["fn"])
    if nm is None:
        return (ent["fn"], None)
    return (nm, body_hash(out))


SIG_RE = re.compile(r"SIG\s+(.+?)\s*\(")


def sig_name(trace):
    m = SIG_RE.search(trace or "")
    if not m:
        return None
    head = m.group(1).strip().split()
    if not head:
        return None
    name = head[-1].split("::")[-1].lstrip("*&")
    return A.squash(name) or None


FUN_EDGE_RE = re.compile(r"FUN_([0-9a-fA-F]{8})")


def canon_edges(trace):
    vas = {locate.norm_va(x) for x in FUN_EDGE_RE.findall(trace or "")}
    calls = {k[1] for k in A.row_anchors(trace) if k[0] == "c"}
    return vas, calls


def main():
    with open(os.path.join(HERE, "cal_anchors.pkl"), "rb") as f:
        cal_anchors = pickle.load(f)
    with open(os.path.join(HERE, "fns.pkl"), "rb") as f:
        fns = pickle.load(f)
    with open(os.path.join(HERE, "row_candidates.pkl"), "rb") as f:
        row_cands = pickle.load(f)
    with open(os.path.join(HERE, "corpus_df.pkl"), "rb") as f:
        canon_df = pickle.load(f)  # key_str -> df

    ds = {}
    for r in csv.DictReader(open(os.path.join(MV, "dataset.tsv"),
                                 encoding="utf-8"), delimiter="\t"):
        ds.setdefault(locate.norm_va(r["va"]), r)
    cal = load_calibration_locations()
    cal_ids = {va: cal_fn_identity(ent) for va, ent in cal.items() if ent["fn"]}

    # rust-side df per anchor key (over the extracted candidate universe)
    rust_df = Counter()
    for r in fns:
        for ks in r["feats"]:
            rust_df[ks] += 1
    fn_by_id = {r["id"]: r for r in fns}

    def cls_of(ks):
        return {"f32": "float", "f64": "float", "i": "int", "s": "string",
                "g": "global", "c": "call"}[ks.split(":", 1)[0]]

    def strong(ks):
        d = rust_df.get(ks, 0)
        if cls_of(ks) == "string":
            return d <= 20
        return d <= 8

    def score(va, fid, keys):
        return sum(1.0 / math.sqrt(max(1, rust_df.get(k, 1))) for k in keys)

    def evaluate(va, allowed_classes=None):
        """Return (tier, best_fid, ranked list) using only anchors whose
        class is in allowed_classes (None = all)."""
        ad = cal_anchors[va]
        ranked = []
        for fid, kss in row_cands.get(va, {}).items():
            keys = [k for k in kss
                    if allowed_classes is None or cls_of(k) in allowed_classes]
            if not keys:
                continue
            rec = fn_by_id[fid]
            if rec["is_test"]:
                continue
            sc = score(va, fid, keys)
            # qualification must not be gameable by generic anchors:
            # rare anchors qualify singly; combinations need bounded-df
            # anchors and a minimum idf mass
            qual = (any(strong(k) for k in keys)
                    or (sum(1 for k in keys if rust_df.get(k, 0) <= 300) >= 3
                        and sc >= 0.35)
                    or sum(1 for k in keys if rust_df.get(k, 0) <= 30) >= 2)
            ranked.append((fid, keys, sc, qual))
        ranked.sort(key=lambda x: -x[2])
        quals = [r for r in ranked if r[3]]
        if len(quals) == 1:
            return "UNIQUE", quals[0], ranked
        if len(quals) >= 2:
            return "SET", quals[0], ranked
        if ranked:
            return "WEAK", ranked[0], ranked
        return "NONE", None, ranked

    tiers = {}
    for va in cal:
        tier, best, ranked = evaluate(va)
        tiers[va] = {"tier": tier, "best": best, "ranked": ranked,
                     "sandwich": 0}

    # ---------------------------------------------------------- sandwich
    # seed locations: calibration + anchor UNIQUE
    seed = {}  # va -> (fn_name, hash)
    for va, (nm, h) in cal_ids.items():
        seed[va] = (nm, h)
    for va, t in tiers.items():
        if t["tier"] == "UNIQUE":
            rec = fn_by_id[t["best"][0]]
            seed[va] = (rec["name"], rec["hash"])
    # canon edges
    edges_va = {}
    edges_call = {}
    sig_index = defaultdict(set)
    for va in cal:
        trace = ds[va]["canon_trace"]
        vas, calls = canon_edges(trace)
        edges_va[va] = vas
        edges_call[va] = calls
        sn = sig_name(trace)
        if sn:
            sig_index[sn].add(va)
    callers = defaultdict(set)  # va -> rows that call it (by VA edge)
    for va, vas in edges_va.items():
        for q in vas:
            if q in cal:
                callers[q].add(va)

    fn_text_cache = {}

    def rust_calls(rec):
        """Call names (squashed) of a candidate Rust function, re-extracted
        from its representative file."""
        path = rec["files"][0]
        if path not in fn_text_cache:
            with open(path, encoding="utf-8", errors="replace") as fh:
                fn_text_cache[path] = fh.read()
        nm, out = locate.extract_fn(fn_text_cache[path], name=rec["name"])
        if nm is None:
            return set()
        info = engine.extract_rust(out)
        return {A.squash(c) for c in info["calls"]}

    def supported(va, rec):
        my_calls = rust_calls(rec)
        # outgoing: canon callee located, and candidate calls it / same file
        targets = set()
        for q in edges_va.get(va, ()):
            if q in seed:
                targets.add(q)
        for c in edges_call.get(va, ()):
            for q in sig_index.get(c, ()):
                if q in seed:
                    targets.add(q)
        for q in targets:
            nm, _h = seed[q]
            if A.squash(nm) in my_calls or nm == rec["name"]:
                return True
        # incoming: a located caller whose Rust body calls the candidate
        for p in callers.get(va, ()):
            if p in seed:
                # need p's rust fn record to get its calls: find via cal id
                prec = None
                for r in fns:
                    if (r["name"], r["hash"]) == seed[p]:
                        prec = r
                        break
                if prec is not None and A.squash(rec["name"]) in rust_calls(prec):
                    return True
        return False

    for _round in range(2):
        promoted = 0
        for va, t in tiers.items():
            if t["tier"] != "SET":
                continue
            quals = [r for r in t["ranked"] if r[3]]
            sup = [r for r in quals if supported(va, fn_by_id[r[0]])]
            if len(sup) == 1:
                t["tier"] = "UNIQUE"
                t["best"] = sup[0]
                t["sandwich"] = 1
                rec = fn_by_id[sup[0][0]]
                seed[va] = (rec["name"], rec["hash"])
                promoted += 1
        print(f"sandwich round {_round}: promoted {promoted}")
        if not promoted:
            break

    # ---------------------------------------------------------- measure
    rows_out = []
    disagree = []
    for va in sorted(cal):
        ent = cal[va]
        t = tiers[va]
        rec = fn_by_id[t["best"][0]] if t["best"] else None
        agree = ""
        if ent["fn"] and rec is not None and t["tier"] == "UNIQUE":
            cnm, ch = cal_ids.get(va, ("", None))
            if rec["name"] == cnm and (ch is None or rec["hash"] == ch):
                agree = "exact"
            elif rec["name"] == cnm:
                agree = "same-name"
            else:
                agree = "disagree"
                disagree.append(va)
        classes = Counter()
        if t["best"]:
            for k in t["best"][1]:
                classes[cls_of(k)] += 1
        rows_out.append({
            "va": va, "sets": "/".join(sorted(ent["sets"])),
            "ground_truth": ent["ground_truth"],
            "cal_located": 1 if ent["fn"] else 0,
            "cal_file": ent["file"], "cal_fn": ent["fn"],
            "tier": t["tier"], "sandwich": t["sandwich"],
            "anchor_file": rec["files"][0] if rec else "",
            "anchor_fn": rec["name"] if rec else "",
            "n_candidates": len(t["ranked"]),
            "n_qualifying": sum(1 for r in t["ranked"] if r[3]),
            "agree": agree,
            "matched_classes": ",".join(
                f"{c}:{n}" for c, n in sorted(classes.items())),
            "matched_keys": ",".join(t["best"][1]) if t["best"] else "",
        })
    fields = list(rows_out[0].keys())
    with open(os.path.join(HERE, "results_phase1.tsv"), "w",
              encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, fieldnames=fields, delimiter="\t")
        w.writeheader()
        w.writerows(rows_out)

    n = len(rows_out)
    cal_loc = sum(r["cal_located"] for r in rows_out)
    uniq = [r for r in rows_out if r["tier"] == "UNIQUE"]
    print(f"rows {n}, calibration located {cal_loc} ({cal_loc / n:.1%})")
    print(f"anchor UNIQUE {len(uniq)} ({len(uniq) / n:.1%}), "
          f"of which sandwich-promoted "
          f"{sum(r['sandwich'] for r in uniq)}")
    print("tiers:", Counter(r["tier"] for r in rows_out))
    both = [r for r in uniq if r["cal_located"]]
    print(f"UNIQUE & cal-located: {len(both)}, agree exact "
          f"{sum(1 for r in both if r['agree'] == 'exact')}, same-name "
          f"{sum(1 for r in both if r['agree'] == 'same-name')}, disagree "
          f"{sum(1 for r in both if r['agree'] == 'disagree')}")
    newloc = [r for r in uniq if not r["cal_located"]]
    print(f"UNIQUE & cal-UNLOCATED (newly located): {len(newloc)}")
    print("disagree VAs:", [r["va"] for r in both if r["agree"] == "disagree"])
    # per-set located rates
    for s in ("PASS240", "MISMATCH", "RA104", "SPECIAL"):
        sub = [r for r in rows_out if s in r["sets"].split("/")]
        if sub:
            print(f"{s}: n={len(sub)} cal {sum(r['cal_located'] for r in sub)}"
                  f" anchor-UNIQUE {sum(1 for r in sub if r['tier'] == 'UNIQUE')}"
                  f" SET {sum(1 for r in sub if r['tier'] == 'SET')}"
                  f" WEAK {sum(1 for r in sub if r['tier'] == 'WEAK')}"
                  f" NONE {sum(1 for r in sub if r['tier'] == 'NONE')}")
    # ablation: UNIQUE rate using a single anchor class only
    for cls in ("float", "int", "string", "global", "call"):
        c = 0
        for va in cal:
            tier, _b, _r = evaluate(va, {cls})
            if tier == "UNIQUE":
                c += 1
        print(f"ablation class-only {cls}: UNIQUE {c}")
    # contribution: classes present in best matches of UNIQUE rows
    contrib = Counter()
    for r in uniq:
        for part in r["matched_classes"].split(","):
            if part:
                contrib[part.split(":")[0]] += 1
    print("UNIQUE rows whose best match includes class:", dict(contrib))
    with open(os.path.join(HERE, "disagree.txt"), "w", encoding="utf-8") as f:
        f.write("\n".join(disagree))


if __name__ == "__main__":
    main()
