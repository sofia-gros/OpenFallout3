#!/usr/bin/env python3
"""Forensic evidence for every decl-only row's failing entity.

For each distinct entity, gather:
  - units.json mapping + demangled form
  - parse state (whole-info) of the relevant unit(s): which dicts hold
    the name, bodied or declaration-only
  - textual definition sites from the global definition index
Output: out/forensics.jsonl (one record per row, entity evidence
attached; entity evidence computed once per distinct entity).
"""
import json
import os
import re
import sys
import time
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gen  # noqa: E402
import defindex  # noqa: E402
import demangle  # noqa: E402
from emit import Emitter  # noqa: E402

BASE = os.path.expanduser("~/workspace/openfallout3/machine-verify")


# ------------------------------------------------------------ textual index
def load_text_index():
    with open(os.path.join(HERE, "out", "global_def_index.json")) as f:
        raw = json.load(f)
    by_owner_name = defaultdict(list)
    by_name = defaultdict(list)
    by_funva = defaultdict(list)
    markers = {}
    for unit, idx in raw.items():
        sites = idx["sites"]
        for s in sites:
            by_name[s["name"]].append((unit, s))
            if s["owner"]:
                by_owner_name[(s["owner"], s["name"])].append((unit, s))
            m = re.fullmatch(r"FUN_([0-9a-fA-F]{8})", s["name"] or "")
            if m:
                by_funva[m.group(1).lower()].append((unit, s))
        for va, k in idx["markers"].items():
            markers[(unit, va)] = sites[k]
            by_funva[va].append((unit, sites[k]))
    return raw, by_owner_name, by_name, by_funva, markers


def is_template_site(s):
    prefix = s.get("prefix") or ""
    tail = re.split(r"[;}]", prefix)[-1]
    return "template" in tail or "<" in (s.get("owner") or "") \
        or "<" in (s.get("name") or "")


def site_brief(unit, s):
    return {"unit": unit, "kind": s["kind"], "owner": s["owner"],
            "name": s["name"], "pos": s["pos"],
            "template": is_template_site(s)}


# ------------------------------------------------------------ parse state
def entry_state(e):
    if e is None:
        return "absent"
    return "bodied" if e.get("body_toks") is not None else "decl"


def params_repr(e):
    if e is None:
        return None
    return [repr(p[0])[:100] for p in e.get("params", [])]


_info_cache = {}


def whole_info(unit):
    if unit not in _info_cache:
        try:
            _info_cache[unit] = gen._whole_info(unit)
        except Exception as e:  # noqa: BLE001
            _info_cache[unit] = e
    v = _info_cache[unit]
    if isinstance(v, Exception):
        raise v
    return v


def scan_unit_for_name(info, name):
    """All parse entries carrying `name` in this unit's info."""
    hits = []
    e = info.functions.get(name)
    if e is not None:
        hits.append({"where": "functions", "owner": None,
                     "state": entry_state(e), "params": params_repr(e),
                     "ret": repr(e.get("ret"))[:80]})
    for (o, n), e in info.methods.items():
        if n == name:
            hits.append({"where": "methods", "owner": o,
                         "state": entry_state(e), "params": params_repr(e),
                         "ret": repr(e.get("ret"))[:80],
                         "static": bool(e.get("static"))})
    for sn, st in info.structs.items():
        if st is None:
            continue
        e = st.get("methods", {}).get(name)
        if e is not None:
            hits.append({"where": "struct_methods", "owner": sn,
                         "state": entry_state(e), "params": params_repr(e),
                         "ret": repr(e.get("ret"))[:80]})
        if name == sn:
            for c in st.get("ctors", []):
                hits.append({"where": "struct_ctors", "owner": sn,
                             "state": entry_state(c),
                             "params": params_repr(c),
                             "ret": repr(c.get("ret"))[:80]})
    return hits


def find_method_state(info, owner, name):
    probe = Emitter.__new__(Emitter)
    probe.info = info
    e, owner2, virt = probe._find_method(owner, name)
    return {"state": entry_state(e), "owner_found": owner2,
            "params": params_repr(e), "virtual": virt}


