#!/usr/bin/env python3
"""Ground-truth assembly helpers for the oracle correspondence table.

Sources (all measured data, no guessing):
- wiring/data/canon_edges_union.tsv: binary call graph (caller -> callee VAs)
- typedb/functions.jsonl: per-VA function census (owner/name/signature/def units)
- typedb/methods.jsonl: per-VA method census with owner identity + link state
- typedb/decl_methods.jsonl: declaration-side methods keyed by owner identity,
  with the definition VAs typedb matched (def_vas, matched)
- f3_decomp/build/units.json via host/defindex: VA -> (unit, mangled symbol)
- host/typedb_wire slim index: per-name identities with layouts + cluster units
"""
import csv
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
sys.path.insert(0, os.path.join(HERE, "host"))
os.environ.setdefault("TYPEDB_WIRE", "1")

_edges = None
_fns = None
_methods = None
_decl_methods = None
_units = None


def edges():
    global _edges
    if _edges is None:
        _edges = {}
        with open(os.path.join(MV, "wiring", "data",
                               "canon_edges_union.tsv")) as f:
            rd = csv.reader(f, delimiter="\t")
            next(rd)
            for row in rd:
                if len(row) >= 2:
                    _edges.setdefault(row[0].lower(), set()).add(
                        row[1].lower())
    return _edges


def callees(va):
    return sorted(edges().get(va.lower(), ()))


def fns():
    global _fns
    if _fns is None:
        _fns = {}
        with open(os.path.join(MV, "typedb", "functions.jsonl")) as f:
            for line in f:
                r = json.loads(line)
                _fns[r["va"].lower()] = r
    return _fns


def fn(va):
    return fns().get(va.lower())


def methods():
    global _methods
    if _methods is None:
        _methods = []
        with open(os.path.join(MV, "typedb", "methods.jsonl")) as f:
            for line in f:
                _methods.append(json.loads(line))
    return _methods


def methods_named(name):
    return [m for m in methods() if m["name"] == name]


def decl_methods():
    global _decl_methods
    if _decl_methods is None:
        _decl_methods = []
        with open(os.path.join(MV, "typedb", "decl_methods.jsonl")) as f:
            for line in f:
                _decl_methods.append(json.loads(line))
    return _decl_methods


def decl_method(owner_name, method):
    return [d for d in decl_methods()
            if d["owner_name"] == owner_name and d["method"] == method]


def units():
    global _units
    if _units is None:
        import defindex
        _units = defindex.units_index()
    return _units


def unit_of(va):
    return units().get(va.lower(), (None, ""))


def dem(va):
    """(owner, name, kind, unit) for a VA from units.json + demangle."""
    import defindex
    import demangle
    unit_rel, sym = unit_of(va)
    if unit_rel is None:
        return None
    d = demangle.demangle_lite(sym)
    if d is None:
        return (None, (sym or "").lstrip("_"), "free", unit_rel)
    owner = d["scopes"][0] if d["scopes"] else None
    name = d["name"]
    if d["kind"] == "dtor":
        name = "~" + (owner or "")
    elif d["kind"] == "ctor":
        name = owner
    return (owner, name, d["kind"], unit_rel)


def callgraph_candidates(row_va, meth_name):
    """Callee VAs of row_va whose census name (typedb functions or
    units demangle) equals meth_name, with their demangled identity."""
    out = []
    for cv in callees(row_va):
        rec = fn(cv)
        nm = rec["name"] if rec else None
        d = dem(cv)
        if nm == meth_name or (d and d[1] == meth_name):
            out.append({"va": cv, "fn": rec, "dem": d})
    return out


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "callees":
        for cv in callees(sys.argv[2]):
            print(cv, dem(cv), fn(cv))
    elif cmd == "callcand":
        for c in callgraph_candidates(sys.argv[2], sys.argv[3]):
            print(json.dumps(c, ensure_ascii=False, default=str))
    elif cmd == "named":
        for m in methods_named(sys.argv[2]):
            print(json.dumps(m, ensure_ascii=False))
    elif cmd == "decl":
        for d in decl_method(sys.argv[2], sys.argv[3]):
            print(json.dumps(d, ensure_ascii=False))
    elif cmd == "fn":
        print(json.dumps(fn(sys.argv[2]), ensure_ascii=False, default=str))
