#!/usr/bin/env python3
"""Resolve case-file SET placeholders against per-unit stubmaps.

A decl global may have several stub cells in one unit (the decompiler
declared the same VA-global in multiple namespaces). All candidates
are the same logical global, so: SET writes every candidate cell with
the same bytes (clamped to each cell's allocation), and the GB table
lists every candidate for the differ's written-copy selection.

Globals with no D/T entry are unit-defined (canon uses its compiled-in
state; the SET line is kept for the Rust side and recorded).
Usage: py resolve_sets.py <calib_dir>
"""
import json
import os
import re
import sys

CALIB = sys.argv[1]
meta = json.load(open(os.path.join(CALIB, "casemeta.json"), encoding="utf-8"))


def base_name(mangled):
    s = mangled.lstrip("?")
    if s.startswith("__imp_"):
        s = s[len("__imp_"):].lstrip("?")
    return s.split("@")[0]


def parse_stubmap(path):
    entries = []  # (kind, off, name)
    totals = {}
    for line in open(path):
        parts = line.split()
        if len(parts) >= 3 and parts[0] in ("D", "T", "I"):
            entries.append((parts[0], int(parts[1]), parts[2]))
        elif len(parts) == 3 and parts[0] == "A":
            totals[parts[1]] = int(parts[2])
    alloc = {}
    for kind in ("D", "T", "I"):
        es = sorted((e for e in entries if e[0] == kind), key=lambda e: e[1])
        for i, (k, off, name) in enumerate(es):
            nxt = es[i + 1][1] if i + 1 < len(es) else totals.get(
                "bss" if kind == "D" else "tls", off + 4096)
            alloc[(k, name)] = max(0, nxt - off)
    return entries, alloc


def tag_of(unit):
    return re.sub(r"[^A-Za-z0-9]+", "_", unit).strip("_")


def main():
    os.makedirs(os.path.join(CALIB, "cases_resolved"), exist_ok=True)
    gb_tables = {}
    stats = {"set_lines_resolved": 0, "set_lines_unresolved": 0,
             "globals_multi": 0, "globals_none": 0, "clamped": 0}
    tags = sorted({tag_of(m["unit"]) for m in meta.values()})
    for tag in tags:
        entries, alloc = parse_stubmap(
            os.path.join(CALIB, "stubs", "stubmap_%s.txt" % tag))
        by_base = {}
        for kind, off, name in entries:
            if kind in ("D", "T"):
                by_base.setdefault(base_name(name), []).append((kind, name))

        def candidates(decl_name):
            return by_base.get(decl_name, [])

        for va, m in meta.items():
            if tag_of(m["unit"]) != tag:
                continue
            ents = []
            for g in m["used_globals"]:
                cands = candidates(g["name"])
                if not cands:
                    stats["globals_none"] += 1
                    ents.append({"name": g["name"],
                                 "unresolved": "not-in-stubmap"})
                    continue
                if len(cands) > 1:
                    stats["globals_multi"] += 1
                for kind, sym in cands:
                    al = alloc.get((kind, sym), 0)
                    ents.append({"name": g["name"], "sym": sym,
                                 "tls": kind == "T",
                                 "size": min(g["size"], al) if al else g["size"]})
            gb_tables[va] = ents

        src_path = os.path.join(CALIB, "cases", tag + ".cases.txt")
        out_lines = []
        for line in open(src_path, encoding="utf-8"):
            line = line.rstrip("\n")
            if line.startswith("SET "):
                _s, _d, name, hexs = line.split(" ", 3)
                cands = candidates(name)
                if not cands:
                    stats["set_lines_unresolved"] += 1
                    out_lines.append(line)
                    continue
                stats["set_lines_resolved"] += 1
                for kind, sym in cands:
                    al = alloc.get((kind, sym), 0)
                    h = hexs
                    if al and len(h) // 2 > al:
                        h = h[:al * 2]
                        stats["clamped"] += 1
                    out_lines.append("SET %s %s %s" % (kind, sym, h))
                continue
            out_lines.append(line)
        with open(os.path.join(CALIB, "cases_resolved", tag + ".cases.txt"),
                  "w", encoding="utf-8") as f:
            f.write("\n".join(out_lines) + "\n")
    json.dump(gb_tables, open(os.path.join(CALIB, "gb_tables.json"), "w"),
              indent=0)
    print("resolve_sets:", stats)


if __name__ == "__main__":
    main()