# ------------------------------------------------------------ entities
def main():
    rows = [json.loads(l) for l in
            open(os.path.join(HERE, "out", "entities.jsonl"))]
    raw_idx, by_owner_name, by_name, by_funva, markers = load_text_index()
    units_index = defindex.units_index()
    msym = gen.method_symbol_index()
    t0 = time.perf_counter()

    ev_cache = {}

    def textual_for(va=None, owner=None, name=None, units_first=()):
        """Textual definition-site evidence for an entity."""
        hits = []
        seen = set()

        def add(unit, s):
            key = (unit, s["pos"])
            if key in seen:
                return
            seen.add(key)
            hits.append(site_brief(unit, s))

        if va:
            for unit, s in by_funva.get(va, []):
                add(unit, s)
        if owner and name:
            for unit, s in by_owner_name.get((owner, name), []):
                add(unit, s)
        if name:
            for unit, s in by_name.get(name, []):
                if s["owner"] is None or (owner and s["owner"] == owner):
                    add(unit, s)
        hits.sort(key=lambda h: (h["unit"] not in units_first, h["unit"]))
        return hits

    def entry_evidence(row):
        va = row["va"]
        uj = units_index.get(va)
        ev = {"uj_unit": uj[0] if uj else None,
              "uj_symbol": uj[1] if uj else None}
        dem = demangle.demangle_lite(uj[1]) if uj and uj[1] else None
        ev["dem"] = dem
        units = []
        if uj:
            units.append(uj[0])
        if row["unit"] not in units:
            units.append(row["unit"])
        ev["units"] = units
        per_unit = {}
        for u in units:
            pu = {}
            try:
                info = whole_info(u)
                pu["parse_ok"] = True
                names = {"FUN_" + va}
                if dem:
                    names.add(dem["name"])
                if row.get("ent_name"):
                    names.add(row["ent_name"])
                pu["name_hits"] = {n: scan_unit_for_name(info, n)
                                   for n in sorted(names)}
                owners = set()
                if dem and dem.get("scopes"):
                    owners.add(dem["scopes"][0])
                if row.get("ent_owner") and row["ent_owner"] != "None":
                    owners.add(row["ent_owner"])
                pu["find_method"] = {}
                for o in sorted(owners):
                    nm = row.get("ent_name") or (dem["name"] if dem else "")
                    try:
                        pu["find_method"][o] = find_method_state(
                            info, o, nm)
                    except Exception as e:  # noqa: BLE001
                        pu["find_method"][o] = {"error": str(e)[:120]}
            except Exception as e:  # noqa: BLE001
                pu["parse_ok"] = False
                pu["error"] = str(e)[:200]
            per_unit[u] = pu
        ev["per_unit"] = per_unit
        owners = set()
        if dem and dem.get("scopes"):
            owners.add(dem["scopes"][0])
        if row.get("ent_owner") and row["ent_owner"] != "None":
            owners.add(row["ent_owner"])
        ev["textual"] = textual_for(
            va=va, owner=(sorted(owners)[0] if len(owners) == 1 else None),
            name=row.get("ent_name"), units_first=tuple(units))
        ev["textual_all_owners"] = textual_for(
            va=va, name=row.get("ent_name"), units_first=tuple(units))
        return ev

    def fun_callee_evidence(row):
        va = row["ent_va"]
        name = "FUN_" + va
        uj = units_index.get(va)
        ev = {"uj_unit": uj[0] if uj else None,
              "uj_symbol": uj[1] if uj else None}
        dem = demangle.demangle_lite(uj[1]) if uj and uj[1] else None
        ev["dem"] = dem
        if uj:
            try:
                info = whole_info(uj[0])
                ev["parse_ok"] = True
                ev["name_hits"] = scan_unit_for_name(info, name)
                ev["find_method"] = {}
                for o in sorted({row["ent_owner"],
                                 dem["scopes"][0]} if dem
                                and dem.get("scopes")
                                else {row["ent_owner"]}):
                    if o:
                        try:
                            ev["find_method"][o] = find_method_state(
                                info, o, name)
                        except Exception as e:  # noqa: BLE001
                            ev["find_method"][o] = {"error": str(e)[:120]}
            except Exception as e:  # noqa: BLE001
                ev["parse_ok"] = False
                ev["error"] = str(e)[:200]
        ev["textual"] = textual_for(va=va,
                                    units_first=(uj[0],) if uj else ())
        return ev

    def real_callee_evidence(row):
        owner, name = row["ent_owner"], row["ent_name"]
        kind = "ctor" if name == owner else \
            ("dtor" if name == "~" + str(owner) else "method")
        cands = msym.get((kind, owner, name), [])
        ev = {"kind": kind, "candidates": cands}
        per_cand = {}
        for va_c, unit in cands:
            try:
                info = whole_info(unit)
                per_cand[unit] = {"parse_ok": True,
                                  "find_method": find_method_state(
                                      info, owner, name),
                                  "name_hits": scan_unit_for_name(
                                      info, name)}
            except Exception as e:  # noqa: BLE001
                per_cand[unit] = {"parse_ok": False,
                                  "error": str(e)[:200]}
        ev["per_candidate"] = per_cand
        ev["textual_same_owner"] = textual_for(owner=owner, name=name)
        name_hits = []
        seen = set()
        for unit, s in by_name.get(name, []):
            if s["owner"] and s["owner"] != owner:
                key = (unit, s["pos"])
                if key not in seen:
                    seen.add(key)
                    name_hits.append(site_brief(unit, s))
        ev["textual_other_owners"] = name_hits
        return ev

    def ctor_evidence(row):
        base = row["ent_owner"]
        ev = {"textual": textual_for(owner=base, name=base)}
        units = sorted({h["unit"] for h in ev["textual"]} |
                       {row["unit"]})
        per_unit = {}
        for u in units:
            try:
                info = whole_info(u)
                per_unit[u] = {"parse_ok": True,
                               "name_hits": scan_unit_for_name(info, base),
                               "find_method": find_method_state(
                                   info, base, base)}
            except Exception as e:  # noqa: BLE001
                per_unit[u] = {"parse_ok": False, "error": str(e)[:200]}
        ev["per_unit"] = per_unit
        return ev

    def caller_decl(row):
        """The declaration params the emitter saw in the row's unit."""
        owner, name = row.get("ent_owner"), row.get("ent_name")
        if not owner or not name:
            return None
        try:
            info = whole_info(row["unit"])
        except Exception:  # noqa: BLE001
            return None
        st = info.structs.get(owner)
        if st is not None:
            e = st.get("methods", {}).get(name)
            if e is not None:
                return {"where": "struct_methods",
                        "state": entry_state(e), "params": params_repr(e)}
            if name == owner:
                for c in st.get("ctors", []):
                    return {"where": "struct_ctors",
                            "state": entry_state(c),
                            "params": params_repr(c)}
        e = info.methods.get((owner, name))
        if e is not None:
            return {"where": "methods", "state": entry_state(e),
                    "params": params_repr(e)}
        return None

    outpath = os.path.join(HERE, "out", "forensics.jsonl")
    # resume support [gen4 lane fix]: keep rows already on disk and
    # skip them; bound memory by dropping parse caches periodically
    # (the first run was OOM-killed at row 1560).
    done_keys = set()
    if os.path.exists(outpath):
        for l in open(outpath):
            try:
                r0 = json.loads(l)
                done_keys.add((r0["va"], r0["unit"]))
            except Exception:  # noqa: BLE001
                pass
    with open(outpath, "a") as out:
        for i, row in enumerate(rows):
            if (row["va"], row["unit"]) in done_keys:
                continue
            if len(_info_cache) > 250:
                _info_cache.clear()
                gen._whole_info_cache.clear()
            rec = dict(row)
            stage = row["stage"]
            if stage == "ENTRY":
                key = ("ENTRY", row["va"])
                if key not in ev_cache:
                    ev_cache[key] = entry_evidence(row)
                rec["evidence"] = ev_cache[key]
            elif stage == "METHOD" and row["ent_is_fun"]:
                key = ("FUN", row["ent_va"])
                if key not in ev_cache:
                    ev_cache[key] = fun_callee_evidence(row)
                rec["evidence"] = ev_cache[key]
                rec["caller_decl"] = caller_decl(row)
            elif stage == "METHOD":
                key = ("REAL", row["ent_owner"], row["ent_name"])
                if key not in ev_cache:
                    ev_cache[key] = real_callee_evidence(row)
                rec["evidence"] = ev_cache[key]
                rec["caller_decl"] = caller_decl(row)
            elif stage == "CTOR":
                key = ("CTOR", row["ent_owner"])
                if key not in ev_cache:
                    ev_cache[key] = ctor_evidence(row)
                rec["evidence"] = ev_cache[key]
            else:
                rec["evidence"] = {}
            out.write(json.dumps(rec, ensure_ascii=False) + "\n")
            out.flush()
            if (i + 1) % 200 == 0:
                print("%d/%d elapsed=%.0fs cache=%d" % (
                    i + 1, len(rows), time.perf_counter() - t0,
                    len(ev_cache)), flush=True)
    print("done secs=%.0f entities=%d" % (time.perf_counter() - t0,
                                          len(ev_cache)), flush=True)


if __name__ == "__main__":
    main()
