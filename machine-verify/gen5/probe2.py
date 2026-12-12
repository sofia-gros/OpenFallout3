#!/usr/bin/env python3
"""Inspect emitter-visible struct state for a method row: is the owner
struct resolved, and are the failing identifiers among its fields?"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen  # noqa: E402
import extract  # noqa: E402

EXE = os.path.expanduser("~/workspace/openfallout3/playercam-work/Fallout3.exe")
img = extract.Image(EXE)
ROWS = {}
for line in open("/home/hatch/workspace/openfallout3/machine-verify/gen2/out/coverage_run2.jsonl"):
    r = json.loads(line)
    ROWS.setdefault(r["va"], r)


def show(va, idents):
    r = ROWS[va]
    unit2, dem = gen.resolve_target(r["unit"], va.lower())
    loc = gen._locate(unit2, va.lower(), dem)
    entry, kind, owner, name, info = loc[:5]
    print("=== %s unit=%s kind=%s owner=%s name=%s" % (va, r["unit"], kind, owner, name))
    for src, inf in (("block", info),):
        st = inf.structs.get(owner)
        print("  %s structs[%s]: %s" % (src, owner,
              "MISSING" if st is None else
              ("unresolved" if st.get("unresolved") else
               "resolved fields=%d bases=%s" % (len(st["fields"]), st.get("bases")))))
        if st is not None and not st.get("unresolved"):
            for i in idents:
                print("    field %s: %s" % (i, "YES" if i in st["fields"] else "no"))
    em = gen.prepare_emitter(info, unit2, img)
    st = em.info.structs.get(owner)
    print("  after prepare: %s" % (
        "MISSING" if st is None else
        ("unresolved" if st.get("unresolved") else
         "resolved fields=%d" % len(st["fields"]))))
    if st is not None and not st.get("unresolved"):
        for i in idents:
            print("    field %s: %s" % (i, "YES" if i in st["fields"] else "no"))
    if em.home_info is not None:
        sth = em.home_info.structs.get(owner)
        print("  home structs[%s]: %s" % (owner,
              "MISSING" if sth is None else
              ("unresolved" if sth.get("unresolved") else
               "resolved fields=%d" % len(sth["fields"]))))
        if sth is not None and not sth.get("unresolved"):
            for i in idents:
                print("    home field %s: %s" % (i, "YES" if i in sth["fields"] else "no"))


if __name__ == "__main__":
    show("0049cfb0", ["unk40", "unk60", "unk0C", "unk18", "unk14"])
    show("0046ffe0", ["list"])
    show("005d9f90", [])
