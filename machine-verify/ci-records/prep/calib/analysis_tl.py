#!/usr/bin/env python3
"""Per-row drivability analysis for the gen8 calibration sample.

Adapted from gen/calib/analysis.py: reads calib-tl/regen/manifest.jsonl
and produces analysis.jsonl in the same schema (plus kind/stratum),
with the used-global scan extended to the gen8 emitter's gptr API.
gt (ledger ground truth) is joined from gen2's coverage file, purely
as a reporting label.
"""
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
REG = os.path.join(HERE, "regen")

GB_PAT = re.compile(
    r"env\.(?:g|set_g|cell|set_cell|gptr|set_gptr)::?<[^>]*>\(\s*(\d+)"
    r"|env\.cell_string\(\s*(\d+)"
    r"|Str::Global\((\d+)\)")

GT = {}
cov = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/gen2/out/coverage_remaining.jsonl")
if os.path.exists(cov):
    for l in open(cov):
        r = json.loads(l)
        GT[(r["va"].lower(), r["unit"])] = r.get("gt")


def ret_class(ret):
    if ret == "void":
        return "void"
    if ret == "float":
        return "f32"
    if ret == "double":
        return "f64"
    if ret == "bool":
        return "u8"
    if ret in ("char", "signed char", "unsigned char"):
        return "u8"
    if ret in ("short", "unsigned short"):
        return "u16"
    if ret.endswith("*"):
        return "ptr"
    if ret.startswith("struct"):
        return "struct"
    return "u32"


def param_class(p):
    if p == "float":
        return {"kind": "f32"}
    if p == "double":
        return {"kind": "f64"}
    if p in ("unsigned short",):
        return {"kind": "u16"}
    if p == "bool":
        return {"kind": "bool"}
    if p.endswith("*"):
        inner = p[:-1].strip()
        return {"kind": "ptr", "pointee": inner}
    if p.startswith("struct"):
        return {"kind": "struct"}
    return {"kind": "i32"}


def main():
    out = open(os.path.join(HERE, "analysis.jsonl"), "w")
    stats = {"rows": 0, "no_adapter": 0, "args_gt8": 0}
    for line in open(os.path.join(REG, "manifest.jsonl")):
        r = json.loads(line)
        if r["regen"] != "ok":
            continue
        stats["rows"] += 1
        va = r["va"]
        body = open(os.path.join(REG, va + ".rs")).read()
        used = set()
        for m in GB_PAT.finditer(body):
            for g in m.groups():
                if g is not None:
                    used.add(int(g))
        used_globals = []
        for idx in sorted(used):
            if idx < len(r["globals"]):
                g = dict(r["globals"][idx])
                g["idx"] = idx
                used_globals.append(g)
        adapter = ""
        apath = os.path.join(REG, va + ".adapter.rs")
        if os.path.exists(apath):
            adapter = open(apath).read()
        rec = {
            "va": va,
            "unit": r["def_unit"],
            "gt": GT.get((va, r["unit"]), ""),
            "kind": r["kind"],
            "stratum": r.get("stratum"),
            "ret": r["ret"],
            "ret_class": ret_class(r["ret"]),
            "args": [param_class(p) for p in r["params"]],
            "param_types": r["params"],
            "used_globals": used_globals,
            "n_globals_bound": len(r["globals"]),
            "uses_print": "env.print(" in body,
            "uses_alloc": "env.alloc(" in body,
            "adapter_ok": r.get("adapter") == "ok",
            "constructs": r["constructs"],
        }
        if len(rec["args"]) > 8:
            stats["args_gt8"] += 1
        if not rec["adapter_ok"]:
            stats["no_adapter"] += 1
        out.write(json.dumps(rec, ensure_ascii=False) + "\n")
    out.close()
    print(stats)


if __name__ == "__main__":
    main()
