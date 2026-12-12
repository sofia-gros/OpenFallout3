#!/usr/bin/env python3
"""Consumer interface for the cross-unit type/identity database.

Files (all in this directory, JSON Lines):
  types.jsonl      one record per type identity: id, name, status,
                   confidence, layout {size, align, bases, fields:
                   [[name, offset, type], ...]}, units (defining
                   units), methods {name: {sigs, units, body}}
  names.jsonl      one record per source-level name: status
                   (resolved_unique / resolved_merged / split /
                   decl_only / unresolved), identity_ids, blockers
  functions.jsonl  one record per canon function: va, symbol, unit,
                   def_units, kind, name, owner, cc, ret, params
  methods.jsonl    member functions with their resolved identity
  vtables.jsonl    vtable VA -> class identity + slot VAs

Identity rules for consumers:
- A name with status resolved_unique / resolved_merged has exactly
  one identity; use it directly.
- A split name has several identities (same-name different types).
  Never pick one by name alone: pass the using unit to
  identity_of() and accept only a unique unit-scoped hit; otherwise
  treat the reference as unresolved.
- Layouts of split identities and of resolved names are determined
  from the canon texts; confidence fields say which records are
  determined (確定) vs inferred by the partial-view merge (推定).
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def _load(name):
    path = os.path.join(HERE, name)
    if not os.path.exists(path):
        return []
    return [json.loads(l) for l in open(path)]


class TypeDB:
    def __init__(self, base=HERE):
        global HERE
        HERE = base
        self.identities = {r["id"]: r for r in _load("types.jsonl")}
        self.names = {r["name"]: r for r in _load("names.jsonl")}
        self.functions = {r["va"]: r for r in _load("functions.jsonl")}
        self.methods = _load("methods.jsonl")
        self._fn_by_owner_name = {}
        for m in self.methods:
            self._fn_by_owner_name.setdefault(
                (m["owner_name"], m["name"]), []).append(m)

    # ---- types ----
    def name_status(self, name):
        rec = self.names.get(name)
        return rec["status"] if rec else None

    def identity_of(self, name, unit=None):
        """The unique identity for a name, optionally unit-scoped.
        Returns None when the name is unknown, unresolved, or split
        without a unique unit match (never guesses)."""
        rec = self.names.get(name)
        if rec is None or not rec["identity_ids"]:
            return None
        if len(rec["identity_ids"]) == 1:
            return self.identities[rec["identity_ids"][0]]
        if unit is None:
            return None
        hits = [self.identities[i] for i in rec["identity_ids"]
                if unit in (self.identities[i].get("cluster_units")
                            or self.identities[i]["units"])]
        return hits[0] if len(hits) == 1 else None

    def layout_of(self, name, unit=None):
        ident = self.identity_of(name, unit)
        return ident["layout"] if ident else None

    def candidates_of(self, name):
        rec = self.names.get(name)
        if rec is None:
            return []
        return [self.identities[i] for i in rec["identity_ids"]]

    # ---- functions / methods ----
    def function_by_va(self, va):
        return self.functions.get(va.lower().zfill(8))

    def method_defs(self, owner_name, method_name):
        """Definition records (with VA + resolved identity) for an
        owner/method pair, from the mangled-symbol census."""
        return self._fn_by_owner_name.get((owner_name, method_name), [])

    def method_candidates(self, method_name):
        """All (owner_name, identity) pairs declaring/defining a
        method name -- the ambiguity set a name-only search faces."""
        out = []
        for ident in self.identities.values():
            if method_name in (ident.get("methods") or {}):
                out.append((ident["name"], ident["id"]))
        return out

    # ---- call-graph correspondence ----
    _edges = None

    def resolve_call(self, caller_va, method_name):
        """Declaration<->definition correspondence via the canon call
        graph (wiring/data/canon_edges_union.tsv): the unique target
        VA among the caller's out-edges whose function carries the
        method name, or None. Name-based correspondence fails for
        most declaration-only methods in this corpus (the def-side
        owner naming differs from the decl-side one); the call graph
        is the determined evidence. Lazily loaded."""
        if TypeDB._edges is None:
            import csv
            edges = {}
            path = os.path.join(os.path.dirname(HERE), "wiring", "data",
                                "canon_edges_union.tsv")
            with open(path) as f:
                rd = csv.reader(f, delimiter="\t")
                next(rd)
                for row in rd:
                    if len(row) >= 2:
                        edges.setdefault(row[0], set()).add(row[1])
            TypeDB._edges = edges
        tgts = TypeDB._edges.get(caller_va.lower().zfill(8), set())
        named = [t for t in tgts
                 if (self.functions.get(t) or {}).get("name")
                 == method_name]
        return named[0] if len(named) == 1 else None


if __name__ == "__main__":
    db = TypeDB()
    print("identities", len(db.identities), "names", len(db.names),
          "functions", len(db.functions))
