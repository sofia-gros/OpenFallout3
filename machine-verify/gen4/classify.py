#!/usr/bin/env python3
"""Classify every decl-only row from forensics.jsonl evidence.

Classes (see DECL-ONLY-REPORT for definitions):
  ENTRY: A1 search-miss / A2 parse-loss same unit / A3 cross-unit /
         A4 template / A5 no-definition (residue)
  METHOD FUN_: B1 parse-loss in VA unit / B2a owner mismatch /
         B2b signature ambiguity / B2c params mismatch /
         B3 cross-unit / B4 VA unindexed / B5 template /
         B6 no-definition (residue)
  METHOD real: D0 resolver-path discrepancy / D1 symbol-index gap /
         D2 parse-loss in candidate unit / D3 owner-rename candidates /
         D4 signature mismatch / D5 template / D6 no-definition (residue)
  CTOR: F1 route-missing / F2 parse-loss / F3 no-definition (residue)
"""
import ast
import json
import os
import sys
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))


def parse_type_repr(s):
    try:
        return ast.literal_eval(s)
    except Exception:  # noqa: BLE001
        return ("<?>", s)


def skeleton(t):
    """Type shape with struct names wildcarded."""
    if isinstance(t, tuple):
        if len(t) == 2 and t[0] == "struct":
            return ("struct",)
        return tuple(skeleton(x) for x in t)
    return t


def param_relation(cand_params, want_params):
    """'none' | 'exact' | 'rename' | 'arity' | 'shape' | 'ret-only'"""
    if cand_params is None or want_params is None:
        return "none"
    cand = [parse_type_repr(p) for p in cand_params]
    want = [parse_type_repr(p) for p in want_params]
    if cand == want:
        return "exact"
    if len(cand) != len(want):
        return "arity"
    if [skeleton(c) for c in cand] == [skeleton(w) for w in want]:
        return "rename"
    return "shape"


def bodied_hits(hits):
    return [h for h in hits if h["state"] == "bodied"]


def classify_entry(row):
    ev = row["evidence"]
    units = ev.get("units", [])
    all_hits = []
    for u in units:
        pu = ev.get("per_unit", {}).get(u, {})
        for n, hits in (pu.get("name_hits") or {}).items():
            for h in hits:
                all_hits.append((u, h))
    bodied = [(u, h) for u, h in all_hits if h["state"] == "bodied"]
    if bodied:
        owners = {h["owner"] for _u, h in bodied}
        ent_owner = row.get("ent_owner")
        if ent_owner and ent_owner != "None" and ent_owner not in owners \
                and None not in owners:
            return "A1-owner", {"bodied": bodied}
        return "A1", {"bodied": bodied}
    textual = ev.get("textual_all_owners") or []
    in_unit = [t for t in textual if t["unit"] in units]
    if in_unit:
        if all(t["template"] for t in in_unit):
            return "A4", {"sites": in_unit}
        return "A2", {"sites": in_unit}
    if textual:
        if all(t["template"] for t in textual):
            return "A4", {"sites": textual}
        return "A3", {"sites": textual}
    return "A5", {}


def classify_fun(row):
    ev = row["evidence"]
    name = "FUN_" + row["ent_va"]
    textual = ev.get("textual") or []
    if not ev.get("uj_unit"):
        if textual:
            if all(t["template"] for t in textual):
                return "B5", {"sites": textual}
            return "B4-site", {"sites": textual}
        return "B4-nodef", {}
    hits = ev.get("name_hits") or []
    bodied = bodied_hits(hits)
    unit_c = ev["uj_unit"]
    caller_params = (row.get("caller_decl") or {}).get("params")
    if bodied:
        fm = ev.get("find_method") or {}
        for o, st in fm.items():
            if st.get("state") == "bodied":
                rel = param_relation(st.get("params"), caller_params)
                return "B2c", {"relation": rel, "via": "find_method",
                               "owner": o}
        owners = {h["owner"] for h in bodied}
        if row["ent_owner"] not in owners:
            sigs = {(tuple(h["params"] or []), h["ret"]) for h in bodied}
            if len(sigs) > 1:
                return "B2b", {"owners": sorted(str(o) for o in owners)}
            rel = param_relation(bodied[0]["params"], caller_params)
            if rel in ("exact", "none"):
                return "B2a", {"owners": sorted(str(o) for o in owners)}
            return "B2c", {"relation": rel, "via": "other-owner"}
        rel = param_relation(bodied[0]["params"], caller_params)
        return "B2c", {"relation": rel, "via": "same-owner"}
    in_unit = [t for t in textual if t["unit"] == unit_c]
    if in_unit:
        if all(t["template"] for t in in_unit):
            return "B5", {"sites": in_unit}
        return "B1", {"sites": in_unit}
    others = [t for t in textual if t["unit"] != unit_c]
    if others:
        if all(t["template"] for t in others):
            return "B5", {"sites": others}
        return "B3", {"sites": others}
    return "B6", {}


