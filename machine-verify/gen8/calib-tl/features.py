#!/usr/bin/env python3
"""Feature extraction over the 1,315 distinct gen8 full-run products.

Reads pc-results.jsonl (full-run outcomes) + pc-full/modules/**.rs and
emits features.jsonl, one record per distinct (def_unit, va) product:
kind, Rust-signature arg count / return class, construct scan of the
module text, def-unit row count. Used for stratified sampling and for
the report's population description. No generator code is run here.
"""
import collections
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
MOD = os.path.join(HERE, "pc-full", "modules")

rows = [json.loads(l) for l in open(os.path.join(HERE, "pc-results.jsonl"))]
ok = [r for r in rows if r["stage"] == "ok"]
prod = {}
for r in ok:
    prod[(r.get("def_unit", r["unit"]), r["va"])] = r

unit_rows = collections.Counter(u for (u, _v) in prod)

FN_RE = re.compile(r"pub fn (g[0-9a-f]{8}[^(]*)\((.*?)\)\s*(?:->\s*([^\{]+?))?\s*\{",
                   re.S)


def ret_class(rust_ret):
    if rust_ret is None or rust_ret.strip() in ("", "()"):
        return "void"
    t = rust_ret.strip()
    if t == "f32":
        return "f32"
    if t == "f64":
        return "f64"
    return "int"


def constructs(text):
    feats = set()
    if "env.fix" in text:
        feats.add("フィクスチャ読取")
    if "env.set_fix" in text:
        feats.add("フィクスチャ書込")
    if re.search(r"env\.(g|cell|gptr)\b", text):
        feats.add("グローバル読取")
    if re.search(r"env\.set_(g|cell|gptr)\b", text):
        feats.add("グローバル書込")
    if re.search(r"\bf32\b|\bf64\b|env\.x87_|env\.r24\b", text):
        feats.add("浮動小数点")
    if "env.print" in text:
        feats.add("診断print")
    if re.search(r"\bif\s", text):
        feats.add("条件分岐")
    callees = set(re.findall(r"\b(g[0-9a-f]{8})_fn_\d+\(", text))
    if len(callees) > 1:
        feats.add("他関数呼出")
    if re.search(r"env\.(ptr_add|ptr_key|obj_base)\b", text):
        feats.add("ポインタ演算")
    if "env.alloc" in text:
        feats.add("アロケーション")
    return sorted(feats)


out = []
for (unit, va), r in sorted(prod.items()):
    text = open(os.path.join(MOD, unit, va + ".rs"), encoding="utf-8").read()
    target = "g" + va
    m = None
    for cand in FN_RE.finditer(text):
        if cand.group(1).startswith(target):
            m = cand
            break
    args = []
    ret = None
    if m:
        argstr = m.group(2).strip()
        if argstr:
            args = [a for a in argstr.split(",") if a.strip()]
        ret = m.group(3)
    n_args = max(0, len(args) - 1)  # first arg is env
    out.append({
        "va": va, "unit": r["unit"], "def_unit": unit,
        "kind": r["kind"], "synth": r.get("synth", False),
        "n_args": n_args, "ret_class": ret_class(ret),
        "constructs": constructs(text),
        "unit_rows": unit_rows[unit],
        "module_bytes": len(text.encode("utf-8")),
    })

with open(os.path.join(HERE, "features.jsonl"), "w") as f:
    for rec in out:
        f.write(json.dumps(rec, ensure_ascii=False) + "\n")
print("products:", len(out))
print("kind:", collections.Counter(r["kind"] for r in out))
print("ret:", collections.Counter(r["ret_class"] for r in out))
print("kind x ret:", collections.Counter((r["kind"], r["ret_class"]) for r in out))
