#!/usr/bin/env python3
"""Per-row drivability analysis for the 287 regenerated rows.

Reads regen_gen2/manifest.jsonl + the emitted .rs/.adapter.rs files and
produces analysis.jsonl with: return class, per-arg adapter handling,
used global indices (from the emitted body), print/alloc usage.
"""
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
REG = os.path.join(HERE, "regen_gen2")

GB_PAT = re.compile(
    r"env\.(?:g|set_g|cell|set_cell)::?<[^>]*>\(\s*(\d+)"
    r"|env\.cell_string\(\s*(\d+)"
    r"|Str::Global\((\d+)\)")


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
    return "u32"  # int / unsigned int / long / enums / i64 low word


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
            "unit": r["used_unit"],
            "gt": r["gt"],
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
