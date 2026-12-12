#!/usr/bin/env python3
"""Shared data loading + feature extraction for the decl<->def
correspondence prototype.

Data sources (read-only, in ../typedb and ../wiring):
  functions.jsonl   definition census (VA-keyed): name, owner, cc,
                    ret, params, size, unit
  methods.jsonl     member definitions with resolved owner identity
                    (link: determined / inferred / unresolved+candidates)
  types.jsonl       type identities: units, declared methods with
                    signatures (decl side)
  decl_methods.jsonl  declared methods with the name-join result
                    (def_vas / matched) -- the benchmark ground truth
  vtables.jsonl     vtable VA -> identity/candidates + slot VAs
  wiring/data/canon_edges_union.tsv   call graph (caller -> callee)

A correspondence task: declaration d = (identity I, method name M)
-> definition VA.  Candidates: every member definition whose
function name == M.  Features compare a candidate against what is
known about I from *other* determined links (its known definitions,
their units / callers / callees, its vtables) plus the declaration's
own signature and units.

Leave-one-out: when the candidate is itself one of I's known
definitions (always true for benchmark positives), its own
contribution is removed from the aggregates (multiplicity counters
make this exact), so a positive cannot score by agreeing with
itself.
"""
import bisect
import csv
import json
import os
import re
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
TYPEDB = os.path.join(MV, "typedb")

MEMBER_KINDS = ("method", "ctor", "dtor", "operator")


def _jsonl(path):
    with open(path) as f:
        for line in f:
            yield json.loads(line)


# ---------- signature shape ----------
_PRIM_CLASS = {
    "void": "VOID", "int": "I32", "unsigned": "I32", "long": "I32",
    "float": "F32", "double": "F64", "char": "SMALL", "short": "SMALL",
    "bool": "SMALL", "wchar_t": "SMALL", "__int64": "I64",
    "signed": "I32",
}
_HEAD_CLASS = {
    "ptr": "PTR", "ref": "PTR", "fnptr": "PTR", "memptr": "PTR",
    "i32": "I32", "u32": "I32", "enum": "I32", "f32": "F32",
    "f64": "F64", "i64": "I64", "u64": "I64", "bool": "SMALL",
    "u8": "SMALL", "i8": "SMALL", "u16": "SMALL", "i16": "SMALL",
    "agg": "AGG", "struct": "AGG", "array": "PTR", "vaargs": "VAARGS",
    "void": "VOID",
}


def type_class(repr_str):
    """Coarse size/shape class of a type repr from either dialect
    (def side: "('ptr', False, ('void',))" / "('i32',)";
     decl side: "('prim', 'int')" / "('ptr', ('prim', 'void'))")."""
    if repr_str is None:
        return "NONE"
    s = str(repr_str).strip()
    if s in ("", "None"):
        return "NONE"
    m = re.match(r"\('?(\w+)'?", s)
    if not m:
        return "UNK"
    head = m.group(1)
    if head == "prim":
        m2 = re.search(r"'prim',\s*'([^']+)'", s)
        if m2:
            base = m2.group(1).split()[-1]
            return _PRIM_CLASS.get(base, "UNK")
        return "UNK"
    return _HEAD_CLASS.get(head, "UNK")


def sig_shape_def(fn):
    return (type_class(fn.get("ret")),
            [type_class(p) for p in (fn.get("params") or [])])


def sig_shape_decl(sig):
    return (type_class(sig.get("ret")),
            [type_class(p) for p in (sig.get("params") or [])])


def sig_score(decl_sigs, fn):
    """0..1 signature-shape agreement, max over the decl's sigs.
    `this` is excluded on both sides (mangled thiscall params and
    class-view decl sigs both omit it)."""
    if not decl_sigs:
        return 0.0
    dret, dparams = sig_shape_def(fn)
    best = 0.0
    for sig in decl_sigs:
        sret, sparams = sig_shape_decl(sig)
        sc = 0.0
        if sret == dret:
            sc += 0.3
        if len(sparams) == len(dparams):
            sc += 0.4
            if dparams:
                same = sum(1 for a, b in zip(sparams, dparams) if a == b)
                sc += 0.3 * same / len(dparams)
            else:
                sc += 0.3
        best = max(best, sc)
    return best


