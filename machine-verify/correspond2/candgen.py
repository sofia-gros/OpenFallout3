#!/usr/bin/env python3
"""Extended candidate generation for decl<->def correspondence.

The v1 prototype (../correspond) generated candidates only by exact
method-name match against member definitions.  93.0% of the unmatched
population has no same-name candidate at all, so candidate generation
-- not scoring -- is the bottleneck.  This module adds three routes:

  va    the declaration name is FUN_xxxxxxxx; the function record at
        that embedded VA (whatever its own name/kind) is a candidate.
  vtab  definition VAs appearing in the identity's own vtable slots
        (determined vtables + candidate vtables from vtables.jsonl).
  cg    member definitions adjacent in the call graph to the
        identity's *known* definitions (callees and callers).  Each
        candidate carries an adjacency multiplicity (how many known
        defs it is adjacent to) so filters can be applied downstream.

All routes return VA sets; route membership per candidate is tracked
so the benchmark can attribute coverage/precision per route.
"""
import functools
import os
import sys
from collections import Counter, defaultdict

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                "..", "correspond"))
import common

# type_class is a pure function of a short string and is called once
# per parameter per (decl, candidate) pair; memoise it.
common.type_class = functools.lru_cache(maxsize=None)(common.type_class)

MEMBER_KINDS = common.MEMBER_KINDS


def route_name(corpus, method):
    return set(corpus.fn_by_name.get(method, ()))


def route_va(corpus, method):
    m = common.FUN_VA_RE.match(method or "")
    if not m:
        return set()
    va = m.group(1).lower().zfill(8)
    return {va} if va in corpus.functions else set()


def route_vtab(corpus, identity):
    slots = (corpus.vtab_slots.get(identity, set())
             | corpus.vtab_slots_cand.get(identity, set()))
    return {va for va in slots if va in corpus.functions}


class CandGen:
    """Candidate generator with per-identity call-graph pool caching."""

    def __init__(self, corpus):
        self.corpus = corpus
        self._raw_pool = {}   # identity -> Counter(va -> adjacency)

    def raw_pool(self, identity):
        if identity in self._raw_pool:
            return self._raw_pool[identity]
        pool = Counter()
        for k in self.corpus.known_vas.get(identity, ()):
            for x in self.corpus.out_adj.get(k, ()):
                pool[x] += 1
            for x in self.corpus.in_adj.get(k, ()):
                pool[x] += 1
        self._raw_pool[identity] = pool
        return pool

    def cg_pool(self, identity, loo_va=None):
        """Member-def VAs adjacent to identity's known defs, with
        adjacency multiplicity.  loo_va's own adjacency contributions
        are subtracted (benchmark leave-one-out)."""
        raw = self.raw_pool(identity)
        if loo_va is not None and loo_va in self.corpus.known_vas.get(
                identity, ()):
            pool = Counter(raw)
            for x in self.corpus.out_adj.get(loo_va, ()):
                pool[x] -= 1
            for x in self.corpus.in_adj.get(loo_va, ()):
                pool[x] -= 1
            items = pool.items()
        else:
            items = raw.items()
        out = {}
        for va, cnt in items:
            if cnt <= 0:
                continue
            fn = self.corpus.functions.get(va)
            if fn is not None and fn.get("kind") in MEMBER_KINDS:
                out[va] = cnt
        return out

    def route_cg(self, identity, method, loo_va=None, min_adj=1,
                 sig_min=None):
        pool = self.cg_pool(identity, loo_va=loo_va)
        out = {va for va, cnt in pool.items() if cnt >= min_adj}
        if sig_min is not None:
            sigs = self.corpus.decl_info.get(
                (identity, method), {}).get("sigs")
            out = {va for va in out
                   if common.sig_score(sigs, self.corpus.functions[va])
                   >= sig_min}
        return out

    def all_candidates(self, identity, method, loo_va=None):
        """{va: set(routes)} union of every route (cg unfiltered)."""
        out = defaultdict(set)
        for va in route_name(self.corpus, method):
            out[va].add("name")
        for va in route_va(self.corpus, method):
            out[va].add("va")
        for va in route_vtab(self.corpus, identity):
            out[va].add("vtab")
        for va in self.cg_pool(identity, loo_va=loo_va):
            out[va].add("cg")
        return dict(out)
