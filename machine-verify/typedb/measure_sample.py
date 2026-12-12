#!/usr/bin/env python3
"""Stage 6: sample measurement -- for generator rows whose first
blocker is one of the identity classes (unresolved struct / extern
struct conflict / method declaration only / ambiguous method), would
the type DB resolve the blocker?

Sample sources (generator measurement files, read-only):
  gen8/out/e2e_cfg.jsonl          844-row sample
  gen8/work/emitimp/subset_r3.jsonl, subset_r4.jsonl   42-row subsets

Verdict rules per row (the named entity only; later blockers in the
same row are out of scope, exactly as the class counts are):
  struct classes: name resolved_unique/merged -> solvable;
    split -> solvable iff the row's unit matches exactly one
    identity's defining units (unit-scoped lookup);
    decl_only/unresolved -> not solvable.
  declaration only (Owner::Name): a definition VA exists for that
    owner+name and the owner identity is determined (unique, or
    unit-scoped under split) -> solvable.
  ambiguous (Owner::Name, N candidates): the DB pins the named owner
    to one identity that declares/defines the method -> the name-only
    search ambiguity is removed -> solvable.

Output: sample_results.json (+ printed table).
"""
import json
import os
import re
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)

SAMPLES = [
    os.path.join(MV, "gen8", "out", "e2e_cfg.jsonl"),
    os.path.join(MV, "gen8", "work", "emitimp", "subset_r3.jsonl"),
    os.path.join(MV, "gen8", "work", "emitimp", "subset_r4.jsonl"),
]

RE_UNRESOLVED = re.compile(r"unresolved struct (?:local )?(\w+)")
RE_CONFLICT = re.compile(r"extern struct conflict (\w+)")
RE_DECLONLY = re.compile(
    r"(?:method declaration only|declaration only): (\w+)::(~?\w+)")
RE_AMBIG = re.compile(r"ambiguous\D*?(\w+)::(\w+).*?(\d+) candidates")


def load_jsonl(path):
    return [json.loads(l) for l in open(path)]


def main():
    names = {r["name"]: r for r in load_jsonl(os.path.join(HERE, "names.jsonl"))}
    identities = {r["id"]: r for r in load_jsonl(os.path.join(HERE, "types.jsonl"))}
    methods = load_jsonl(os.path.join(HERE, "methods.jsonl"))
    decl_methods = load_jsonl(os.path.join(HERE, "decl_methods.jsonl"))

    # (owner_name, method) -> def vas with determined identity
    defs_by_owner_name = defaultdict(list)
    for m in methods:
        if m.get("identity"):
            defs_by_owner_name[(m["owner_name"], m["name"])].append(m)
    declared = {(d["identity"], d["method"]): d for d in decl_methods}

    def struct_verdict(name, unit):
        nrec = names.get(name)
        if nrec is None:
            return False, "not_in_census"
        st = nrec["status"]
        if st in ("resolved_unique", "resolved_merged"):
            return True, st
        if st == "split":
            hits = [iid for iid in nrec["identity_ids"]
                    if unit in (identities[iid].get("cluster_units")
                                or identities[iid]["units"])]
            if len(hits) == 1:
                return True, "split_unit_scoped"
            return False, "split_no_unit_match"
        return False, st

    def owner_identity(owner, unit):
        nrec = names.get(owner)
        if nrec is None:
            return None, "not_in_census"
        if nrec["status"] in ("resolved_unique", "resolved_merged",
                              "decl_only"):
            return nrec["identity_ids"][0], nrec["status"]
        if nrec["status"] == "split":
            hits = [iid for iid in nrec["identity_ids"]
                    if unit in (identities[iid].get("cluster_units")
                                or identities[iid]["units"])]
            if len(hits) == 1:
                return hits[0], "split_unit_scoped"
            return None, "split_no_unit_match"
        return None, nrec["status"]

    results = {}
    detail = []
    for path in SAMPLES:
        if not os.path.exists(path):
            continue
        src = os.path.basename(path)
        rows = load_jsonl(path)
        agg = defaultdict(lambda: {"rows": 0, "solvable": 0,
                                   "by_reason": defaultdict(int)})
        for r in rows:
            reason = r.get("reason") or ""
            unit = r.get("unit") or ""
            cls = None
            m = RE_UNRESOLVED.search(reason)
            if m:
                cls = "unresolved_struct"
                ok, why = struct_verdict(m.group(1), unit)
            else:
                m = RE_CONFLICT.search(reason)
                if m:
                    cls = "extern_struct_conflict"
                    ok, why = struct_verdict(m.group(1), unit)
                else:
                    m = RE_AMBIG.search(reason)
                    if m:
                        cls = "ambiguous_method"
                        iid, why0 = owner_identity(m.group(1), unit)
                        ok = False
                        why = why0
                        if iid:
                            d = declared.get((iid, m.group(2)))
                            if d and d["matched"]:
                                ok, why = True, "owner_pinned_with_def"
                            elif defs_by_owner_name.get(
                                    (m.group(1), m.group(2))):
                                ok, why = True, "owner_pinned_with_def"
                    else:
                        m = RE_DECLONLY.search(reason)
                        if m:
                            cls = "method_declaration_only"
                            iid, why0 = owner_identity(m.group(1), unit)
                            ok = False
                            why = why0
                            if iid:
                                d = declared.get((iid, m.group(2)))
                                if d and d["matched"]:
                                    ok, why = True, "def_found"
                                elif defs_by_owner_name.get(
                                        (m.group(1), m.group(2))):
                                    ok, why = True, "def_found"
            if cls:
                agg[cls]["rows"] += 1
                agg[cls]["by_reason"][why] += 1
                if ok:
                    agg[cls]["solvable"] += 1
                detail.append({"src": src, "va": r.get("va"),
                               "unit": unit, "class": cls,
                               "reason": reason, "solvable": ok,
                               "why": why})
        results[src] = {k: {"rows": v["rows"], "solvable": v["solvable"],
                            "by_reason": dict(v["by_reason"])}
                        for k, v in agg.items()}
    with open(os.path.join(HERE, "sample_results.json"), "w") as f:
        json.dump({"summary": results, "detail": detail}, f,
                  indent=1, ensure_ascii=False)
    print(json.dumps(results, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
