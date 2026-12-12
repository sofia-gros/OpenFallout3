#!/usr/bin/env python3
"""Regenerate the 384 sampled gen8 products with the exact bundle code
that produced the PC full run, capturing everything the calibration
needs: module text (byte-compared against the PC product), harness
adapter, signature/global metadata, and method-driver data.

The generation flow is e2e.attempt's, copied verbatim in structure
(resolve -> clang locate -> convert -> env -> verify -> emit); only
path constants are redirected to the bundle's local copies of the exe
and canon (identical bytes/text), and the libclang venv is symlinked.

Outputs (calib-tl/regen/):
  <va>.rs / <va>.adapter.rs   regenerated module / adapter
  manifest.jsonl              one record per sampled row (resumable)
Run under the gen8 venv python, 2 workers, jobs grouped by unit.
"""
import collections
import json
import os
import random
import sys
import time
from multiprocessing import Pool

HERE = os.path.dirname(os.path.abspath(__file__))
BUNDLE = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/gen8/rerun/vmrun/gen8")
BROOT = os.path.expanduser("~/workspace/openfallout3")
EXE = os.path.join(BROOT, "playercam-work", "Fallout3.exe")
CANON = os.path.join(BROOT, "f3_decomp")
OUT = os.path.expanduser("~/workspace/openfallout3/machine-verify/ci-records/batch2/calib/regen")
os.makedirs(OUT, exist_ok=True)

_img = None


def _init():
    global _img
    sys.path.insert(0, BUNDLE)
    sys.path.insert(0, os.path.join(BUNDLE, "work"))
    os.environ["GEN2_FORCE_CFG"] = "1"
    import extract
    extract.EXE_PATH = EXE
    extract.CANON_ROOT = CANON
    _img = extract.Image(EXE)
    import defindex
    defindex.CANON_ROOT = CANON
    defindex.UNITS_JSON = os.path.join(CANON, "build", "units.json")
    import adapter
    adapter.BASE = BROOT
    adapter.DECOMP = CANON
    adapter.HEADERS = os.path.join(
        BROOT, "machine-verify", "gen8", "headers")
    import xindex
    xindex.BASE = BROOT
    xindex.DECOMP = CANON
    xindex.CACHE = os.path.join(
        BROOT, "machine-verify", "gen8", "out", "xindex.json")


def type_str(t):
    if t is None:
        return "?"
    if t[0] == "prim":
        return t[1]
    if t[0] == "ptr":
        return type_str(t[1]) + "*"
    if t[0] == "ref":
        return type_str(t[1]) + "&"
    if t[0] == "struct":
        return "struct " + str(t[1])
    if t[0] == "array":
        return type_str(t[1]) + "[]"
    if t[0] == "funcptr":
        return "funcptr"
    return repr(t)


def ret_class(t):
    if t is None or t == ("prim", "void"):
        return "void"
    if t[0] == "prim":
        if t[1] == "float":
            return "f32"
        if t[1] == "double":
            return "f64"
        if t[1] == "bool":
            return "bool"
        return "int"
    if t[0] in ("ptr", "ref"):
        return "ptr"
    if t[0] == "struct":
        return "struct"
    return "other"


def _ser_type(t):
    if t is None:
        return None
    return [t[0]] + [_ser_type(x) if isinstance(x, tuple) else x
                     for x in t[1:]]


