#!/usr/bin/env python3
"""Support dump for hand validation of confirmed/generated samples:
for each row, print the concrete located definition (census record
at the VA, defscan owner sites, identity units) so the checker can
compare against the canon text.
"""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MV = os.path.dirname(HERE)
TYPEDB = os.path.join(MV, "typedb")
FUN = re.compile(r"^FUN_([0-9a-fA-F]{8})$")


def jsonl(p):
    with open(p) as f:
        for line in f:
            yield json.loads(line)


def main(path):
    rows = [json.loads(l) for l in open(path)]
    want_va = set()
    for r in rows:
        m = FUN.match(r["method"] or "")
        if m:
            want_va.add(m.group(1).lower())
    census_by_va = {}
    for r in jsonl(os.path.join(TYPEDB, "functions.jsonl")):
        if r.get("va", "").lower() in want_va:
            census_by_va[r["va"].lower()] = r
    defscan = json.load(open(os.path.join(MV, "oracle",
                                          "defscan.json")))
    markers = json.load(open(os.path.join(MV, "oracle",
                                          "markers.json")))
    idents = {r["identity"] for r in rows}
    units = {}
    for t in jsonl(os.path.join(TYPEDB, "types.jsonl")):
        if t["id"] in idents:
            units[t["id"]] = t.get("units") or []
    for i, r in enumerate(rows):
        m = FUN.match(r["method"] or "")
        va = m.group(1).lower() if m else None
        print(f"=== [{i}] {r['class']}/{r.get('subtype')} "
              f"owner={r['owner_name']} method={r['method']}")
        print(f"    identity units: {units.get(r['identity'])}")
        if va and va in census_by_va:
            c = census_by_va[va]
            print(f"    census@va: name={c.get('name')} "
                  f"owner={c.get('owner')} kind={c.get('kind')} "
                  f"unit={c.get('unit')}")
        if va:
            ms = markers.get(va) or []
            print(f"    markers@va: "
                  f"{[(s.get('name'), s.get('owner'), s.get('unit')) for s in ms][:3]}")
        sites = [s for s in (defscan.get(r["method"]) or [])
                 if s.get("owner") == r["owner_name"]]
        if sites:
            print(f"    defscan owner sites: "
                  f"{[(s.get('unit'), s.get('kind')) for s in sites][:3]}")


if __name__ == "__main__":
    main(sys.argv[1])
