#!/usr/bin/env python3
"""Incremental coverage measurement for the reference-implementation
generator (owner instruction 2026-12-10 14:14: a full re-measurement
every time is not acceptable).

Idea: keep a per-row result cache. On a re-measurement, a row is
CARRIED OVER (previous result reused, not re-executed) only when all
of these hold:

  * the cached result is a generation success, and
  * the fingerprint of every generator file the row's generation
    depended on is unchanged (per-file SHA-256, recorded per row), and
  * the row is not part of the fixed regression sample.

Everything else is re-executed: all previous failures, all successes
whose dependency fingerprints changed, and the regression sample
(seed 42 over the gen2 baseline: 8 baseline-ok + 22 baseline-fail
rows, the same selection as sample_check.py). If a sample row that
previously succeeded regresses, the run escalates: ALL cached
successes are re-executed in the same run (the fingerprint model
must have missed a dependency).

Dependency sets are deliberately coarse but principled:
  * every transpiled row depends on gen.py / cpp.py / decl.py /
    emit.py / extract.py;
  * + cfg.py when the CFG fallback fired (Emitter.used flag "cfg");
  * + defindex.py / demangle.py when cross-unit or method-extern
    resolution fired (Emitter.used flag "extern");
  * S-template rows depend on gen.py / emit.py / extract.py.
Rows seeded from a plain coverage.py run (no dependency data) are
recorded with deps = ALL generator files, so any later change
invalidates them exactly once, after which they carry precise deps.

Cache format (JSON, reusable by other lanes / generator copies --
only the generator directory differs):

  {"version": 1, "kind": "coverage-cache",
   "rows": {"<va>|<unit>": {"ok": bool, "cls": str|null,
     "bucket": str|null, "reason": str|null, "secs": float,
     "deps": [file, ...], "fp": {file: sha256[:12], ...}}}}

Usage:
  coverage_inc.py remaining [--cache PATH] [--seed-from JSONL]
                  [--gen-dir DIR] [--out PATH]
  --seed-from: build/refresh cache entries from a coverage.py JSONL
               (entries get deps=all files, fp=current hashes)
"""
import argparse
import hashlib
import json
import os
import random
import sys
import time
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gen  # noqa: E402
import coverage  # noqa: E402
from emit import GenFail  # noqa: E402
from cpp import ParseError  # noqa: E402

GEN_FILES = ["gen.py", "cpp.py", "decl.py", "emit.py", "cfg.py",
             "defindex.py", "demangle.py", "extract.py"]
BASE_DEPS = ["gen.py", "cpp.py", "decl.py", "emit.py", "extract.py"]
S_DEPS = ["gen.py", "emit.py", "extract.py"]


def file_hashes(gen_dir):
    out = {}
    for f in GEN_FILES:
        p = os.path.join(gen_dir, f)
        if os.path.exists(p):
            with open(p, "rb") as fh:
                out[f] = hashlib.sha256(fh.read()).hexdigest()[:12]
    return out


def attempt_with_deps(unit_rel, va_hex, img):
    """coverage.attempt + the dependency set actually exercised."""
    t0 = time.perf_counter()
    s_reason = None
    try:
        kind, params = gen.try_s_template(unit_rel, va_hex, img)
        _rust = gen.emit_s_rust(va_hex, kind, params)
        return {"ok": True, "path": "S", "cls": "S",
                "secs": time.perf_counter() - t0, "deps": list(S_DEPS)}
    except GenFail as e:
        s_reason = str(e)
    except Exception as e:  # noqa: BLE001
        s_reason = "EXC %s: %s" % (type(e).__name__, e)
    try:
        _rust, em, tinfo = gen.transpile_target(unit_rel, va_hex, img)
        fn = tinfo["entry"]

        def is_struct_t(t):
            return t is not None and t[0] == "struct"

        has_struct = is_struct_t(fn["ret"]) or \
            any(is_struct_t(p[0]) for p in fn["params"])
        cls = "M" if tinfo["kind"] != "free" else \
            ("GEN" if has_struct else "FQ")
        deps = list(BASE_DEPS)
        used = getattr(em, "used", set())
        if "cfg" in used:
            deps.append("cfg.py")
        if "extern" in used:
            deps += ["defindex.py", "demangle.py"]
        return {"ok": True, "path": "T", "cls": cls, "kind": tinfo["kind"],
                "secs": time.perf_counter() - t0, "deps": deps}
    except (GenFail, ParseError) as e:
        r = str(e)
        return {"ok": False, "reason": r, "bucket": coverage.bucket_reason(r),
                "s_reason": s_reason, "secs": time.perf_counter() - t0,
                "deps": list(BASE_DEPS)}
    except Exception as e:  # noqa: BLE001
        r = "EXC %s: %s" % (type(e).__name__, e)
        return {"ok": False, "reason": r, "bucket": "内部エラー",
                "s_reason": s_reason, "secs": time.perf_counter() - t0,
                "deps": list(BASE_DEPS)}


def sample_keys(baseline_path):
    """The fixed regression sample: seed 42, 8 baseline-ok + 22
    baseline-fail rows from the gen2 baseline measurement."""
    rows = [json.loads(l) for l in open(baseline_path, encoding="utf-8")]
    ok_rows = [r for r in rows if r.get("ok")]
    fail_rows = [r for r in rows if not r.get("ok")]
    rng = random.Random(42)
    sel = rng.sample(ok_rows, 8) + rng.sample(fail_rows, 22)
    return {"%s|%s" % (r["va"], r["unit"]) for r in sel}, \
        {"%s|%s" % (r["va"], r["unit"]) for r in ok_rows}


