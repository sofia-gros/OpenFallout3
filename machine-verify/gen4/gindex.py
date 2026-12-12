#!/usr/bin/env python3
"""Global textual definition index over the canon tree. [gen4 patch]

Built once per canon-tree fingerprint and cached as JSON under out/
(global_def_index.json + global_def_index.fingerprint.json). Query
helpers return definition sites (textual evidence: a definition-shaped
text exists in that unit) for a VA (via @fnv/@f3 markers and FUN_
names) and for (owner, name) pairs. Sites never prove a body parses;
decl.parse_block remains the authority.
"""
import json
import os
import re

import defindex
import defindex2

_HERE = os.path.dirname(os.path.abspath(__file__))
_CACHE = os.path.join(_HERE, "out", "global_def_index.json")
_FP = os.path.join(_HERE, "out", "global_def_index.fingerprint.json")

_data = None
_by_va = None
_by_owner_name = None


def _fingerprint():
    uj = os.path.join(defindex.CANON_ROOT, "build", "units.json")
    st = os.stat(uj)
    n = 0
    total = 0
    for sub in ("src", "include"):
        base = os.path.join(defindex.CANON_ROOT, sub)
        for _dp, _dn, fn in os.walk(base):
            for f in fn:
                if f.endswith((".cpp", ".h", ".hpp", ".inl")):
                    n += 1
                    total += os.path.getsize(os.path.join(_dp, f))
    return {"units_json_mtime": int(st.st_mtime),
            "units_json_size": st.st_size, "files": n, "bytes": total}


def _build():
    units = {}
    for sub in ("src", "include"):
        base = os.path.join(defindex.CANON_ROOT, sub)
        for dirpath, _dirs, names in os.walk(base):
            for n in sorted(names):
                if not n.endswith((".cpp", ".h", ".hpp", ".inl")):
                    continue
                full = os.path.join(dirpath, n)
                rel = os.path.relpath(full, defindex.CANON_ROOT)
                try:
                    src = open(full, encoding="utf-8",
                               errors="replace").read()
                except OSError:
                    continue
                idx = defindex2.unit_def_sites(src)
                if idx["sites"]:
                    units[rel] = {"sites": idx["sites"],
                                  "markers": idx["markers"]}
    return units


def global_index():
    global _data
    if _data is not None:
        return _data
    fp = _fingerprint()
    if os.path.exists(_CACHE) and os.path.exists(_FP):
        try:
            with open(_FP) as f:
                if json.load(f) == fp:
                    with open(_CACHE) as f:
                        _data = json.load(f)
                    return _data
        except Exception:  # noqa: BLE001
            pass
    _data = _build()
    try:
        os.makedirs(os.path.dirname(_CACHE), exist_ok=True)
        with open(_CACHE, "w") as f:
            json.dump(_data, f, ensure_ascii=False)
        with open(_FP, "w") as f:
            json.dump(fp, f)
    except OSError:
        pass
    return _data


def _invert():
    global _by_va, _by_owner_name
    if _by_va is not None:
        return
    _by_va = {}
    _by_owner_name = {}
    for unit, idx in global_index().items():
        sites = idx["sites"]
        for s in sites:
            m = re.fullmatch(r"FUN_([0-9a-fA-F]{8})", s["name"] or "")
            if m:
                _by_va.setdefault(m.group(1).lower(),
                                  []).append((unit, s))
            if s["owner"]:
                _by_owner_name.setdefault((s["owner"], s["name"]),
                                          []).append((unit, s))
        for va, k in idx["markers"].items():
            _by_va.setdefault(va, []).append((unit, sites[k]))


def sites_for_va(va):
    _invert()
    return list(_by_va.get(va.lower(), []))


def sites_for_owner_name(owner, name):
    _invert()
    return list(_by_owner_name.get((owner, name), []))
