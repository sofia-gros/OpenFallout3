"""typedb wiring layer for the gen8 snapshot pipeline.

Consults the cross-unit type/identity database (machine-verify/typedb)
from the emitter's failure points:

- layout_struct(name, unit): a decl-format struct dict for a name the
  canon-text consensus could not resolve, taken from the database's
  determined identity.  A split name (same name, several types) is
  only answered when a unit scope selects exactly one identity --
  never a guess.
- arbitrate_conflict(name, cur, st2): when two units' layouts of one
  name conflict, the side whose layout equals the database's unique
  determined layout wins; if neither matches, returns None and the
  conflict failure stands.
- resolve_call_va(caller_va, method_name): declaration<->definition
  correspondence via the binary call graph (the database's
  resolve_call rule): the unique callee VA of the caller whose census
  name equals the method name, or None.

Everything is gated on the TYPEDB_WIRE=1 environment variable so the
same snapshot measures before (off) and after (on).  Data comes from
the slim index built by ../build_slim.py (layouts + identity
metadata only; the full typedb files stay in ../typedb).
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ENABLED = os.environ.get("TYPEDB_WIRE") == "1"

_idx = None
_slim_fh = None
_name_cache = {}
_fns = None
_edges = None


def _load_index():
    global _idx, _slim_fh
    if _idx is None:
        with open(os.path.join(HERE, "typedb_slim.idx.json")) as f:
            _idx = json.load(f)
        _slim_fh = open(os.path.join(HERE, "typedb_slim.jsonl"),
                        encoding="utf-8")
    return _idx


def _name_rec(name):
    if name in _name_cache:
        return _name_cache[name]
    idx = _load_index()
    off = idx.get(name)
    rec = None
    if off is not None:
        _slim_fh.seek(off)
        rec = json.loads(_slim_fh.readline())
    _name_cache[name] = rec
    return rec


def identity_of(name, unit=None):
    """Mirror of typedb.TypeDB.identity_of over the slim index."""
    rec = _name_rec(name)
    if rec is None or not rec["identities"]:
        return None
    ids = rec["identities"]
    if len(ids) == 1:
        return ids[0]
    if unit is None:
        return None
    hits = [i for i in ids
            if unit in (i.get("cluster_units") or i["units"])]
    return hits[0] if len(hits) == 1 else None


def _tupleize(x):
    if isinstance(x, list):
        return tuple(_tupleize(i) for i in x)
    if isinstance(x, dict):
        return {k: _tupleize(v) for k, v in x.items()}
    return x


def layout_struct(name, unit=None):
    """decl-format struct dict for the determined identity of a name,
    or None when the database does not determine one."""
    # --- oracle experiment hook: hand-built ground truth wins ---
    try:
        import oracle_wire
        if oracle_wire.enabled():
            ans = oracle_wire.struct_layout(name)
            if ans is not None:
                return ans
    except Exception:
        pass
    if not ENABLED:
        return None
    try:
        ident = identity_of(name, unit)
    except Exception:
        return None
    if ident is None:
        return None
    lay = ident.get("layout")
    if not lay:
        return None
    fields = {}
    offsets = {}
    for fname, off, ty in lay.get("fields") or []:
        fields[fname] = _tupleize(ty)
        offsets[fname] = off
    return {
        "name": name,
        "fields": fields,
        "offsets": offsets,
        "size": lay["size"],
        "extent": lay.get("extent", lay["size"]),
        "align": lay.get("align", 1),
        "methods": {},
        "ctors": [],
        "has_bitfield": bool(lay.get("has_bitfield")),
        "has_vtable": bool(lay.get("has_vtable")),
        "bases": list(lay.get("bases") or []),
        "base_offsets": dict(lay.get("base_offsets") or {}),
        "own_fields": list(lay.get("own_fields") or list(fields)),
        "typedb_identity": ident["id"],
        "typedb_confidence": ident.get("confidence"),
    }


def _sig(st):
    return (st["size"], st["align"], tuple(sorted(
        (repr(f), repr(st["fields"][f]), st["offsets"][f])
        for f in st["fields"])))


def arbitrate_conflict(name, cur, st2):
    """Pick the side of an extern struct conflict that equals the
    database's unique determined layout; None when undetermined."""
    # --- oracle experiment hook: ground truth decides the conflict ---
    try:
        import oracle_wire
        if oracle_wire.enabled():
            ans = oracle_wire.struct_layout(name)
            if ans is not None:
                try:
                    if _sig(ans) == _sig(cur):
                        return cur
                    if _sig(ans) == _sig(st2):
                        return st2
                except Exception:
                    pass
                return ans
            cands = oracle_wire.struct_candidates(name)
            if cands:
                import gen as _gen

                def _seed_for(layouts):
                    seed = {}
                    frontier = list(layouts)
                    for _ in range(3):
                        nxt = []
                        for lay in frontier:
                            for ty in (lay.get("fields") or {}).values():
                                stack = [ty]
                                while stack:
                                    t = stack.pop()
                                    if isinstance(t, (list, tuple)):
                                        if t and t[0] == "struct" \
                                                and len(t) > 1 \
                                                and isinstance(t[1], str) \
                                                and t[1] not in seed:
                                            sub = layout_struct(t[1])
                                            if sub is not None:
                                                seed[t[1]] = sub
                                                nxt.append(sub)
                                        stack.extend(t)
                        frontier = nxt
                        if not frontier:
                            break
                    return seed

                seed = _seed_for([cur, st2] + cands)
                ok = []
                for cand in cands:
                    try:
                        if _gen._layout_byte_compatible(cur, cand, seed) \
                                and _gen._layout_byte_compatible(
                                    st2, cand, seed):
                            ok.append(cand)
                    except Exception:
                        pass
                if len(ok) == 1:
                    return ok[0]
                for cand in ok:
                    try:
                        if _sig(cand) == _sig(cur):
                            return cur
                        if _sig(cand) == _sig(st2):
                            return st2
                    except Exception:
                        pass
                return None
    except Exception:
        pass
    if not ENABLED:
        return None
    st = layout_struct(name)
    if st is None:
        return None
    try:
        sig = _sig(st)
        cur_ok = _sig(cur) == sig
        st2_ok = _sig(st2) == sig
    except Exception:
        return None
    if cur_ok and not st2_ok:
        return cur
    if st2_ok and not cur_ok:
        return st2
    return None


def resolve_call_va(caller_va, method_name):
    """Unique callee VA of caller_va whose census function name is
    method_name (typedb resolve_call rule), or None."""
    if not ENABLED:
        return None
    global _fns, _edges
    try:
        if _fns is None:
            with open(os.path.join(HERE, "typedb_fns.json")) as f:
                _fns = json.load(f)
        if _edges is None:
            import csv
            edges = {}
            path = os.path.join(HERE, "..", "wiring", "data",
                                "canon_edges_union.tsv")
            with open(path) as f:
                rd = csv.reader(f, delimiter="\t")
                next(rd)
                for row in rd:
                    if len(row) >= 2:
                        edges.setdefault(row[0], set()).add(row[1])
            _edges = edges
    except Exception:
        return None
    key = ("%08x" % caller_va) if isinstance(caller_va, int) \
        else caller_va.lower().zfill(8)
    tgts = _edges.get(key, set())
    named = [t for t in tgts if _fns.get(t) == method_name]
    return named[0] if len(named) == 1 else None