def load_cache(path):
    if os.path.exists(path):
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
        if data.get("kind") == "coverage-cache":
            return data
    return {"version": 1, "kind": "coverage-cache", "rows": {}}


def seed_from_jsonl(cache, jsonl_path, hashes):
    n = 0
    for line in open(jsonl_path, encoding="utf-8"):
        r = json.loads(line)
        key = "%s|%s" % (r["va"], r["unit"])
        cache["rows"][key] = {
            "ok": bool(r.get("ok")), "cls": r.get("cls"),
            "bucket": r.get("bucket"), "reason": r.get("reason"),
            "secs": r.get("secs", 0.0), "deps": list(hashes.keys()),
            "fp": dict(hashes)}
        n += 1
    return n


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("pop")
    ap.add_argument("--cache", default=os.path.join(HERE, "out",
                                                    "coverage_cache.json"))
    ap.add_argument("--seed-from", default=None)
    ap.add_argument("--gen-dir", default=HERE)
    ap.add_argument("--out", default=None)
    ap.add_argument("--baseline", default=os.path.join(
        HERE, "out", "coverage_baseline.jsonl"))
    ap.add_argument("--seed-only", action="store_true",
                    help="only build/refresh the cache from --seed-from")
    args = ap.parse_args()

    hashes = file_hashes(args.gen_dir)
    cache = load_cache(args.cache)
    if args.seed_from:
        n = seed_from_jsonl(cache, args.seed_from, hashes)
        print("seeded %d rows from %s" % (n, args.seed_from), flush=True)
        with open(args.cache, "w", encoding="utf-8") as f:
            json.dump(cache, f, ensure_ascii=False)
    if args.seed_only:
        return

    rows = coverage.POPS[args.pop]()
    skeys, baseline_ok_keys = sample_keys(args.baseline)
    img = coverage.img

    def carryable(key):
        ent = cache["rows"].get(key)
        if ent is None or not ent["ok"] or key in skeys:
            return False
        return all(ent["fp"].get(f) == hashes.get(f) for f in ent["deps"])

    outpath = args.out or os.path.join(
        HERE, "out", "coverage_%s_inc.jsonl" % args.pop)
    results = {}
    carried = 0
    rerun = 0
    t_start = time.perf_counter()
    with open(outpath, "w", encoding="utf-8") as out:
        for i, row in enumerate(rows):
            key = "%s|%s" % (row["va"], row["unit"])
            if carryable(key):
                ent = cache["rows"][key]
                rec = dict(row)
                rec.update({"ok": True, "cls": ent["cls"], "path": "cache",
                            "secs": 0.0, "carried": True})
                carried += 1
            else:
                res = attempt_with_deps(row["unit"], row["va"], img)
                rec = dict(row)
                rec.update(res)
                rec.pop("deps", None)
                rerun += 1
                cache["rows"][key] = {
                    "ok": bool(res.get("ok")), "cls": res.get("cls"),
                    "bucket": res.get("bucket"), "reason": res.get("reason"),
                    "secs": res["secs"], "deps": res["deps"],
                    "fp": {f: hashes[f] for f in res["deps"]
                           if f in hashes}}
            results[key] = rec
            out.write(json.dumps(rec, ensure_ascii=False) + "\n")
            if (i + 1) % 500 == 0:
                print("[%s] %d/%d carried=%d rerun=%d elapsed=%.0fs"
                      % (args.pop, i + 1, len(rows), carried, rerun,
                         time.perf_counter() - t_start), flush=True)

    # regression escalation: a sample row that was a success (in the
    # pre-run cache or the baseline) and now fails invalidates the
    # fingerprint model -> re-execute every remaining carried success.
    regressed = [k for k in skeys
                 if k in baseline_ok_keys and k in results
                 and not results[k]["ok"]]
    escalated = 0
    if regressed:
        print("SAMPLE REGRESSION on %s -> escalating to full success "
              "re-measurement" % (", ".join(sorted(regressed))), flush=True)
        with open(outpath, "w", encoding="utf-8") as out:
            for row in rows:
                key = "%s|%s" % (row["va"], row["unit"])
                rec = results[key]
                if rec.get("carried"):
                    res = attempt_with_deps(row["unit"], row["va"], img)
                    rec = dict(row)
                    rec.update(res)
                    rec.pop("deps", None)
                    escalated += 1
                    cache["rows"][key] = {
                        "ok": bool(res.get("ok")), "cls": res.get("cls"),
                        "bucket": res.get("bucket"),
                        "reason": res.get("reason"), "secs": res["secs"],
                        "deps": res["deps"],
                        "fp": {f: hashes[f] for f in res["deps"]
                               if f in hashes}}
                    results[key] = rec
                out.write(json.dumps(results[key], ensure_ascii=False) + "\n")

    with open(args.cache, "w", encoding="utf-8") as f:
        json.dump(cache, f, ensure_ascii=False)
    ok_by_cls = Counter(r["cls"] for r in results.values() if r["ok"])
    fail_by_bucket = Counter(r.get("bucket") for r in results.values()
                             if not r["ok"])
    wall = time.perf_counter() - t_start
    print("== %s (incremental): rows=%d ok=%s fail=%s carried=%d "
          "rerun=%d escalated=%d wall=%.1fs"
          % (args.pop, len(rows), dict(ok_by_cls), dict(fail_by_bucket),
             carried, rerun, escalated, wall), flush=True)


if __name__ == "__main__":
    main()
