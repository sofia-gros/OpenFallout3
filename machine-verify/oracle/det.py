#!/usr/bin/env python3
"""Determination tool: for a method name, enumerate every bodied
definition in the canon (defscan candidates), parse each candidate
unit with the pipeline itself, and print the entries' signatures.
Used to hand-build the oracle correspondence table with evidence.

Usage: det.py <MethodName> [unit_substr ...]
"""
import json
import os
import sys

H = os.path.join(os.getcwd(), "host")
sys.path.insert(0, H)
sys.path.insert(0, os.path.join(H, "work"))
os.chdir(os.path.join(H, "work"))

import gen  # noqa: E402
from emit import Emitter  # noqa: E402

defscan = json.load(open(os.path.join(os.getcwd(), "..", "..", "defscan.json")
                         if False else
                         "/home/hatch/workspace/openfallout3/machine-verify/oracle/defscan.json"))


def run(name, filt=""):
    cands = defscan.get(name, [])
    units = {}
    for c in cands:
        if filt and filt not in c["unit"]:
            continue
        units.setdefault(c["unit"], set()).add(c["owner"])
    print("== %s: candidates: %d sites in %d units"
          % (name, len(cands), len(units)))
    probe = Emitter.__new__(Emitter)
    for unit, owners in sorted(units.items()):
        try:
            info = gen._whole_info(unit)
        except Exception as e:  # noqa: BLE001
            print("UNIT FAIL", unit, type(e).__name__, str(e)[:80])
            continue
        probe.info = info
        found = [(o, n) for (o, n) in info.methods if n == name]
        fns = [n for n in info.functions if n == name]
        for o, n in sorted(found):
            e, o2, _v = probe._find_method(o, n)
            if e is None:
                continue
            print("%s | %s::%s | bodied=%s | params=%s | ret=%s" % (
                unit, o2, n, e["body_toks"] is not None,
                [p[0] for p in e["params"]], e["ret"]))
        for n in fns:
            e = info.functions[n]
            print("%s | free %s | bodied=%s | params=%s | ret=%s" % (
                unit, n, e["body_toks"] is not None,
                [p[0] for p in e["params"]], e["ret"]))


def main():
    for name in sys.argv[1:]:
        run(name)


if __name__ == "__main__":
    main()
