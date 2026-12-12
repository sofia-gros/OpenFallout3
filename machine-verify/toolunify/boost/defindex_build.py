#!/usr/bin/env python3
"""Build an index of class/struct definition sites over the
preprocessed canon (gen7/prod/canon2: src/ + include/).

A definition site is a line `class NAME` / `struct NAME` (optionally
with a base-spec) whose block opens with '{' -- as opposed to a
forward declaration ending in ';'. For each site we record the block's
line span (naive brace counting, adequate for the decompiled style)
so boost.py can extract the fullest definition of a type on demand.

Output: boost/defindex.json {name: [{file, start, end, lines}]}
"""
import json, os, re, sys

CANON2 = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/gen7/prod/canon2")
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                   "defindex.json")
DEF_RE = re.compile(
    r"^\s*(class|struct|enum(?:\s+class)?)\s+([A-Za-z_][\w]*)\s*(::)?\s*(.*)$")


def scan_file(path):
    try:
        lines = open(path, encoding="utf-8", errors="replace").read() \
            .splitlines()
    except OSError:
        return []
    sites = []
    i = 0
    n = len(lines)
    while i < n:
        m = DEF_RE.match(lines[i])
        if m and not m.group(3):
            rest = m.group(4)
            # definition iff a '{' shows up before any ';'
            j = i
            opens = None
            while j < n and j <= i + 3:
                seg = lines[j]
                b = seg.find("{")
                s = seg.find(";")
                if b >= 0 and (s < 0 or b < s):
                    opens = j
                    break
                if s >= 0:
                    break
                j += 1
            if opens is not None:
                depth = 0
                k = opens
                while k < n:
                    depth += lines[k].count("{") - lines[k].count("}")
                    if depth <= 0:
                        break
                    k += 1
                sites.append({"name": m.group(2), "start": i + 1,
                              "end": k + 1, "lines": k - i + 1})
                i = k + 1
                continue
        i += 1
    return sites


def main():
    idx = {}
    files = []
    for root in ("src", "include"):
        base = os.path.join(CANON2, root)
        for dp, _dn, fn in os.walk(base):
            for f in fn:
                if f.endswith((".cpp", ".h", ".hpp", ".inl")):
                    files.append(os.path.join(dp, f))
    files.sort()
    for n, p in enumerate(files):
        rel = os.path.relpath(p, CANON2)
        for s in scan_file(p):
            idx.setdefault(s["name"], []).append(
                {"file": rel, "start": s["start"], "end": s["end"],
                 "lines": s["lines"]})
        if (n + 1) % 200 == 0:
            print("scanned %d/%d files, %d names"
                  % (n + 1, len(files), len(idx)), flush=True)
    with open(OUT, "w") as f:
        json.dump(idx, f)
    print("DONE files=%d names=%d -> %s" % (len(files), len(idx), OUT))


if __name__ == "__main__":
    main()