# ---------- corpus ----------
class Corpus:
    def __init__(self):
        self.functions = {}          # va -> function record
        self.fn_by_name = defaultdict(list)   # method name -> [va]
        self.method_link = {}        # va -> methods.jsonl record
        self.identities = {}         # id -> {name, units(set)}
        self.decl_info = {}          # (identity, method) -> {sigs, units, ...}
        self.known_vas = defaultdict(set)     # identity -> {def va}
        self.vtab_slots = defaultdict(set)    # identity -> {slot va}
        self.vtab_slots_cand = defaultdict(set)
        self.va_vtab_idents = defaultdict(set)
        self.out_adj = defaultdict(set)
        self.in_adj = defaultdict(set)
        self._agg = {}

    def load(self):
        for fn in _jsonl(os.path.join(TYPEDB, "functions.jsonl")):
            self.functions[fn["va"]] = fn
            if fn.get("kind") in MEMBER_KINDS:
                self.fn_by_name[fn["name"]].append(fn["va"])
        for m in _jsonl(os.path.join(TYPEDB, "methods.jsonl")):
            self.method_link[m["va"]] = m
            if m.get("identity"):
                self.known_vas[m["identity"]].add(m["va"])
        for t in _jsonl(os.path.join(TYPEDB, "types.jsonl")):
            units = set(t.get("units") or []) | set(t.get("cluster_units") or [])
            self.identities[t["id"]] = {"name": t["name"], "units": units}
            for mname, info in (t.get("methods") or {}).items():
                sigs = info.get("sigs") or []
                self.decl_info[(t["id"], mname)] = {
                    "sigs": sigs,
                    "units": set(info.get("units") or []),
                    "virtual": any(s.get("virtual") for s in sigs),
                    "static": any(s.get("static") for s in sigs),
                }
        for v in _jsonl(os.path.join(TYPEDB, "vtables.jsonl")):
            slots = set()
            for s in v.get("slots") or []:
                va = s[2:].lower().zfill(8) if s.startswith("0x") else s.lower()
                slots.add(va)
            if v.get("identity"):
                self.vtab_slots[v["identity"]] |= slots
                for va in slots:
                    self.va_vtab_idents[va].add(v["identity"])
            for cand in v.get("candidates") or []:
                self.vtab_slots_cand[cand] |= slots
        with open(os.path.join(MV, "wiring", "data",
                               "canon_edges_union.tsv")) as f:
            rd = csv.reader(f, delimiter="\t")
            next(rd)
            for row in rd:
                if len(row) >= 2:
                    self.out_adj[row[0]].add(row[1])
                    self.in_adj[row[1]].add(row[0])
        return self

    def aggregate(self, identity):
        """Neighbourhood of I's known definitions, with multiplicity
        counters so a member can be left out exactly."""
        if identity in self._agg:
            return self._agg[identity]
        kvas = self.known_vas.get(identity, set())
        callers, callees, units = Counter(), Counter(), Counter()
        for va in kvas:
            for x in self.in_adj.get(va, ()):
                callers[x] += 1
            for x in self.out_adj.get(va, ()):
                callees[x] += 1
            fn = self.functions.get(va)
            if fn:
                for u in {fn.get("unit")} | set(fn.get("def_units") or []):
                    if u:
                        units[u] += 1
        agg = {"kvas": kvas, "callers": callers, "callees": callees,
               "units": units,
               "sorted_vas": sorted(int(v, 16) for v in kvas)}
        self._agg[identity] = agg
        return agg


FUN_VA_RE = re.compile(r"^FUN_([0-9a-fA-F]{8})$")


def _count_excl(counter, key, excl_va, adj_of_excl):
    """counter[key] minus excl_va's own contribution (1 if excl_va's
    adjacency contains key)."""
    c = counter.get(key, 0)
    if excl_va is not None and key in adj_of_excl:
        c -= 1
    return c


