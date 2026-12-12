#!/usr/bin/env python3
"""Regenerate the 311 pilot-coverage general rows against a frozen
generator snapshot and save per-row Rust + adapter + manifest.

Usage: regen.py <snapshot_dir> <out_dir>
The snapshot dir must contain gen.py/emit.py/... (a copy of gen/).
Appends to <out_dir>/manifest.jsonl; rows already in the manifest are
skipped (resume-capable).
"""
import json
import os
import re
import sys

SNAP = os.path.abspath(sys.argv[1])
OUT = os.path.abspath(sys.argv[2])
os.makedirs(OUT, exist_ok=True)
sys.path.insert(0, SNAP)

import gen  # noqa: E402
import extract  # noqa: E402
from emit import GenFail  # noqa: E402
from cpp import ParseError  # noqa: E402

img = extract.Image()

ROWS = []
for line in open(os.path.join(os.path.dirname(SNAP), "..", "out",
                              "coverage_remaining.jsonl")) \
        if os.path.exists(os.path.join(os.path.dirname(SNAP), "..", "out",
                                       "coverage_remaining.jsonl")) \
        else open(os.path.expanduser(
            "~/workspace/openfallout3/machine-verify/gen/out/coverage_remaining.jsonl")):
    r = json.loads(line)
    if r.get("ok"):
        ROWS.append(r)

done = set()
mpath = os.path.join(OUT, "manifest.jsonl")
if os.path.exists(mpath):
    for line in open(mpath):
        done.add(json.loads(line)["va"])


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


def constructs_of(em, info):
    rust = "\n".join(em.emitted)
    feats = set()
    if len(em.functions) + len(em.methods) > 1:
        feats.add("ブロック内呼出")
    if ".print(" in rust:
        feats.add("診断print")
    if re.search(r"\.g::<|\.cell::<", rust):
        feats.add("グローバル読取")
    if "set_g" in rust or "set_cell" in rust:
        feats.add("グローバル書込")
    if "fix::<" in rust:
        feats.add("フィクスチャ読取")
    if "set_fix" in rust:
        feats.add("フィクスチャ書込")
    if re.search(r"\bwhile\b|\bloop\b|\bfor\b", rust):
        feats.add("反復")
    if "if " in rust:
        feats.add("条件分岐")
    bodies = []
    for name in em.functions:
        fn = info.functions.get(name)
        if fn and fn.get("body_toks"):
            bodies.append("".join(t.text for t in fn["body_toks"]))
    body = " ".join(bodies)
    if re.search(r"\bf32\b|\bf64\b", rust):
        feats.add("浮動小数点")
    if "006195d0" in body:
        feats.add("診断print")
    if "&&" in body or "||" in body:
        feats.add("短絡評価")
    if re.search(r"<<|>>|\^", body):
        feats.add("ビット演算")
    if body.count("return") > 1:
        feats.add("複数return")
    return sorted(feats)


mf = open(mpath, "a")
n_ok = n_fail = 0
for r in ROWS:
    if r["va"] in done:
        continue
    rec = {"va": r["va"], "unit": r["unit"], "gt": r["gt"], "cls": r["cls"]}
    try:
        text, em, tinfo = gen.transpile_target(r["unit"], r["va"], img)
        rec["kind"] = tinfo["kind"]
        rec["used_unit"] = tinfo["unit"]
        fn = tinfo["entry"]
        rec["params"] = [type_str(p[0]) for p in fn["params"]]
        rec["param_names"] = [p[1] for p in fn["params"]]
        rec["ret"] = type_str(fn["ret"])
        rec["globals"] = [{"name": gb.canon_name, "ty": type_str(gb.ty),
                           "kind": gb.kind} for gb in em.global_list]
        rec["constructs"] = constructs_of(em, tinfo["info"])
        open(os.path.join(OUT, r["va"] + ".rs"), "w").write(text + "\n")
        try:
            if tinfo["kind"] == "free":
                ad = gen.emit_adapter(r["va"], tinfo["info"], tinfo["name"], em)
            else:
                ad = gen.emit_adapter_method(r["va"], tinfo, em)
            open(os.path.join(OUT, r["va"] + ".adapter.rs"), "w").write(ad)
            rec["adapter"] = "ok"
        except Exception as e:  # noqa: BLE001
            rec["adapter"] = "fail: %s: %s" % (type(e).__name__, e)
        rec["regen"] = "ok"
        n_ok += 1
    except Exception as e:  # noqa: BLE001
        rec["regen"] = "fail"
        rec["reason"] = "%s: %s" % (type(e).__name__, e)
        n_fail += 1
    mf.write(json.dumps(rec, ensure_ascii=False) + "\n")
    mf.flush()
mf.close()
print("regen ok=%d fail=%d (this run)" % (n_ok, n_fail))
