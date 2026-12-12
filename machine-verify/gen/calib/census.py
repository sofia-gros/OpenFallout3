#!/usr/bin/env python3
"""Census of the 311 generated general rows: signatures, globals, constructs.

Regenerates each row with the generator's own entry points (transpile_target
+ emit_adapter / emit_adapter_method) and records what the harness would
need to drive it. Output: calib/census.jsonl + summary on stdout.
"""
import json
import os
import re
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import gen  # noqa: E402
import extract  # noqa: E402
from emit import GenFail  # noqa: E402
from cpp import ParseError  # noqa: E402

GEN_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = os.path.expanduser("~/workspace/openfallout3/playercam-work/Fallout3.exe")
img = extract.Image(EXE)

ROWS = []
for line in open(os.path.join(GEN_DIR, "out", "coverage_remaining.jsonl")):
    r = json.loads(line)
    if r.get("ok"):
        ROWS.append(r)
print("rows:", len(ROWS))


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
    """Scan emitted Rust + canon bodies of all emitted functions for the
    constructs the translation rules exercised."""
    rust = "\n".join(em.emitted)
    feats = set()
    if len(em.functions) + len(em.methods) > 1:
        feats.add("ブロック内呼出")
    if "env.print" in rust or ".print(" in rust:
        feats.add("診断print")
    if re.search(r"\.g::<|\.cell::<|\.g\(|\.cell\(", rust):
        feats.add("グローバル読取")
    if "set_g" in rust or "set_cell" in rust:
        feats.add("グローバル書込")
    if ".fix::<" in rust or "fix::<" in rust:
        feats.add("フィクスチャ読取")
    if "set_fix" in rust:
        feats.add("フィクスチャ書込")
    if re.search(r"\bwhile\b|\bloop\b|\bfor\b", rust):
        feats.add("反復")
    if rust.count("if ") >= 1:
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
    if "?" in body and "?:" in body.replace(" ", ""):
        feats.add("三項演算子")
    if re.search(r"<<|>>|&|\||\^|~", body):
        feats.add("ビット演算")
    if body.count("return") > 1:
        feats.add("複数return")
    return sorted(feats)


out = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "census.jsonl"), "w")
sig_counter = Counter()
adapter_fail = Counter()
for r in ROWS:
    rec = {"va": r["va"], "unit": r["unit"], "gt": r["gt"], "cls": r["cls"]}
    try:
        text, em, tinfo = gen.transpile_target(r["unit"], r["va"], img)
        rec["kind"] = tinfo["kind"]
        rec["used_unit"] = tinfo["unit"]
        fn = tinfo["entry"]
        rec["params"] = [type_str(p[0]) for p in fn["params"]]
        rec["ret"] = type_str(fn["ret"])
        rec["globals"] = [{"name": gb.canon_name, "ty": type_str(gb.ty),
                           "kind": gb.kind} for gb in em.global_list]
        rec["constructs"] = constructs_of(em, tinfo["info"])
        sig_counter[("ret=" + rec["ret"], "params=" + ",".join(rec["params"]))] += 1
        try:
            if tinfo["kind"] == "free":
                _a = gen.emit_adapter(r["va"], tinfo["info"], tinfo["name"], em)
            else:
                _a = gen.emit_adapter_method(r["va"], tinfo, em)
            rec["adapter"] = "ok"
        except GenFail as e:
            rec["adapter"] = "fail: " + str(e)
            adapter_fail[str(e)[:60]] += 1
    except (GenFail, ParseError) as e:
        rec["error"] = "%s: %s" % (type(e).__name__, e)
    except Exception as e:  # noqa: BLE001
        rec["error"] = "EXC %s: %s" % (type(e).__name__, e)
    out.write(json.dumps(rec, ensure_ascii=False) + "\n")
out.close()
errs = Counter()
print("== signature shapes (top 40)")
for k, v in sig_counter.most_common(40):
    print(v, k)
print("== adapter failures:", dict(adapter_fail))
