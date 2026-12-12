#!/usr/bin/env python3
"""Classify every CXX_DELETE_EXPR in the 452 delete-blocked rows.

For each row: locate the target function in the clang parse of its
defining unit (same resolve/locate path as convertimp/driver.py), walk
the function body for CXX_DELETE_EXPR nodes, and record per-delete:
  - array form (delete[]) / global form (::delete) from tokens
  - operand cursor kind and operand type
  - pointee kind: record (name, has explicit dtor, dtor virtual incl.
    inherited virtual-ness via bases), prim, void, pointer, other
Output: one JSON object per row {va, unit, def_unit, deletes: [...]}.
Usage: classify_delete.py <rows.jsonl> <out.jsonl> [procs]
"""
import importlib.util
import json
import os
import sys
import time
import collections

HERE = os.path.dirname(os.path.abspath(__file__))
GEN8 = os.path.dirname(HERE)          # .../machine-verify/gen8
GEN8WORK = os.path.join(GEN8, "work")
sys.path.insert(0, GEN8)
sys.path.insert(0, GEN8WORK)

_adapter = None
_gen = None
_xindex = None


def _load_adapter(path):
    spec = importlib.util.spec_from_file_location("adapter_under_test", path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules["adapter_under_test"] = mod
    spec.loader.exec_module(mod)
    return mod


def _init():
    global _adapter, _gen, _xindex
    # classification only reads clang ASTs; the live adapter is fine
    _adapter = _load_adapter(os.path.join(GEN8WORK, "adapter.py"))
    import gen
    import xindex
    _gen = gen
    _xindex = xindex


def _locate(row):
    gen = _gen
    va = row["va"].lower()
    nominal = row["unit"]
    try:
        unit_rel, dem = gen.resolve_target(nominal, va)
    except Exception as e:  # GenFail
        return None, "resolve", str(e)
    owner = name = None
    dkind = None
    if dem:
        dkind = dem["kind"]
        if dkind in ("method", "ctor", "dtor"):
            owner = dem["scopes"][0] if dem["scopes"] else None
            if dkind == "ctor":
                name = owner
            elif dkind == "dtor":
                name = "~" + (owner or "")
            else:
                name = dem["name"]
        else:
            name = dem["name"]
    cands = _xindex.candidate_units(va, nominal, owner, name)
    if unit_rel and unit_rel not in cands:
        cands.insert(0, unit_rel)
    units = {}

    def get_unit(u):
        if u not in units:
            try:
                units[u] = _adapter.ClangUnit(u)
            except Exception:  # noqa: BLE001
                units[u] = None
        return units[u]

    for u in cands:
        c = get_unit(u)
        if c is None:
            continue
        cand_cur = c.locate_va(va)
        if cand_cur is None and name:
            if dkind in ("method", "ctor", "dtor") and owner:
                cand_cur = c.methods.get((owner, name))
            elif dkind == "free":
                cand_cur = c.free.get(name)
        if cand_cur is not None:
            return (c, cand_cur, u), None, None
    return None, "locate", "not located"


def _dtor_info(decl, seen=None):
    """(has_explicit_dtor, dtor_virtual) for a record declaration,
    following base classes for inherited virtual-ness."""
    from clang import cindex as C
    CK = C.CursorKind
    if seen is None:
        seen = set()
    key = decl.hash
    if key in seen:
        return (False, False)
    seen.add(key)
    has = False
    virt = False
    try:
        children = list(decl.get_children())
    except Exception:  # noqa: BLE001
        return (False, False)
    for ch in children:
        if ch.kind == CK.DESTRUCTOR:
            has = True
            try:
                if ch.is_virtual_method():
                    virt = True
            except Exception:  # noqa: BLE001
                pass
        elif ch.kind == CK.CXX_BASE_SPECIFIER:
            ref = ch.referenced
            if ref is not None:
                bh, bv = _dtor_info(ref, seen)
                has = has or bh
                virt = virt or bv
    return (has, virt)


def _classify_delete(dc):
    from clang import cindex as C
    CK = C.CursorKind
    toks = [t.spelling for t in dc.get_tokens()]
    is_global = bool(toks and toks[0] == "::")
    is_array = False
    for i, t in enumerate(toks):
        if t == "delete":
            is_array = i + 1 < len(toks) and toks[i + 1] == "["
            break
    ch = list(dc.get_children())
    rec = {"array": is_array, "global": is_global,
           "n_children": len(ch),
           "child_kinds": [c.kind.name for c in ch]}
    if not ch:
        rec["class"] = "no-operand"
        return rec
    op = ch[0]
    rec["operand_kind"] = op.kind.name
    ty = op.type.get_canonical() if op.type else None
    rec["operand_type"] = ty.spelling if ty else None
    if ty is None or ty.kind != C.TypeKind.POINTER:
        rec["class"] = "non-pointer-operand"
        rec["operand_type_kind"] = ty.kind.name if ty else None
        return rec
    pt = ty.get_pointee()
    if pt is not None:
        pt = pt.get_canonical()
    rec["pointee_type"] = pt.spelling if pt else None
    if pt.kind == C.TypeKind.RECORD:
        decl = pt.get_declaration()
        name = decl.spelling.split("::")[-1] if decl else ""
        rec["record"] = name
        rec["record_defined"] = bool(decl and decl.is_definition())
        has, virt = _dtor_info(decl) if decl else (False, False)
        rec["has_dtor"] = has
        rec["dtor_virtual"] = virt
        if not has:
            rec["class"] = "record-no-dtor"
        elif virt:
            rec["class"] = "record-virtual-dtor"
        else:
            rec["class"] = "record-plain-dtor"
    elif pt.kind == C.TypeKind.VOID:
        rec["class"] = "void-ptr"
    elif pt.kind == C.TypeKind.POINTER:
        rec["class"] = "pointer-to-pointer"
    elif pt.kind in (C.TypeKind.FUNCTIONPROTO, C.TypeKind.FUNCTIONNOPROTO):
        rec["class"] = "function-pointer"
    else:
        rec["class"] = "scalar"
        rec["pointee_kind"] = pt.kind.name
    return rec


def _attempt(row):
    t0 = time.perf_counter()
    res = {"va": row["va"].lower(), "unit": row["unit"]}
    found, stage, reason = _locate(row)
    if found is None:
        res.update(stage=stage, reason=reason,
                   secs=time.perf_counter() - t0)
        return res
    _cu, cur, def_unit = found
    res["def_unit"] = def_unit
    from clang import cindex as C
    dels = []
    for node in cur.walk_preorder():
        if node.kind == C.CursorKind.CXX_DELETE_EXPR:
            try:
                dels.append(_classify_delete(node))
            except Exception as e:  # noqa: BLE001
                dels.append({"class": "EXC %s: %s" % (type(e).__name__, e)})
    res.update(stage="ok", deletes=dels, secs=time.perf_counter() - t0)
    return res


def _job(job):
    _unit, rows = job
    return [_attempt(r) for r in rows]


def main():
    rows_path, out_path = sys.argv[1], sys.argv[2]
    procs = int(sys.argv[3]) if len(sys.argv) > 3 else 4
    rows = [json.loads(l) for l in open(rows_path, encoding="utf-8")]
    done_keys = set()
    if os.path.exists(out_path):
        for l in open(out_path, encoding="utf-8"):
            r = json.loads(l)
            done_keys.add((r["va"], r["unit"]))
    rows = [r for r in rows if (r["va"].lower(), r["unit"]) not in done_keys]
    print("resume: %d done, %d to go" % (len(done_keys), len(rows)),
          flush=True)
    by_unit = collections.defaultdict(list)
    for r in rows:
        by_unit[r["unit"]].append(r)
    jobs = list(by_unit.items())
    print("rows=%d units=%d procs=%d" % (len(rows), len(jobs), procs),
          flush=True)
    from multiprocessing import Pool
    done = 0
    with Pool(procs, initializer=_init) as pool:
        for results in pool.imap_unordered(_job, jobs):
            with open(out_path, "a", encoding="utf-8") as f:
                for r in results:
                    f.write(json.dumps(r, ensure_ascii=False) + "\n")
            done += len(results)
            print("done %d" % done, flush=True)
    print("ALL DONE", flush=True)


if __name__ == "__main__":
    main()
