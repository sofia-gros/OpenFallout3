#!/usr/bin/env python3
"""Apply the *validated* extended candidate routes to the real
no-same-name-candidate population (696,382 declarations).

Validation summary (bench_cand / bench_score / bench_marker /
bench_joint):
  * va route: coverage is real (benchmark FUN_ recall 79.2%), and
    with unit agreement + signature corroboration the function at
    the embedded VA is the true def at the precision measured in
    bench_joint_results.json.  -> EMITTED (channel va+unit+sig).
  * vtab route: determination precision could not be confirmed
    (benchmark virtual stratum n=63; v1's vtab channel measurement
    was inside same-name candidate sets and does not transfer).
    -> candidates generated and counted, NOT emitted.
  * cg route: singleton precision measured at 11.8% -- bad.
    -> candidates generated and counted, NOT emitted.
  * LR determination over extended sets: on the benchmark its
    errors concentrated exactly in candidates proposed only by the
    new routes (va-only determinations 0/12), an adverse-selection
    artefact the benchmark cannot clear.  -> NOT used.

Emitted records mirror correspond_out.jsonl's schema, with
source "correspond-candgen-v2" and an extra "routes" field, so the
v2 increment is distinguishable from the v1 output.

Also emits absence_sample.jsonl: a deterministic ~1/200 sample of
declarations that remain candidate-less under ALL routes (name, va,
vtab, cg), for the definition-absence classification.
"""
import hashlib
import json
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bench_marker
import candgen
import common

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)


def main():
    corpus = common.Corpus().load()
    cg = candgen.CandGen(corpus)
    markers = json.load(open(os.path.join(MV, "oracle", "markers.json")))

    decls = [json.loads(l) for l in
             open(os.path.join(common.TYPEDB, "decl_methods.jsonl"))]
    unmatched = [d for d in decls if not d["matched"]]
    print("unmatched:", len(unmatched), flush=True)

    summary = Counter()
    out = open(os.path.join(HERE, "correspond2_out.jsonl"), "w")
    samp = open(os.path.join(HERE, "absence_sample.jsonl"), "w")
    vtab_cache = {}
    for i, d in enumerate(unmatched):
        identity, method = d["identity"], d["method"]
        if corpus.fn_by_name.get(method):
            continue  # v1 territory (has same-name candidates)
        summary["nocand_total"] += 1
        # --- candidate generation, all routes (coverage counting) ---
        s_va = candgen.route_va(corpus, method)
        if identity not in vtab_cache:
            vtab_cache[identity] = candgen.route_vtab(corpus, identity)
        s_vtab = vtab_cache[identity]
        pool = cg.cg_pool(identity)
        if s_va:
            summary["cand_va"] += 1
        if s_vtab:
            summary["cand_vtab"] += 1
        if pool:
            summary["cand_cg"] += 1
        if not (s_va or s_vtab or pool):
            summary["cand_none"] += 1
            h = int(hashlib.md5(f"{identity}|{method}".encode())
                    .hexdigest(), 16)
            if h % 200 == 0:
                samp.write(json.dumps(d, ensure_ascii=False) + "\n")
                summary["absence_sampled"] += 1
            continue
        # --- determination: va channel only (validated) ---
        if not s_va:
            summary["cand_but_no_va"] += 1
            continue
        va = next(iter(s_va))
        fn = corpus.functions[va]
        dinfo = corpus.decl_info.get((identity, method), {})
        ident_units = corpus.identities.get(identity, {}).get(
            "units", set())
        decl_units = dinfo.get("units", set()) | ident_units
        funits = {fn.get("unit")} | set(fn.get("def_units") or [])
        unit = bool(funits & decl_units)
        sig = common.sig_score(dinfo.get("sigs"), fn)
        # bench_joint cells: unit & sig-full = 99.78%; the partial-sig
        # slice (0.7 <= sig < 0.999) with unit is only 75.9% and the
        # no-unit slice is ~0-17% -> neither is emitted.
        if not unit:
            summary["va_no_unit"] += 1
            continue
        if sig < 0.999:
            summary["va_sig_partial"] += 1
            continue
        ms = bench_marker.marker_state(markers, va, method)
        f = common.features(corpus, identity, method, va)
        ev = {k: (round(v, 3) if isinstance(v, float) else v)
              for k, v in f.items() if v}
        ev["marker"] = ms
        # bench_joint: unit & sig-full & marker != name_match was
        # 4,189/4,189 = 100%; with name_match 5,034/5,054 = 99.60%.
        grade = "medium" if ms == "name_match" else "high"
        rec = {"identity": identity, "owner_name": d["owner_name"],
               "method": method, "def_va": va,
               "score": round(sig, 4), "margin": round(sig, 4),
               "confidence": "推定", "grade": grade,
               "channel": "va+unit+sig", "evidence": ev,
               "routes": ["va"],
               "source": "correspond-candgen-v2"}
        out.write(json.dumps(rec, ensure_ascii=False) + "\n")
        summary["determined"] += 1
        summary[f"determined_grade_{grade}"] += 1
        summary[f"determined_marker_{ms}"] += 1
        if (i + 1) % 100000 == 0:
            print(" ", i + 1, dict(summary), flush=True)
    out.close()
    samp.close()
    result = {"unmatched_total": len(unmatched),
              "summary": dict(summary)}
    with open(os.path.join(HERE, "apply2_summary.json"), "w") as fh:
        json.dump(result, fh, indent=1, ensure_ascii=False)
    print(json.dumps(result, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