def classify_real(row):
    ev = row["evidence"]
    cands = ev.get("candidates") or []
    caller_params = (row.get("caller_decl") or {}).get("params")
    bodied_cands = []
    for unit, pc in (ev.get("per_candidate") or {}).items():
        fm = pc.get("find_method") or {}
        if fm.get("state") == "bodied":
            bodied_cands.append((unit, fm))
    if bodied_cands:
        rels = []
        for unit, fm in bodied_cands:
            rel = param_relation(fm.get("params"), caller_params)
            rels.append(rel)
            if rel in ("exact", "none"):
                return "D0", {"unit": unit, "relation": rel}
        return "D4", {"relations": rels}
    textual = ev.get("textual_same_owner") or []
    cand_units = {u for _va, u in cands}
    in_cand = [t for t in textual if t["unit"] in cand_units]
    if in_cand:
        if all(t["template"] for t in in_cand):
            return "D5", {"sites": in_cand}
        return "D2", {"sites": in_cand}
    if not cands and textual:
        if all(t["template"] for t in textual):
            return "D5", {"sites": textual}
        return "D1", {"sites": textual}
    if textual:
        return "D2", {"sites": textual}
    others = ev.get("textual_other_owners") or []
    if others:
        if all(t["template"] for t in others):
            return "D5", {"sites": others}
        return "D3", {"sites": others,
                      "owners": sorted({t["owner"] for t in others})}
    return "D6", {}


def classify_ctor(row):
    ev = row["evidence"]
    base = row["ent_owner"]
    per_unit = ev.get("per_unit") or {}
    row_unit = row["unit"]
    bodied_row = []
    bodied_other = []
    for u, pu in per_unit.items():
        for h in pu.get("name_hits") or []:
            if h["state"] == "bodied" and h["where"] in (
                    "methods", "struct_ctors"):
                (bodied_row if u == row_unit else bodied_other).append(
                    (u, h))
    fm = (per_unit.get(row_unit) or {}).get("find_method") or {}
    if fm.get("state") == "bodied":
        bodied_row.append((row_unit, {"where": "find_method"}))
    if bodied_row:
        return "F1-sameunit", {"bodied": bodied_row}
    if bodied_other:
        return "F1-crossunit", {"bodied": bodied_other}
    textual = ev.get("textual") or []
    if textual:
        return "F2", {"sites": textual}
    return "F3", {}


def main():
    rows = [json.loads(l) for l in
            open(os.path.join(HERE, "out", "forensics.jsonl"))]
    counts = Counter()
    sub = Counter()
    out = open(os.path.join(HERE, "out", "classification.jsonl"), "w")
    for row in rows:
        stage = row["stage"]
        if stage == "ENTRY":
            cls, detail = classify_entry(row)
        elif stage == "METHOD" and row["ent_is_fun"]:
            cls, detail = classify_fun(row)
        elif stage == "METHOD":
            cls, detail = classify_real(row)
        elif stage == "CTOR":
            cls, detail = classify_ctor(row)
        else:
            cls, detail = "X-unknown", {}
        counts[cls] += 1
        if detail.get("relation"):
            sub[(cls, detail["relation"])] += 1
        rec = {"va": row["va"], "unit": row["unit"], "stage": stage,
               "ent_owner": row.get("ent_owner"),
               "ent_name": row.get("ent_name"),
               "ent_va": row.get("ent_va"), "class": cls,
               "detail": detail}
        out.write(json.dumps(rec, ensure_ascii=False) + "\n")
    out.close()
    print("total rows:", len(rows))
    for k, v in counts.most_common():
        print("%5d %s" % (v, k))
    print("--- param relations ---")
    for k, v in sub.most_common():
        print("%5d %s" % (v, k))


if __name__ == "__main__":
    main()
