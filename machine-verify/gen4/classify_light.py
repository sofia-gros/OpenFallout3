#!/usr/bin/env python3
"""Light-evidence classification for decl-only rows that forensics.py
did not reach (its first run was OOM-killed; the resumed run may not
cover every row before this lane reports).

Uses only textual evidence (the global definition index), the
units.json registration, and the method symbol index — the same
textual branches classify.py takes, without parse state. Classes
that need parse state are reported merged (A1/A2, B1/B2, D0/D2/D4,
F1/F2) and every record carries evidence_depth="light" so the report
can state exactly which rows rest on which evidence depth.
"""
import json
import os
import re
import sys
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import defindex  # noqa: E402
import gen  # noqa: E402


def is_template_site(s):
    prefix = s.get("prefix") or ""
    tail = re.split(r"[;}]", prefix)[-1]
    return "template" in tail or "<" in (s.get("owner") or "") \
        or "<" in (s.get("name") or "")


def brief(unit, s):
    return {"unit": unit, "kind": s["kind"], "owner": s["owner"],
            "name": s["name"], "pos": s["pos"],
            "template": is_template_site(s)}


def main():
    entities = [json.loads(l) for l in
                open(os.path.join(HERE, "out", "entities.jsonl"))]
    covered = set()
    fpath = os.path.join(HERE, "out", "forensics.jsonl")
    if os.path.exists(fpath):
        for l in open(fpath):
            r = json.loads(l)
            covered.add((r["va"], r["unit"]))
    with open(os.path.join(HERE, "out", "global_def_index.json")) as f:
        raw = json.load(f)
    by_owner_name = {}
    by_name = {}
    by_funva = {}
    for unit, idx in raw.items():
        sites = idx["sites"]
        for s in sites:
            if s["owner"]:
                by_owner_name.setdefault((s["owner"], s["name"]),
                                         []).append((unit, s))
            by_name.setdefault(s["name"], []).append((unit, s))
            m = re.fullmatch(r"FUN_([0-9a-fA-F]{8})", s["name"] or "")
            if m:
                by_funva.setdefault(m.group(1).lower(),
                                    []).append((unit, s))
        for va, k in idx["markers"].items():
            by_funva.setdefault(va, []).append((unit, sites[k]))

    units_index = defindex.units_index()
    msym = gen.method_symbol_index()

    def dedupe(hits):
        seen = set()
        out = []
        for unit, s in hits:
            if (unit, s["pos"]) in seen:
                continue
            seen.add((unit, s["pos"]))
            out.append(brief(unit, s))
        return out

    counts = Counter()
    out = open(os.path.join(HERE, "out", "classification_light.jsonl"),
               "w")
    n = 0
    for row in entities:
        if (row["va"], row["unit"]) in covered:
            continue
        n += 1
        stage = row["stage"]
        owner, name = row.get("ent_owner"), row.get("ent_name")
        cls, detail = "X-unknown", {}
        if stage == "ENTRY":
            hits = dedupe(by_name.get(name, [])
                          + by_funva.get(row["va"], []))
            units = {row["unit"]}
            uj = units_index.get(row["va"])
            if uj:
                units.add(uj[0])
            in_unit = [t for t in hits if t["unit"] in units]
            if in_unit:
                cls = "A4" if all(t["template"] for t in in_unit) \
                    else "A1/A2"
                detail = {"sites": in_unit}
            elif hits:
                cls = "A4" if all(t["template"] for t in hits) else "A3"
                detail = {"sites": hits}
            else:
                cls = "A5"
        elif stage == "METHOD" and row.get("ent_is_fun"):
            va = row["ent_va"]
            uj = units_index.get(va)
            hits = dedupe(by_funva.get(va, [])
                          + by_name.get("FUN_" + va, []))
            if not uj:
                if hits:
                    cls = "B5" if all(t["template"] for t in hits) \
                        else "B4-site"
                    detail = {"sites": hits}
                else:
                    cls = "B4-nodef"
            else:
                in_unit = [t for t in hits if t["unit"] == uj[0]]
                others = [t for t in hits if t["unit"] != uj[0]]
                if in_unit:
                    cls = "B5" if all(t["template"] for t in in_unit) \
                        else "B1/B2"
                    detail = {"sites": in_unit}
                elif others:
                    cls = "B5" if all(t["template"] for t in others) \
                        else "B3"
                    detail = {"sites": others}
                else:
                    cls = "B6"
        elif stage == "METHOD":
            kind = "ctor" if name == owner else \
                ("dtor" if name == "~" + str(owner) else "method")
            cands = msym.get((kind, owner, name), [])
            cand_units = {u for _va, u in cands}
            same = dedupe(by_owner_name.get((owner, name), []))
            others = [t for t in dedupe(by_name.get(name, []))
                      if t["owner"] != owner]
            in_cand = [t for t in same if t["unit"] in cand_units]
            if in_cand:
                cls, detail = "D0/D2/D4", {"sites": in_cand}
            elif not cands and same:
                cls = "D5" if all(t["template"] for t in same) else "D1"
                detail = {"sites": same}
            elif same:
                cls = "D5" if all(t["template"] for t in same) else "D2"
                detail = {"sites": same}
            elif others:
                cls = "D5" if all(t["template"] for t in others) \
                    else "D3"
                detail = {"sites": others}
            else:
                cls = "D6"
        elif stage == "CTOR":
            hits = dedupe(by_owner_name.get((owner, owner), []))
            if hits:
                cls, detail = "F1/F2", {"sites": hits}
            else:
                cls = "F3"
        counts[cls] += 1
        rec = {"va": row["va"], "unit": row["unit"], "stage": stage,
               "ent_owner": owner, "ent_name": name,
               "ent_va": row.get("ent_va"), "class": cls,
               "detail": detail, "evidence_depth": "light"}
        out.write(json.dumps(rec, ensure_ascii=False) + "\n")
    out.close()
    print("light-classified rows:", n)
    for k, v in counts.most_common():
        print("%5d %s" % (v, k))


if __name__ == "__main__":
    main()
