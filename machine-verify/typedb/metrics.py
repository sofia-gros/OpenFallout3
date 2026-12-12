#!/usr/bin/env python3
"""Stage 8: aggregate DB metrics (the lane's headline numbers).

Joins census / functions / resolve / methods stats and measures the
17,396-row generator population against the DB: for each row VA, is
its owner identity determined? Also unit-level: how many canon units
have all their population rows' owners resolved.

Output: metrics.json + printed summary.
"""
import json
import os
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)


def load_json(name):
    p = os.path.join(HERE, name)
    return json.load(open(p)) if os.path.exists(p) else {}


def load_jsonl(name):
    return [json.loads(l) for l in open(os.path.join(HERE, name))]


def main():
    census = load_json("census_stats.json")
    fstats = load_json("functions_stats.json")
    rstats = load_json("resolve_stats.json")
    mstats = load_json("methods_stats.json")
    hstats = load_json("header_stats.json")
    names = {r["name"]: r for r in load_jsonl("names.jsonl")}
    methods = {r["va"]: r for r in load_jsonl("methods.jsonl")}
    functions = {r["va"]: r for r in load_jsonl("functions.jsonl")}

    out = {"census": census, "functions": fstats, "types": rstats,
           "methods": mstats, "header": hstats}

    n_names = rstats.get("names", 0)
    st = rstats.get("status", {})
    out["type_resolution"] = {
        "names_total": n_names,
        "resolved_unique": st.get("resolved_unique", 0),
        "resolved_merged": st.get("resolved_merged", 0),
        "split": st.get("split", 0),
        "decl_only": st.get("decl_only", 0),
        "unresolved": st.get("unresolved", 0),
        "rate_determined": (
            st.get("resolved_unique", 0) / n_names if n_names else 0),
        "rate_resolved_incl_inferred": (
            (st.get("resolved_unique", 0) + st.get("resolved_merged", 0))
            / n_names if n_names else 0),
        "identities_total": rstats.get("identities", 0),
        "defs_total": rstats.get("defs_total", 0),
        "defs_laid_rate": (
            rstats.get("defs_laid", 0) / rstats.get("defs_total", 1)),
    }

    # population rows (17,396) against the DB
    pop = [json.loads(l) for l in open(
        os.path.join(MV, "gen2", "out", "coverage_remaining.jsonl"))]
    pc = Counter()
    for row in pop:
        va = row["va"].lower().zfill(8)
        fn = functions.get(va)
        pc["rows"] += 1
        if fn is None:
            pc["va_not_in_functions"] += 1
            continue
        if fn.get("kind") in ("method", "ctor", "dtor", "operator"):
            pc["member_rows"] += 1
            m = methods.get(va)
            if m and m.get("identity"):
                pc["member_owner_identity_determined"] += 1
            elif m and m.get("candidates"):
                pc["member_owner_split_candidates"] += 1
            else:
                pc["member_owner_unresolved"] += 1
        else:
            pc["free_rows"] += 1
        if fn.get("cc"):
            pc["cc_determined"] += 1
        if fn.get("def_units"):
            pc["def_unit_known"] += 1
    out["population"] = dict(pc)
    with open(os.path.join(HERE, "metrics.json"), "w") as f:
        json.dump(out, f, indent=1, ensure_ascii=False)
    print(json.dumps(out, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