def attempt_full(row, feat):
    """e2e.attempt's flow with metadata capture. Returns a manifest
    record; module/adapter texts are written to OUT as side effects."""
    import gen
    import e2e
    import emit as emitmod
    from emit import GenFail
    from cpp import ParseError
    e2e._img = _img
    va = row["va"].lower()
    nominal = row["unit"]
    rec = {"va": va, "unit": nominal, "stratum": row.get("stratum"),
           "stratum_pop": row.get("stratum_pop"),
           "constructs": feat["constructs"] if feat else [],
           "synth_pop": row.get("synth", False)}
    try:
        unit_rel, dem = gen.resolve_target(nominal, va)
    except GenFail as e:
        rec.update(regen="fail", stage="resolve", reason=str(e))
        return rec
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
    import xindex
    cands = xindex.candidate_units(va, nominal, owner, name)
    if unit_rel and unit_rel not in cands:
        cands.insert(0, unit_rel)
    cu = cur = def_unit = None
    for u in cands:
        try:
            c = e2e._clang_unit(u)
        except Exception:  # noqa: BLE001
            continue
        cand_cur = c.locate_va(va)
        if cand_cur is None and name:
            if dkind in ("method", "ctor", "dtor") and owner:
                cand_cur = c.methods.get((owner, name))
            elif dkind == "free":
                cand_cur = c.free.get(name)
        if cand_cur is not None:
            cu, cur, def_unit = c, cand_cur, u
            break
    if cur is None:
        rec.update(regen="fail", stage="locate",
                   reason="not located in %d candidate units" % len(cands))
        return rec
    rec["def_unit"] = def_unit
    try:
        conv = cu.convert(cur)
    except Exception as e:  # noqa: BLE001
        rec.update(regen="fail", stage="convert",
                   reason=getattr(e, "reason", "%s: %s" % (type(e).__name__, e)))
        return rec
    try:
        info = gen._whole_info(def_unit)
    except Exception as e:  # noqa: BLE001
        rec.update(regen="fail", stage="env",
                   reason="%s: %s" % (type(e).__name__, e))
        return rec
    kind = owner2 = name2 = None
    try:
        entry, kind, owner2, name2, _info = gen._search_entry(
            info, va, dem, None) + (info,)
        synthesized = False
        clang_kind, clang_owner, _cn = e2e._cursor_key(cur)
        if len(entry["params"]) != len(conv["params"]) or (
                kind in ("method", "ctor", "dtor")
                and clang_owner is not None and owner2 is not None
                and clang_owner != owner2):
            rec.update(regen="fail", stage="verify",
                       reason="signature mismatch (as in full run guard)")
            return rec
    except GenFail:
        kind, owner2, name2 = e2e._cursor_key(cur)
        entry = {"ret": conv["ret"], "params": conv["params"],
                 "body_toks": [], "static": kind == "free" and
                 cur.kind.name == "CXX_METHOD", "init": conv["init"]}
        if kind == "free":
            info.functions[name2] = entry
        else:
            info.methods[(owner2, name2)] = entry
        synthesized = True
    rec["synth"] = synthesized
    try:
        em = gen.prepare_emitter(info, def_unit, _img)
        em.self_va = int(va, 16)
        em.name_prefix = "g" + va
        if kind == "free":
            em.ast_bodies[("free", name2)] = conv["stmts"]
            module = em.emit_target(name2)
            rust_fn = em.functions[name2]
        else:
            em.ast_bodies[("method", owner2, name2)] = conv["stmts"]
            module = em.emit_method_target(owner2, name2)
            rust_fn = em.methods[(owner2, name2)]
    except (GenFail, ParseError) as e:
        rec.update(regen="fail", stage="emit", reason=str(e))
        return rec
    except Exception as e:  # noqa: BLE001
        rec.update(regen="fail", stage="emit",
                   reason="EXC %s: %s" % (type(e).__name__, e))
        return rec
    # ---- captures
    rec["kind"] = kind
    rec["owner"] = owner2
    rec["name"] = name2
    rec["params"] = [type_str(p[0]) for p in entry["params"]]
    rec["param_names"] = [p[1] for p in entry["params"]]
    rec["ret"] = type_str(entry["ret"])
    rec["ret_class"] = ret_class(entry["ret"])
    globs = []
    for gb in em.global_list:
        try:
            sz = emitmod.type_size(gb.ty, info.structs)
        except Exception:  # noqa: BLE001
            sz = None
        globs.append({"name": gb.canon_name, "ty": type_str(gb.ty),
                      "kind": gb.kind, "size": sz, "idx": gb.idx})
    rec["globals"] = globs
    # byte-verify against the PC product
    pc_path = os.path.join(HERE, "pc-full", "modules", def_unit,
                           va + ".rs")
    try:
        pc_text = open(pc_path, encoding="utf-8").read()
        rec["byte_match"] = (pc_text == module)
    except OSError as e:
        rec["byte_match"] = False
        rec["byte_match_err"] = str(e)
    with open(os.path.join(OUT, va + ".rs"), "w", encoding="utf-8") as f:
        f.write(module)
    # adapter
    tinfo = {"unit": def_unit, "kind": kind, "owner": owner2,
             "name": name2, "entry": entry, "info": info,
             "rust_fn": rust_fn, "dem": dem}
    try:
        if kind == "free":
            ad = gen.emit_adapter(va, info, name2, em)
        else:
            ad = gen.emit_adapter_method(va, tinfo, em)
        with open(os.path.join(OUT, va + ".adapter.rs"), "w",
                  encoding="utf-8") as f:
            f.write(ad)
        rec["adapter"] = "ok"
    except Exception as e:  # noqa: BLE001
        rec["adapter"] = "fail: %s: %s" % (type(e).__name__, e)
    # method driver data
    if kind != "free":
        dd = {"va": va, "kind": kind, "owner": owner2, "name": name2,
              "static": bool(entry.get("static")),
              "params": [[_ser_type(p[0]), p[1]] for p in entry["params"]],
              "ret": _ser_type(entry["ret"]),
              "dem": None, "symbol": None, "struct": None}
        if dem:
            dd["dem"] = {"kind": dem.get("kind"),
                         "scopes": dem.get("scopes"),
                         "name": dem.get("name"),
                         "is_virtual": bool(dem.get("is_virtual")),
                         "first_comp": dem.get("first_comp")}
        try:
            import defindex
            dd["symbol"] = defindex.units_index().get(va, (None, ""))[1] or None
        except Exception:  # noqa: BLE001
            pass
        st = info.structs.get(owner2) if owner2 else None
        if st is not None:
            dd["struct"] = {
                "size": st.get("size"),
                "unresolved": bool(st.get("unresolved")),
                "fields": {fn: _ser_type(ft)
                           for fn, ft in (st.get("fields") or {}).items()},
                "offsets": dict(st.get("offsets") or {}),
            }
        rec["driver_data"] = dd
    rec["regen"] = "ok"
    return rec