def features(corpus, identity, method, cand_va):
    """Feature dict for one (declaration, candidate) pair, with
    leave-one-out applied when cand_va is a known def of identity."""
    fn = corpus.functions[cand_va]
    link = corpus.method_link.get(cand_va, {})
    dinfo = corpus.decl_info.get((identity, method), {})
    agg = corpus.aggregate(identity)
    ident = corpus.identities.get(identity, {})
    decl_units = dinfo.get("units", set()) | ident.get("units", set())
    is_known = cand_va in agg["kvas"]
    excl = cand_va if is_known else None

    f = {}
    # owner identity / name (the name-join channel)
    f["owner_identity"] = 1.0 if link.get("identity") == identity else 0.0
    f["owner_candidate"] = 1.0 if identity in (link.get("candidates") or []) \
        else 0.0
    f["owner_name_eq"] = 1.0 if fn.get("owner") == ident.get("name") else 0.0
    # unit agreement: candidate's defining unit vs the units where
    # the identity / this declaration appears (types.jsonl side --
    # independent of the method link, so no LOO needed here).
    funits = {fn.get("unit")} | set(fn.get("def_units") or [])
    f["unit_match"] = 1.0 if (funits & decl_units) else 0.0
    # VA proximity to I's *other* known definitions
    sv = agg["sorted_vas"]
    c = int(cand_va, 16)
    if sv:
        i = bisect.bisect_left(sv, c)
        dists = []
        for j in (i - 1, i, i + 1):
            if 0 <= j < len(sv) and not (is_known and sv[j] == c):
                dists.append(abs(sv[j] - c))
        if dists:
            dmin = min(dists)
            f["va_same_block"] = 1.0 if dmin < 0x10000 else 0.0
            f["va_near"] = 1.0 if dmin < 0x1000 else max(
                0.0, 1.0 - (dmin.bit_length() - 12) / 10.0)
        else:
            f["va_same_block"] = 0.0
            f["va_near"] = 0.0
    else:
        f["va_same_block"] = 0.0
        f["va_near"] = 0.0
    # call graph neighbourhood overlap (LOO via counters)
    cin = corpus.in_adj.get(cand_va, set())
    cout = corpus.out_adj.get(cand_va, set())
    excl_in = corpus.in_adj.get(excl, set()) if excl else set()
    excl_out = corpus.out_adj.get(excl, set()) if excl else set()
    f["cg_caller_ov"] = float(sum(
        1 for x in cin
        if _count_excl(agg["callers"], x, excl, excl_out) > 0))
    f["cg_callee_ov"] = float(sum(
        1 for x in cout
        if _count_excl(agg["callees"], x, excl, excl_in) > 0))
    f["cg_direct"] = 1.0 if (
        _count_excl(agg["callees"], cand_va, excl, excl_in) > 0
        or _count_excl(agg["callers"], cand_va, excl, excl_out) > 0) else 0.0
    f["cg_called_by_known"] = 1.0 if (cin & agg["kvas"]) - {cand_va} else 0.0
    f["cg_calls_known"] = 1.0 if (cout & agg["kvas"]) - {cand_va} else 0.0
    # vtable membership
    f["vtab"] = 1.0 if cand_va in corpus.vtab_slots.get(identity, ()) else 0.0
    f["vtab_cand"] = 1.0 if cand_va in corpus.vtab_slots_cand.get(
        identity, ()) else 0.0
    f["vtab_other"] = 1.0 if (corpus.va_vtab_idents.get(cand_va, set())
                              - {identity}) else 0.0
    # signature shape
    f["sig"] = sig_score(dinfo.get("sigs"), fn)
    f["static_match"] = 1.0 if bool(fn.get("static")) == bool(
        dinfo.get("static")) else 0.0
    # name-embedded VA (FUN_xxxxxxxx decl names carry an address)
    m = FUN_VA_RE.match(method or "")
    if m:
        target = int(m.group(1), 16)
        f["nameva_eq"] = 1.0 if c == target else 0.0
        f["nameva_near"] = 1.0 if abs(c - target) < 0x10000 else 0.0
    else:
        f["nameva_eq"] = 0.0
        f["nameva_near"] = 0.0
    return f
