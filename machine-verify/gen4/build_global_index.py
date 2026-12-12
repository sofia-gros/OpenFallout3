#!/usr/bin/env python3
"""Build the global textual definition index over the canon tree.

Output: out/global_def_index.json
  {unit_rel: {"sites": [site...], "markers": {va: site_index}}}
"""
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import defindex2  # noqa: E402

CANON_ROOT = defindex2.defindex.CANON_ROOT
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                   "out", "global_def_index.json")


def main():
    files = []
    for sub in ("src", "include"):
        base = os.path.join(CANON_ROOT, sub)
        for dirpath, _dirs, names in os.walk(base):
            for n in sorted(names):
                if n.endswith((".cpp", ".h", ".hpp", ".inl")):
                    files.append(os.path.relpath(
                        os.path.join(dirpath, n), CANON_ROOT))
    print("files:", len(files), flush=True)
    result = {}
    t0 = time.perf_counter()
    n_sites = 0
    for i, rel in enumerate(files):
        try:
            src = open(os.path.join(CANON_ROOT, rel),
                       encoding="utf-8", errors="replace").read()
        except OSError:
            continue
        idx = defindex2.unit_def_sites(src)
        if idx["sites"]:
            result[rel] = {"sites": idx["sites"],
                           "markers": idx["markers"]}
            n_sites += len(idx["sites"])
        if (i + 1) % 400 == 0:
            print("%d/%d sites=%d elapsed=%.0fs" % (
                i + 1, len(files), n_sites, time.perf_counter() - t0),
                flush=True)
    with open(OUT, "w") as f:
        json.dump(result, f, ensure_ascii=False)
    print("done: units=%d sites=%d secs=%.0f -> %s" % (
        len(result), n_sites, time.perf_counter() - t0, OUT), flush=True)


if __name__ == "__main__":
    main()
