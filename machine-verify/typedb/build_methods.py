#!/usr/bin/env python3
"""Stage 5: method ownership + declaration<->definition correspondence.

Joins functions.jsonl (definition VAs, owner names from the mangled
symbols) with types.jsonl / names.jsonl (type identities):

- each member function's owner name is resolved to a type identity:
  unique identity -> determined link; split identity -> unit-scoped
  disambiguation (the function's reproduce/def units against the
  clusters' defining units), else it stays an explicit candidate set;
- declared methods (from the type identities' method tables) are
  matched to definition VAs at (identity, name) granularity;
- vtables (wiring/analysis/vtables.json) are joined to identities,
  and their slots to function VAs.

Outputs: methods.jsonl (per member function), decl_methods.jsonl
(per declared method), vtables.jsonl, methods_stats.json.
"""
import json
import os
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)

CONF_DET = "確定"
CONF_INF = "推定"
CONF_UNR = "未解決"


def load_jsonl(path):
    return [json.loads(l) for l in open(path)]


def main():
    names = {r["name"]: r for r in load_jsonl(os.path.join(HERE, "names.jsonl"))}
    identities = {r["id"]: r for r in load_jsonl(os.path.join(HERE, "types.jsonl"))}
    functions = load_jsonl(os.path.join(HERE, "functions.jsonl"))

    stats = {"member_functions": 0, "link_determined": 0,
             "link_unit_scoped": 0, "link_ambiguous": 0,
             "owner_type_unresolved": 0, "owner_not_in_census": 0,
             "declared_methods": 0, "declared_with_def": 0,
             "declared_decl_only": 0, "declared_multi_def": 0}

    # (identity_id, method_name) -> [va]
    def_index = defaultdict(list)
    out = open(os.path.join(HERE, "methods.jsonl"), "w")
    for fn in functions:
        if fn.get("kind") not in ("method", "ctor", "dtor", "operator"):
            continue
        stats["member_functions"] += 1
        owner = fn.get("owner")
        rec = {"va": fn["va"], "kind": fn["kind"], "name": fn["name"],
               "owner_name": owner, "unit": fn["unit"]}
        nrec = names.get(owner) if owner else None
        if nrec is None:
            rec["link"] = CONF_UNR
            rec["link_reason"] = "owner_not_in_census"
            stats["owner_not_in_census"] += 1
        elif nrec["status"] in ("resolved_unique", "resolved_merged",
                                "decl_only"):
            rec["identity"] = nrec["identity_ids"][0]
            rec["link"] = CONF_DET
            stats["link_determined"] += 1
        elif nrec["status"] == "split":
            funits = set(fn.get("def_units") or []) | {fn["unit"]}
            hits = [iid for iid in nrec["identity_ids"]
                    if funits & set(identities[iid].get(
                        "cluster_units") or identities[iid]["units"])]
            if len(hits) == 1:
                rec["identity"] = hits[0]
                rec["link"] = CONF_INF
                rec["link_reason"] = "unit_scoped"
                stats["link_unit_scoped"] += 1
            else:
                rec["candidates"] = nrec["identity_ids"]
                rec["link"] = CONF_UNR
                rec["link_reason"] = "owner_split_ambiguous"
                stats["link_ambiguous"] += 1
        else:
            rec["link"] = CONF_UNR
            rec["link_reason"] = "owner_type_unresolved"
            stats["owner_type_unresolved"] += 1
        if rec.get("identity"):
            def_index[(rec["identity"], fn["name"])].append(fn["va"])
        out.write(json.dumps(rec, ensure_ascii=False) + "\n")
    out.close()

    # declared methods -> definitions
    dout = open(os.path.join(HERE, "decl_methods.jsonl"), "w")
    ambiguous_names = defaultdict(set)  # method name -> identity ids
    for iid, ident in identities.items():
        for mname in ident.get("methods") or {}:
            ambiguous_names[mname].add(iid)
            stats["declared_methods"] += 1
            vas = def_index.get((iid, mname), [])
            rec = {"identity": iid, "owner_name": ident["name"],
                   "method": mname, "def_vas": vas,
                   "matched": bool(vas)}
            if vas:
                stats["declared_with_def"] += 1
                if len(vas) > 1:
                    stats["declared_multi_def"] += 1
            else:
                stats["declared_decl_only"] += 1
            dout.write(json.dumps(rec, ensure_ascii=False) + "\n")
    dout.close()
    stats["ambiguous_method_names"] = sum(
        1 for v in ambiguous_names.values() if len(v) >= 2)
    stats["method_names_total"] = len(ambiguous_names)
    top_amb = sorted(((len(v), k) for k, v in ambiguous_names.items()
                      if len(v) >= 2), reverse=True)[:15]
    stats["top_ambiguous_names"] = [
        {"name": k, "owners": n} for n, k in top_amb]

    # ---- vtables ----
    vt = json.load(open(os.path.join(MV, "wiring", "analysis",
                                     "vtables.json")))
    fn_by_va = {f["va"]: f for f in functions}
    vstats = {"vtables": len(vt), "class_matched_unique": 0,
              "class_split": 0, "class_unmatched": 0,
              "slots_total": 0, "slots_known_function": 0}
    vout = open(os.path.join(HERE, "vtables.jsonl"), "w")
    for e in vt:
        t = e["type"]  # .?AVName@@ / .?AUName@@ (RTTI mangled)
        inner = t[4:] if t.startswith(".?A") else t
        if inner.endswith("@@"):
            inner = inner[:-2]
        cls = inner.split("@")[-1] if "@" in inner else inner
        rec = {"vtable_va": e["va"], "class_name": cls,
               "col_offset": e.get("col_offset"),
               "slots": e["slots"]}
        nrec = names.get(cls)
        if nrec is None or not nrec["identity_ids"]:
            rec["identity"] = None
            vstats["class_unmatched"] += 1
        elif len(nrec["identity_ids"]) == 1:
            rec["identity"] = nrec["identity_ids"][0]
            vstats["class_matched_unique"] += 1
        else:
            rec["candidates"] = nrec["identity_ids"]
            vstats["class_split"] += 1
        for s in e["slots"]:
            vstats["slots_total"] += 1
            va = s[2:].lower().zfill(8) if s.startswith("0x") else s
            if va in fn_by_va:
                vstats["slots_known_function"] += 1
        vout.write(json.dumps(rec, ensure_ascii=False) + "\n")
    vout.close()
    stats["vtables"] = vstats
    with open(os.path.join(HERE, "methods_stats.json"), "w") as f:
        json.dump(stats, f, indent=1, ensure_ascii=False)
    print(json.dumps(stats, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