def _job(job):
    _unit, rows_feats = job
    out = []
    for row, feat in rows_feats:
        try:
            out.append(attempt_full(row, feat))
        except Exception as e:  # noqa: BLE001
            out.append({"va": row["va"], "unit": row["unit"],
                        "regen": "fail", "stage": "exc",
                        "reason": "%s: %s" % (type(e).__name__, e)})
    return out


ROWS_JSON = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/ci-records/batch2/work/rows681.json")


def main():
    rows = json.load(open(ROWS_JSON))
    rows = [{"va": r["va"].lower(), "unit": r["unit"]} for r in rows]
    mpath = os.path.join(OUT, "manifest.jsonl")
    done = set()
    if os.path.exists(mpath):
        for l in open(mpath):
            done.add(json.loads(l)["va"])
    todo = [r for r in rows if r["va"] not in done]
    by_unit = collections.defaultdict(list)
    for r in todo:
        by_unit[r["unit"]].append((r, None))
    jobs = sorted(by_unit.items())
    print("targets=%d done=%d todo=%d unit-jobs=%d"
          % (len(rows), len(done), len(todo), len(jobs)), flush=True)
    t0 = time.time()
    with open(mpath, "a") as mf:
        with Pool(2, initializer=_init) as pool:
            for recs in pool.imap_unordered(_job, jobs):
                for rec in recs:
                    mf.write(json.dumps(rec, ensure_ascii=False) + "\n")
                mf.flush()
                ok = sum(1 for r in recs if r.get("regen") == "ok")
                print("unit done: %s rows=%d ok=%d elapsed=%.0fs"
                      % (recs[0]["unit"] if recs else "?",
                         len(recs), ok, time.time() - t0), flush=True)
    print("REGEN DONE", flush=True)


if __name__ == "__main__":
    main()
