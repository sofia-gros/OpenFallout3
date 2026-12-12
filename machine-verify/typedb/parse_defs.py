#!/usr/bin/env python3
"""Stage 2: parse every distinct struct definition standalone.

Uses gen8's decl.parse_block (read-only import). A definition that
lays out standalone is recorded with its full layout + method table;
one that does not is recorded as unresolved (dependency retry happens
in resolve_types.py). Template handling mirrors gen.struct_consensus:
a single type parameter is seeded with a dummy one-pointer struct;
multi-parameter templates are classified, not parsed.

Output: defs_parsed.jsonl
"""
import json
import os
import re
import sys
from multiprocessing import Pool

HERE = os.path.dirname(os.path.abspath(__file__))
GEN8 = os.path.join(os.path.dirname(HERE), "gen8")
sys.path.insert(0, GEN8)

import decl  # noqa: E402


def jtype(t):
    """decl type tuple -> JSON-safe nested lists."""
    if isinstance(t, tuple):
        return [jtype(x) for x in t]
    return t


def layout_record(st):
    fields = []
    for fname in st["fields"]:
        fields.append([fname, st["offsets"].get(fname),
                       jtype(st["fields"][fname])])
    return {
        "size": st["size"], "align": st["align"],
        "extent": st.get("extent", st["size"]),
        "has_vtable": st["has_vtable"], "has_bitfield": st["has_bitfield"],
        "bases": list(st["bases"]), "base_offsets": st["base_offsets"],
        "own_fields": list(st["own_fields"]), "fields": fields,
    }


def sig_of(entry):
    return {
        "ret": repr(entry["ret"]),
        "params": [repr(p[0]) for p in entry["params"]],
        "cc": entry.get("cc"), "virtual": bool(entry.get("virtual")),
        "static": bool(entry.get("static")),
        "body": entry.get("body_toks") is not None,
    }


def layout_sig(lr):
    return repr((lr["size"], lr["align"], tuple(sorted(
        (f[0], repr(f[2]), -1 if f[1] is None else f[1])
        for f in lr["fields"]))))


def parse_one(rec):
    try:
        return _parse_one(rec)
    except Exception as e:  # noqa: BLE001 - one bad def must not kill the pool
        return {"name": rec["name"], "hash": rec["hash"],
                "unit": rec["unit"], "origin": rec["origin"],
                "tparams": rec["tparams"], "status": "parse_exception",
                "error": "%s: %s" % (type(e).__name__, e)}


def _parse_one(rec):
    name = rec["name"]
    out = {"name": name, "hash": rec["hash"], "unit": rec["unit"],
           "origin": rec["origin"], "tparams": rec["tparams"]}
    text = rec["text"]
    prefix = ""
    tp = rec["tparams"]
    if tp is not None:
        parts = [p.strip() for p in tp.split(",")]
        pnames = []
        ok = True
        for p in parts:
            mm = re.match(r"(?:class|typename)\s+([A-Za-z_]\w*)$", p)
            if not mm:
                ok = False
                break
            pnames.append(mm.group(1))
        if not ok or len(pnames) != 1:
            out["status"] = "template_skip"
            return out
        prefix = "struct %s { void* _dummy; };\n" % pnames[0]
    try:
        info = decl.parse_block(prefix + text)
    except Exception as e:  # noqa: BLE001
        out["status"] = "parse_exception"
        out["error"] = "%s: %s" % (type(e).__name__, e)
        return out
    st = info.structs.get(name)
    if st is None:
        out["status"] = "absent"
        if info.errors:
            out["errors"] = info.errors[:3]
        return out
    if st.get("unresolved"):
        out["status"] = "unresolved"
        if info.errors:
            out["errors"] = info.errors[:3]
        return out
    lr = layout_record(st)
    out["status"] = "laid"
    out["layout"] = lr
    out["sig"] = layout_sig(lr)
    out["no_fields"] = len(st["fields"]) == 0
    out["methods"] = {m: [sig_of(e)] for m, e in st["methods"].items()}
    out["ctors"] = [sig_of(e) for e in st["ctors"]]
    return out


def main():
    recs = [json.loads(l) for l in open(os.path.join(HERE, "defs_text.jsonl"))]
    outp = os.path.join(HERE, "defs_parsed.jsonl")
    # resume: keep complete lines already written by an earlier run
    done_keys = set()
    if os.path.exists(outp):
        kept = []
        for l in open(outp):
            try:
                r = json.loads(l)
            except Exception:  # noqa: BLE001 - partial trailing line
                continue
            done_keys.add((r["name"], r["hash"]))
            kept.append(l if l.endswith("\n") else l + "\n")
        with open(outp, "w") as f:
            f.writelines(kept)
    todo = [r for r in recs if (r["name"], r["hash"]) not in done_keys]
    print("defs total %d, already parsed %d, todo %d"
          % (len(recs), len(done_keys), len(todo)), flush=True)
    done = 0
    with open(outp, "a") as f:
        with Pool(2) as pool:
            for r in pool.imap_unordered(parse_one, todo, chunksize=64):
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
                done += 1
                if done % 20000 == 0:
                    print("parsed", done, flush=True)
    print("done", done)


if __name__ == "__main__":
    main()
