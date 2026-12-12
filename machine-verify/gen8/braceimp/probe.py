#!/usr/bin/env python3
"""Probe: classify every INIT_LIST_EXPR occurrence in the brace-init
rows (context, target type, arity, nesting, designators, partiality).

Usage: probe.py <rows.jsonl> <out.jsonl> [procs]
Reuses convertimp/driver.py locate machinery with the patched adapter.
"""
import importlib.util
import json
import os
import re
import sys
import collections

HERE = os.path.dirname(os.path.abspath(__file__))
GEN8 = os.path.dirname(HERE)
sys.path.insert(0, GEN8)
sys.path.insert(0, os.path.join(GEN8, "work"))
sys.path.insert(0, os.path.join(GEN8, "convertimp"))

import driver as drv  # noqa: E402

ADAPTER = os.path.join(GEN8, "convertimp", "work", "adapter.py")

_DESIG_RE = re.compile(r"(?:^|[{,]\s*)(?:\.\s*[A-Za-z_]\w*|\[\s*[^\]]+\])\s*=")


def _type_info(t):
    from clang import cindex as C
    info = {"kind": str(t.kind).split(".")[-1], "spelling": t.spelling}
    if t.kind == C.TypeKind.RECORD:
        d = t.get_declaration()
        fields = []
        if d is not None:
            for ch in d.get_children():
                if ch.kind == C.CursorKind.FIELD_DECL:
                    fields.append(ch.spelling)
        info["fields"] = fields
    elif t.kind == C.TypeKind.CONSTANTARRAY:
        info["elem_count"] = t.element_count
        info["elem_kind"] = str(t.element_type.kind).split(".")[-1]
    return info


def _walk(c, path, out, src_text):
    from clang import cindex as C
    CK = C.CursorKind
    if c.kind == CK.INIT_LIST_EXPR:
        ext = c.extent
        text = ""
        if ext.start.file is not None and \
                ext.start.file.name == (c.translation_unit.spelling
                                       if c.translation_unit else None):
            text = src_text[ext.start.offset:ext.end.offset]
        kids = list(c.get_children())
        rec = {
            "path": [str(p).split(".")[-1] for p in path],
            "type": _type_info(c.type),
            "n_children": len(kids),
            "child_kinds": [str(x.kind).split(".")[-1] for x in kids],
            "designator_text": bool(_DESIG_RE.search(text)),
            "text": text[:300],
        }
        out.append(rec)
    for ch in c.get_children():
        _walk(ch, path + [c.kind], out, src_text)


def _job(job):
    _unit, rows = job
    res = []
    for row in rows:
        r = {"va": row["va"], "unit": row["unit"]}
        found, stage, reason = drv._locate(row)
        if found is None:
            r.update(found=False, stage=stage, reason=reason)
            res.append(r)
            continue
        cu, cur, def_unit = found
        r["def_unit"] = def_unit
        try:
            with open(cu.path, encoding="utf-8", errors="replace") as f:
                src = f.read()
        except OSError:
            src = ""
        nodes = []
        _walk(cur, [], nodes, src)
        r["nodes"] = nodes
        res.append(r)
    return res


def main():
    rows_path, out_path = sys.argv[1], sys.argv[2]
    procs = int(sys.argv[3]) if len(sys.argv) > 3 else 2
    rows = [json.loads(l) for l in open(rows_path, encoding="utf-8")]
    done_keys = set()
    if os.path.exists(out_path):
        for l in open(out_path, encoding="utf-8"):
            r = json.loads(l)
            done_keys.add((r["va"], r["unit"]))
    rows = [r for r in rows
            if (r["va"].lower(), r["unit"]) not in done_keys]
    print("resume: %d done, %d to go" % (len(done_keys), len(rows)),
          flush=True)
    by_unit = collections.defaultdict(list)
    for r in rows:
        by_unit[r["unit"]].append({"va": r["va"].lower(), "unit": r["unit"]})
    jobs = list(by_unit.items())
    print("rows=%d units=%d" % (len(rows), len(jobs)), flush=True)
    from multiprocessing import Pool
    with Pool(procs, initializer=drv._init, initargs=(ADAPTER,)) as p, \
            open(out_path, "a", encoding="utf-8") as f:
        for results in p.imap_unordered(_job, jobs):
            for r in results:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
            f.flush()
    print("done", flush=True)


if __name__ == "__main__":
    main()
