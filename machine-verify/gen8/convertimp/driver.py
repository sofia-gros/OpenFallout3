#!/usr/bin/env python3
"""Convert-stage-only driver for the gen8 total-lowering pipeline.

Replicates e2e.attempt() up to and including the adapter convert stage
(resolve -> candidate units -> clang locate -> ClangUnit.convert), with
the adapter module loaded from an explicit path so the baseline and a
patched adapter can be measured against identical surroundings.

Usage: driver.py <adapter_path> <rows.jsonl> <out.jsonl> [procs]
Rows are {va, unit}. Output adds: stage (resolve|locate|convert|past),
reason, def_unit. Resumable: rows already in the out file are skipped.
Jobs are grouped by nominal unit; each worker holds at most one job's
ClangUnits at a time (dropped after the job) to bound memory.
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


def _init(adapter_path):
    global _adapter, _gen, _xindex
    _adapter = _load_adapter(adapter_path)
    import gen
    import xindex
    _gen = gen
    _xindex = xindex


def _locate(row):
    """Returns (cu, cur, def_unit) or (None, reason_stage, reason)."""
    from emit import GenFail  # noqa: F401  (gen.resolve_target raises it)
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
    return None, "locate", "not located in %d candidate units" % len(cands)


def _attempt(row):
    t0 = time.perf_counter()
    res = {"va": row["va"].lower(), "unit": row["unit"]}
    found, stage, reason = _locate(row)
    if found is None:
        res.update(stage=stage, reason=reason,
                   secs=time.perf_counter() - t0)
        return res
    cu, cur, def_unit = found
    res["def_unit"] = def_unit
    try:
        cu.convert(cur)
    except _adapter.Fail as e:
        res.update(stage="convert", reason=e.reason,
                   secs=time.perf_counter() - t0)
        return res
    except Exception as e:  # noqa: BLE001
        res.update(stage="convert",
                   reason="EXC %s: %s" % (type(e).__name__, e),
                   secs=time.perf_counter() - t0)
        return res
    res.update(stage="past", secs=time.perf_counter() - t0)
    return res


def _job(job):
    _unit, rows = job
    return [_attempt(r) for r in rows]


def main():
    adapter_path, rows_path, out_path = sys.argv[1], sys.argv[2], sys.argv[3]
    procs = int(sys.argv[4]) if len(sys.argv) > 4 else 2
    rows = [json.loads(l) for l in open(rows_path, encoding="utf-8")]
    seen = set()
    uniq = []
    for r in rows:
        k = (r["va"].lower(), r["unit"])
        if k in seen:
            continue
        seen.add(k)
        uniq.append({"va": r["va"].lower(), "unit": r["unit"]})
    rows = uniq
    done_keys = set()
    if os.path.exists(out_path):
        for l in open(out_path, encoding="utf-8"):
            r = json.loads(l)
            done_keys.add((r["va"], r["unit"]))
    rows = [r for r in rows if (r["va"], r["unit"]) not in done_keys]
    print("resume: %d done, %d to go" % (len(done_keys), len(rows)),
          flush=True)
    by_unit = collections.defaultdict(list)
    for r in rows:
        by_unit[r["unit"]].append(r)
    jobs = list(by_unit.items())
    print("rows=%d units=%d procs=%d adapter=%s"
          % (len(rows), len(jobs), procs, adapter_path), flush=True)
    from multiprocessing import Pool
    done = 0
    past = 0
    t_start = time.perf_counter()
    with Pool(procs, initializer=_init, initargs=(adapter_path,)) as p, \
            open(out_path, "a", encoding="utf-8") as f:
        for results in p.imap_unordered(_job, jobs):
            for r in results:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
                done += 1
                if r["stage"] == "past":
                    past += 1
            f.flush()
            print("done %d/%d past=%d elapsed=%.0fs" % (
                done, len(rows), past, time.perf_counter() - t_start),
                flush=True)
    print("TOTAL rows=%d past=%d" % (len(rows), past), flush=True)


if __name__ == "__main__":
    main()
