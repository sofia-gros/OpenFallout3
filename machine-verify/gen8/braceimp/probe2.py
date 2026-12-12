#!/usr/bin/env python3
"""Probe 2: for ELABORATED/RECORD-typed INIT_LIST nodes, record the
canonical field count (own fields + base count) vs the child count,
to measure struct partial initialization."""
import importlib.util
import json
import os
import sys
import collections

HERE = os.path.dirname(os.path.abspath(__file__))
GEN8 = os.path.dirname(HERE)
sys.path.insert(0, GEN8)
sys.path.insert(0, os.path.join(GEN8, "work"))
sys.path.insert(0, os.path.join(GEN8, "convertimp"))

import driver as drv  # noqa: E402

ADAPTER = os.path.join(GEN8, "convertimp", "work", "adapter.py")


def _walk(c, out):
    from clang import cindex as C
    CK = C.CursorKind
    if c.kind == CK.INIT_LIST_EXPR:
        t = c.type
        rec = {"kind": str(t.kind).split(".")[-1],
               "spelling": t.spelling,
               "n": len(list(c.get_children()))}
        can = t.get_canonical()
        if can.kind == C.TypeKind.RECORD:
            d = can.get_declaration()
            nf = 0
            nb = 0
            if d is not None:
                for ch in d.get_children():
                    if ch.kind == CK.FIELD_DECL:
                        nf += 1
                    elif ch.kind == CK.CXX_BASE_SPECIFIER:
                        nb += 1
            rec["fields"] = nf
            rec["bases"] = nb
        out.append(rec)
    for ch in c.get_children():
        _walk(ch, out)


def _job(job):
    _unit, rows = job
    res = []
    for row in rows:
        r = {"va": row["va"], "unit": row["unit"]}
        found, stage, reason = drv._locate(row)
        if found is None:
            r["found"] = False
            res.append(r)
            continue
        cu, cur, def_unit = found
        nodes = []
        _walk(cur, nodes)
        r["nodes"] = [n for n in nodes if "fields" in n]
        res.append(r)
    return res


def main():
    rows = [json.loads(l) for l in open(
        os.path.join(HERE, "data", "brace_rows.jsonl"), encoding="utf-8")]
    by_unit = collections.defaultdict(list)
    for r in rows:
        by_unit[r["unit"]].append({"va": r["va"].lower(),
                                   "unit": r["unit"]})
    from multiprocessing import Pool
    out_path = os.path.join(HERE, "data", "probe2_out.jsonl")
    with Pool(2, initializer=drv._init, initargs=(ADAPTER,)) as p, \
            open(out_path, "w", encoding="utf-8") as f:
        for results in p.imap_unordered(_job, list(by_unit.items())):
            for r in results:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
            f.flush()
    print("done", flush=True)


if __name__ == "__main__":
    main()
