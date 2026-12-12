#!/usr/bin/env python3
"""Staged probe over the run2 'declaration only' bucket rows.

For each row: re-run gen.transpile_target with the gen4 snapshot code,
logging every resolver/search event (monkeypatched) and the innermost
raise site (file:line) of any failure. Output: out/probe_results.jsonl.
"""
import json
import os
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gen  # noqa: E402
import extract  # noqa: E402

BASE = os.path.expanduser("~/workspace/openfallout3/machine-verify")
EXE = os.path.expanduser("~/workspace/openfallout3/playercam-work/Fallout3.exe")
img = extract.Image(EXE)

LOG = []

_orig_method = gen.make_method_resolver
_orig_extern = gen.make_extern_resolver
_orig_search = gen._search_entry


def _params_repr(param_types):
    if param_types is None:
        return None
    try:
        return [repr(p)[:120] for p in param_types]
    except Exception:
        return ["<?>"]


def make_method_resolver():
    inner = _orig_method()

    def resolve(owner, name, param_types):
        ev = {"res": "method", "owner": owner, "name": name,
              "params": _params_repr(param_types)}
        try:
            r = inner(owner, name, param_types)
            ev["ok"] = True
            LOG.append(ev)
            return r
        except Exception as e:  # noqa: BLE001
            ev["ok"] = False
            ev["msg"] = str(e)[:200]
            LOG.append(ev)
            raise

    return resolve


def make_extern_resolver():
    inner = _orig_extern()

    def resolve(name):
        ev = {"res": "extern", "name": name}
        try:
            r = inner(name)
            ev["ok"] = True
            LOG.append(ev)
            return r
        except Exception as e:  # noqa: BLE001
            ev["ok"] = False
            ev["msg"] = str(e)[:200]
            LOG.append(ev)
            raise

    return resolve


def search_entry(info, va, dem, ref):
    ev = {"res": "search", "va": va}
    try:
        r = _orig_search(info, va, dem, ref)
        ev.update({"ok": True, "kind": r[1], "owner": r[2], "name": r[3]})
        LOG.append(ev)
        return r
    except Exception as e:  # noqa: BLE001
        ev.update({"ok": False, "msg": str(e)[:200]})
        LOG.append(ev)
        raise


gen.make_method_resolver = make_method_resolver
gen.make_extern_resolver = make_extern_resolver
gen._search_entry = search_entry


def raise_site(e):
    tb = traceback.extract_tb(e.__traceback__)
    site = None
    for fr in tb:
        base = os.path.basename(fr.filename)
        if base in ("gen.py", "emit.py", "decl.py", "cpp.py", "cfg.py"):
            site = "%s:%d:%s" % (base, fr.lineno, fr.name)
    return site


def main():
    lo = int(sys.argv[1]) if len(sys.argv) > 1 else 0
    hi = int(sys.argv[2]) if len(sys.argv) > 2 else None
    outname = sys.argv[3] if len(sys.argv) > 3 else "probe_results.jsonl"
    rows = []
    with open(os.path.join(BASE, "gen2", "out", "coverage_run2.jsonl")) as f:
        for line in f:
            r = json.loads(line)
            if r.get("bucket") == "宣言のみ・本体なし":
                rows.append(r)
    rows = rows[lo:hi]
    print("rows:", len(rows), flush=True)
    outpath = os.path.join(HERE, "out", outname)
    t0 = time.perf_counter()
    with open(outpath, "w") as out:
        for i, row in enumerate(rows):
            del LOG[:]
            rec = {"va": row["va"], "unit": row["unit"], "gt": row.get("gt"),
                   "run2_reason": row["reason"]}
            try:
                gen.transpile_target(row["unit"], row["va"], img)
                rec["ok"] = True
            except Exception as e:  # noqa: BLE001
                rec["ok"] = False
                rec["fail_site"] = raise_site(e)
                rec["fail_msg"] = str(e)[:300]
                rec["fail_type"] = type(e).__name__
            rec["events"] = list(LOG)
            out.write(json.dumps(rec, ensure_ascii=False) + "\n")
            out.flush()
            if (i + 1) % 200 == 0:
                print("%d/%d elapsed=%.0fs" % (
                    i + 1, len(rows), time.perf_counter() - t0), flush=True)
    print("done secs=%.0f" % (time.perf_counter() - t0), flush=True)


if __name__ == "__main__":
    main()
