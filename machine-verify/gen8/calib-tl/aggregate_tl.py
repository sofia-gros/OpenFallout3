#!/usr/bin/env python3
"""Aggregate calib-tl verdicts into the report numbers.

Combines every exclusion stage with the differ verdicts and computes:
  - judged rows/cases by verdict (PASS / EXC-ONLY / DIFF / UNEXECUTED)
  - the stratified population estimate over the 1,315 products
    (strata = kind x return class from sample.json; each stratum's
    judged agreement rate re-weighted by its population share;
    strata with no judged rows are reported as uncovered share)
  - a conservative bound (unjudged rows counted as not-agreeing)
  - breakdowns by kind, return class and construct

Inputs (calib-tl/): sample.json, regen/manifest.jsonl,
verdicts_tl.jsonl, skipped_m.jsonl, crate_rows.json,
excluded_compile.json (optional), screen_m.jsonl
Output: aggregate.json + printed summary.
"""
import json
import math
import os
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))


def load_jsonl(path):
    out = {}
    if os.path.exists(path):
        for l in open(path):
            r = json.loads(l)
            out[r["va"]] = r
    return out


def main():
    sample = json.load(open(os.path.join(HERE, "sample.json")))
    rows = sample["rows"]
    manifest = load_jsonl(os.path.join(HERE, "regen", "manifest.jsonl"))
    verdicts = load_jsonl(os.path.join(HERE, "verdicts_tl.jsonl"))
    skipped_m = load_jsonl(os.path.join(HERE, "skipped_m.jsonl"))
    screen = load_jsonl(os.path.join(HERE, "screen_m.jsonl"))
    crate_rows = {}
    crp = os.path.join(HERE, "crate_rows.json")
    if os.path.exists(crp):
        crate_rows = json.load(open(crp))
    compile_excl = {}
    cep = os.path.join(HERE, "excluded_compile.json")
    if os.path.exists(cep):
        compile_excl = json.load(open(cep))

    final = {}
    for r in rows:
        va = r["va"]
        m = manifest.get(va)
        if m is None:
            final[va] = ("UNJUDGED", "regen missing")
            continue
        if m["regen"] != "ok":
            final[va] = ("UNJUDGED", "regen failed: %s" % m.get("reason"))
            continue
        if m.get("adapter") != "ok":
            final[va] = ("UNJUDGED", "adapter failed")
            continue
        if va in compile_excl:
            final[va] = ("UNJUDGED", "rust compile: %s" % compile_excl[va])
            continue
        if va in skipped_m:
            final[va] = ("UNJUDGED", "method gate: %s" % skipped_m[va]["why"])
            continue
        v = verdicts.get(va)
        if v is None:
            final[va] = ("UNJUDGED", "no differ verdict")
            continue
        final[va] = (v["verdict"], "")

    judged = {va: v for va, (v, _w) in final.items()
              if v in ("PASS", "EXC-ONLY", "DIFF")}
    agree = {va for va, (v, _w) in final.items()
             if v in ("PASS", "EXC-ONLY")}
    passonly = {va for va, (v, _w) in final.items() if v == "PASS"}

    # stratified estimate: stratum = kind x ret_class (sample design)
    strata = defaultdict(lambda: {"pop": 0, "sample": 0, "judged": 0,
                                  "agree": 0, "pass": 0})
    for r in rows:
        s = strata[(r["kind"], r["ret_class"])]
        s["sample"] += 1
        s["pop"] = r["stratum_pop"]
        v = final[r["va"]][0]
        if v in ("PASS", "EXC-ONLY", "DIFF"):
            s["judged"] += 1
        if v in ("PASS", "EXC-ONLY"):
            s["agree"] += 1
        if v == "PASS":
            s["pass"] += 1
    total_pop = sample["pop"]
    est_agree = 0.0
    est_pass = 0.0
    var = 0.0
    covered_pop = 0
    for (kind, rc), s in sorted(strata.items()):
        if s["judged"]:
            w = s["pop"] / total_pop
            p = s["agree"] / s["judged"]
            est_agree += w * p
            est_pass += w * (s["pass"] / s["judged"])
            covered_pop += s["pop"]
            # stratified variance (with fpc ignored, conservative)
            var += (w ** 2) * p * (1 - p) / s["judged"]
    se = math.sqrt(var)
    out = {
        "population_products": total_pop,
        "sample_rows": len(rows),
        "final_counts": dict(Counter(v for v, _ in final.values())),
        "unjudged_reasons": dict(Counter(w for v, w in final.values()
                                         if v == "UNJUDGED")),
        "judged_rows": len(judged),
        "agree_rows": len(agree),
        "pass_rows": len(passonly),
        "raw_agree_rate_judged": (len(agree) / len(judged)) if judged else None,
        "raw_pass_rate_judged": (len(passonly) / len(judged)) if judged else None,
        "est_agree_weighted": est_agree,
        "est_pass_weighted": est_pass,
        "est_agree_se": se,
        "est_agree_ci95": [est_agree - 1.96 * se, est_agree + 1.96 * se],
        "covered_population": covered_pop,
        "conservative_agree_bound": est_agree * covered_pop / total_pop,
        "strata": {"%s/%s" % k: v for k, v in sorted(strata.items())},
        "byte_match": dict(Counter(
            str(m.get("byte_match")) for m in manifest.values()
            if m["regen"] == "ok")),
        "cases": {
            "total": sum(v["n_cases"] for v in verdicts.values()),
            "canon_exc": sum(v["n_canon_exc"] for v in verdicts.values()),
            "unexecuted": sum(v["n_unexecuted"] for v in verdicts.values()),
        },
        "by_kind": {},
        "by_ret_class": {},
        "by_construct": {},
    }
    by_kind = defaultdict(Counter)
    by_rc = defaultdict(Counter)
    by_con = defaultdict(Counter)
    sample_by_va = {r["va"]: r for r in rows}
    for va, (v, _w) in final.items():
        r = sample_by_va[va]
        by_kind[r["kind"]][v] += 1
        by_rc[r["ret_class"]][v] += 1
        for c in r["constructs"] or ["(none)"]:
            by_con[c][v] += 1
    out["by_kind"] = {k: dict(v) for k, v in sorted(by_kind.items())}
    out["by_ret_class"] = {k: dict(v) for k, v in sorted(by_rc.items())}
    out["by_construct"] = {k: dict(v) for k, v in sorted(by_con.items())}
    json.dump(out, open(os.path.join(HERE, "aggregate.json"), "w"),
              ensure_ascii=False, indent=1)
    print(json.dumps({k: out[k] for k in
                      ("final_counts", "judged_rows", "agree_rows",
                       "raw_agree_rate_judged", "est_agree_weighted",
                       "est_agree_ci95", "covered_population",
                       "conservative_agree_bound", "cases")},
                     ensure_ascii=False, indent=1))
    print("unjudged reasons:", out["unjudged_reasons"])


if __name__ == "__main__":
    main()
