#!/usr/bin/env python3
"""Probe helpers: show canon body text for a coverage row / VA."""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen  # noqa: E402
import defindex  # noqa: E402

ROWS = {}
for line in open("/home/hatch/workspace/openfallout3/machine-verify/gen2/out/coverage_run2.jsonl"):
    r = json.loads(line)
    ROWS.setdefault(r["va"], r)


def body_of(unit_rel, va):
    """Locate the row's entry the same way transpile_target does and
    return (kind, name, body_text)."""
    unit2, dem = gen.resolve_target(unit_rel, va.lower())
    loc = gen._locate(unit2, va.lower(), dem); entry, kind, owner, name, info = loc[:5]
    label = name if kind == "free" else "%s::%s" % (owner, name)
    if entry["body_toks"] is None:
        return (kind, label, None)
    return (kind, label, " ".join(t.text for t in entry["body_toks"]))


def show(va, maxlen=1200):
    r = ROWS.get(va)
    if r is None:
        print(va, "not a coverage row")
        return
    print("=== row %s unit=%s gt=%s" % (va, r["unit"], r["gt"]))
    print("    reason: %s" % r["reason"])
    b = body_of(r["unit"], r["row_va"])
    if b is None:
        print("    (entry not found in whole info)")
        return
    kind, name, text = b
    print("    entry: %s %s" % (kind, name))
    if text is None:
        print("    (declaration only)")
    else:
        print("    body: %s" % text[:maxlen])


if __name__ == "__main__":
    for va in sys.argv[1:]:
        show(va)
        print()
