#!/usr/bin/env python3
"""Stage 1: unified struct-definition census.

Loads gen8's struct_index2.json (built from .cpp files only) and
supplements it with class/struct definitions found in canon .h files
(same regex/brace matching as gen8 gen.struct_index), so the census
covers all 1,712+ canon units. Output: defs_text.jsonl, one record
per distinct (name, body-hash) definition.
"""
import hashlib
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
CANON_ROOT = os.path.expanduser("~/workspace/openfallout3/f3_decomp")
GEN8_OUT = os.path.join(MV, "gen8", "out")


def scan_file(text, rel, idx):
    pat = re.compile(r"(?:struct|class)\s+([A-Za-z_]\w*)\s*(?::[^{;]*)?\{")
    tpat = re.compile(r"template\s*<([^>]*)>\s*$")
    for m in pat.finditer(text):
        i = m.end() - 1
        depth = 0
        j = i
        while j < len(text):
            c = text[j]
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        if depth != 0:
            continue
        body = text[m.start():j + 1]
        norm = re.sub(r"\s+", " ", body)
        h = hashlib.sha1(norm.encode()).hexdigest()[:12]
        tm = tpat.search(text[max(0, m.start() - 200):m.start()])
        slot = idx.setdefault(m.group(1), {})
        if h not in slot:
            slot[h] = [rel, body, tm.group(1) if tm else None, "h"]


def main():
    with open(os.path.join(GEN8_OUT, "struct_index2.json")) as f:
        idx = json.load(f)
    n_cpp_names = len(idx)
    n_cpp_defs = sum(len(v) for v in idx.values())
    # mark cpp origin (4th element) without disturbing existing entries
    for v in idx.values():
        for h, rec in v.items():
            if len(rec) == 3:
                rec.append("cpp")
    # supplement from headers
    n_h = 0
    for dirpath, _dirs, files in os.walk(CANON_ROOT):
        for fn in files:
            if not fn.endswith(".h"):
                continue
            full = os.path.join(dirpath, fn)
            rel = os.path.relpath(full, CANON_ROOT)
            text = open(full, encoding="utf-8", errors="replace").read()
            before = sum(len(v) for v in idx.values())
            scan_file(text, rel, idx)
            n_h += sum(len(v) for v in idx.values()) - before
    out = os.path.join(HERE, "defs_text.jsonl")
    n = 0
    with open(out, "w") as f:
        for name in sorted(idx):
            for h in sorted(idx[name]):
                rel, body, tparams, origin = idx[name][h]
                f.write(json.dumps({
                    "name": name, "hash": h, "unit": rel,
                    "tparams": tparams, "origin": origin, "text": body,
                }, ensure_ascii=False) + "\n")
                n += 1
    stats = {"names_total": len(idx), "defs_total": n,
             "names_cpp_index": n_cpp_names, "defs_cpp_index": n_cpp_defs,
             "defs_added_from_headers": n_h}
    with open(os.path.join(HERE, "census_stats.json"), "w") as f:
        json.dump(stats, f, indent=1)
    print(json.dumps(stats))


if __name__ == "__main__":
    main()
