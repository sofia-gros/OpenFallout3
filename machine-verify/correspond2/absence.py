#!/usr/bin/env python3
"""Definition-absence classification for declarations that stayed
candidate-less under every route (absence_sample.jsonl, a ~1/200
deterministic sample of that population, produced by apply2.py).

For each sampled declaration (identity I, owner name, method M),
look for any trace of a definition of M in the canon text itself:

  body_decl        types.jsonl: the declaration entry itself carries
                   a body (defined inside the class view)
  defscan_name     oracle/defscan.json (definition sites over all
                   1,712 canon units) contains the name M at all
  defscan_owner    a defscan site for M whose owner == owner_name
  census_any_kind  functions.jsonl has a def named M of ANY kind
                   (the candidate routes only saw member kinds)
  marker_hit       (FUN_ only) markers.json has the embedded VA
  marker_name      a marker site at that VA named M

Category A (definition exists in some form -- a correspondence
problem, not an absence): body_decl or defscan_name or
census_any_kind or marker_name.
Category B (indication of definition absence): none of the above.
"Indication" is deliberate wording: the sources are censuses of the
canon text, so B means *no definition trace in the canon text*, not
a proof about the original binary.
"""
import json
import os
import sys
from collections import Counter, defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                "..", "correspond"))
import common

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)


def main():
    sample = [json.loads(l) for l in
              open(os.path.join(HERE, "absence_sample.jsonl"))]
    print("sample:", len(sample))
    idents = {r["identity"] for r in sample}
    owners = {r["owner_name"] for r in sample}

    defscan = json.load(open(os.path.join(MV, "oracle",
                                          "defscan.json")))
    markers = json.load(open(os.path.join(MV, "oracle",
                                          "markers.json")))
    census_names = Counter()
    for fn in common._jsonl(os.path.join(common.TYPEDB,
                                         "functions.jsonl")):
        if fn.get("name"):
            census_names[fn["name"]] += 1

    body_decl = {}
    for t in common._jsonl(os.path.join(common.TYPEDB,
                                        "types.jsonl")):
        if t["id"] not in idents:
            continue
        for mname, info in (t.get("methods") or {}).items():
            if info.get("body"):
                body_decl[(t["id"], mname)] = True

    parsed_body = set()   # (owner_name, method) defined with a body
    for r in common._jsonl(os.path.join(common.TYPEDB,
                                        "defs_parsed.jsonl")):
        if r["name"] not in owners:
            continue
        for mname, sigs in (r.get("methods") or {}).items():
            if any(s.get("body") for s in sigs):
                parsed_body.add((r["name"], mname))

    rows = []
    for r in sample:
        ident, owner, method = r["identity"], r["owner_name"], \
            r["method"]
        ev = {}
        ev["body_decl"] = bool(body_decl.get((ident, method)))
        sites = defscan.get(method) or []
        ev["defscan_name"] = bool(sites)
        ev["defscan_owner"] = any(s.get("owner") == owner
                                  for s in sites)
        ev["census_any_kind"] = census_names.get(method, 0) > 0
        m = common.FUN_VA_RE.match(method or "")
        if m:
            va = m.group(1).lower().zfill(8)
            msites = markers.get(va) or []
            ev["marker_hit"] = bool(msites)
            ev["marker_name"] = any(s.get("name") == method
                                    for s in msites)
        else:
            ev["marker_hit"] = False
            ev["marker_name"] = False
        ev["parsed_body"] = (owner, method) in parsed_body
        exists = (ev["body_decl"] or ev["defscan_name"]
                  or ev["census_any_kind"] or ev["marker_name"]
                  or ev["parsed_body"])
        rows.append({"identity": ident, "owner_name": owner,
                     "method": method,
                     "is_fun": bool(m), "evidence": ev,
                     "category": "A_exists" if exists else "B_absent"})

    def summarize(subset):
        n = len(subset)
        cat = Counter(r["category"] for r in subset)
        evc = Counter()
        for r in subset:
            for k, v in r["evidence"].items():
                if v:
                    evc[k] += 1
        return {"n": n,
                "A_exists": cat.get("A_exists", 0),
                "B_absent": cat.get("B_absent", 0),
                "B_rate": (cat.get("B_absent", 0) / n) if n else None,
                "evidence_counts": dict(evc)}

    res = {"sample": summarize(rows),
           "fun": summarize([r for r in rows if r["is_fun"]]),
           "nonfun": summarize([r for r in rows if not r["is_fun"]])}
    bnames = Counter(r["method"] for r in rows
                     if r["category"] == "B_absent")
    res["B_top_method_names"] = bnames.most_common(20)
    anames = Counter(r["method"] for r in rows
                     if r["category"] == "A_exists")
    res["A_top_method_names"] = anames.most_common(20)
    with open(os.path.join(HERE, "absence_results.json"), "w") as f:
        json.dump(res, f, indent=1, ensure_ascii=False)
    with open(os.path.join(HERE, "absence_rows.jsonl"), "w") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    print(json.dumps(res, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
