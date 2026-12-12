#!/usr/bin/env python3
"""Resolve case-file SET placeholders against per-unit stubmaps.

TL variant of gen/calib/pc/resolve_sets.py: processes both the free
row case files (cases/) and the method row case files (cases_m/) into
cases_resolved/ and cases_m_resolved/, and emits gb_tables.json for
every row in the combined casemeta.json.

Usage: py resolve_sets_tl.py <calib_dir>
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
    entries = []
    totals = {}
    if not os.path.exists(path):
        # CI package: the method-family stubmap (stubs_m/) is absent
        # for free-only batches; treat as an empty map.
        return entries, {}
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
    gb_tables = {}
    stats = {"set_lines_resolved": 0, "set_lines_unresolved": 0,
             "globals_multi": 0, "globals_none": 0, "clamped": 0}
    tags = sorted({tag_of(m["unit"]) for m in meta.values()})
    # Two stub generations exist per unit: stubs/ (watch-base
    # absolutes, for the driver2 free chain) and stubs_m/ (plain BSS
    # layout, for the driver_m method chain). GB tables and SET
    # resolution must use the family-appropriate map.
    stubmaps = {}
    stubmaps_m = {}
    for tag in tags:
        stubmaps[tag] = parse_stubmap(
            os.path.join(CALIB, "stubs", "stubmap_%s.txt" % tag))
        stubmaps_m[tag] = parse_stubmap(
            os.path.join(CALIB, "stubs_m", "stubmap_%s.txt" % tag))
    for va, m in meta.items():
        entries, alloc = (stubmaps_m if m.get("kind") == "method"
                          else stubmaps)[tag_of(m["unit"])]
        by_base = {}
        for kind, off, name in entries:
            if kind in ("D", "T"):
                by_base.setdefault(base_name(name), []).append((kind, name))
        ents = []
        for g in m["used_globals"]:
            cands = by_base.get(g["name"], [])
            if not cands:
                stats["globals_none"] += 1
                ents.append({"name": g["name"], "unresolved": "not-in-stubmap"})
                continue
            if len(cands) > 1:
                stats["globals_multi"] += 1
            for kind, sym in cands:
                al = alloc.get((kind, sym), 0)
                ents.append({"name": g["name"], "sym": sym,
                             "tls": kind == "T",
                             "size": min(g["size"], al) if al else g["size"]})
        gb_tables[va] = ents

    for src_dir, out_dir, maps in (("cases", "cases_resolved", stubmaps),
                                   ("cases_m", "cases_m_resolved", stubmaps_m)):
        os.makedirs(os.path.join(CALIB, out_dir), exist_ok=True)
        for tag in tags:
            src_path = os.path.join(CALIB, src_dir, tag + ".cases.txt")
            if not os.path.exists(src_path):
                continue
            entries, alloc = maps[tag]
            by_base = {}
            for kind, off, name in entries:
                if kind in ("D", "T"):
                    by_base.setdefault(base_name(name), []).append((kind, name))
            out_lines = []
            for line in open(src_path, encoding="utf-8"):
                line = line.rstrip("\n")
                if line.startswith("SET "):
                    _s, _d, name, hexs = line.split(" ", 3)
                    cands = by_base.get(name, [])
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
            with open(os.path.join(CALIB, out_dir, tag + ".cases.txt"),
                      "w", encoding="utf-8") as f:
                f.write("\n".join(out_lines) + "\n")
    json.dump(gb_tables, open(os.path.join(CALIB, "gb_tables.json"), "w"),
              indent=0)
    print("resolve_sets_tl:", stats)


if __name__ == "__main__":
    main()
