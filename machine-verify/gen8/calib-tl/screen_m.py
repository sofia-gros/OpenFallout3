#!/usr/bin/env python3
"""Pointer-field screen for sampled method rows (fixture-model gate).

Replicates the GEN-METHOD lane's fixture-pointer-consistency gate: in
the harness model a pointer stored in memory cannot mean the same on
both sides (canon: real address / pattern bytes; generated: fixture
offset), so a row whose body (or a same-owner method body) reads a
pointer-bearing field of the this-object is out of scope for judgment.

The screen runs on the bundle generator's text-parse objects
(transpile_target) purely as a screen -- the judged product is still
the e2e-regenerated module. If the text path cannot resolve the row,
or resolves it to a different (owner, name), the screen is unavailable
and the row is excluded (conservative: counted, never silently kept).

Output: screen_m.jsonl {va, screen: ok|skip, reason}
Run under the gen8 venv python.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
BUNDLE = os.path.join(HERE, "work", "machine-verify", "gen8")
BROOT = os.path.join(HERE, "work")
sys.path.insert(0, BUNDLE)
sys.path.insert(0, os.path.join(BUNDLE, "work"))
sys.path.insert(0, os.path.expanduser("~/workspace/openfallout3/machine-verify/gen"))

import extract  # noqa: E402
extract.EXE_PATH = os.path.join(BROOT, "Fallout3.exe")
extract.CANON_ROOT = os.path.join(BROOT, "f3_decomp")
img = extract.Image(os.path.join(BROOT, "Fallout3.exe"))
import defindex  # noqa: E402
defindex.CANON_ROOT = os.path.join(BROOT, "f3_decomp")
defindex.UNITS_JSON = os.path.join(BROOT, "f3_decomp", "build", "units.json")

import gen  # noqa: E402
from emit import GenFail  # noqa: E402
from cpp import ParseError  # noqa: E402
# build_m.py creates extract.Image() at import time with the bound
# default path (the bundle extract carries the PC path); rebind the
# default to the bundle-local exe copy first.
extract.Image.__init__.__defaults__ = (
    os.path.join(BROOT, "Fallout3.exe"),)
import build_m  # noqa: E402  (gen/build_m.py: accessed_idents, type_has_ptr)


def main():
    man = [json.loads(l) for l in open(os.path.join(HERE, "regen", "manifest.jsonl"))]
    out_path = os.path.join(HERE, "screen_m.jsonl")
    done = set()
    if os.path.exists(out_path):
        for l in open(out_path):
            done.add(json.loads(l)["va"])
    out = open(out_path, "a")
    n = 0
    for r in man:
        if r["regen"] != "ok" or r["kind"] == "free" or r["va"] in done:
            continue
        va = r["va"]
        rec = {"va": va}
        try:
            _text, _em, ti = gen.transpile_target(r["unit"], va, img)
        except (GenFail, ParseError) as e:
            rec.update(screen="skip", reason="screen genfail: %s" % e)
            out.write(json.dumps(rec, ensure_ascii=False) + "\n")
            out.flush()
            continue
        except Exception as e:  # noqa: BLE001
            rec.update(screen="skip",
                       reason="screen exc: %s: %s" % (type(e).__name__, e))
            out.write(json.dumps(rec, ensure_ascii=False) + "\n")
            out.flush()
            continue
        if ti["kind"] == "free" or ti["owner"] != r["owner"] \
                or ti["name"] != r["name"]:
            rec.update(screen="skip",
                       reason="screen resolution differs: %s::%s vs %s::%s"
                              % (ti["owner"], ti["name"], r["owner"], r["name"]))
            out.write(json.dumps(rec, ensure_ascii=False) + "\n")
            out.flush()
            continue
        info = ti["info"]
        st = info.structs.get(ti["owner"])
        if st is None:
            rec.update(screen="skip", reason="screen: owner struct missing")
            out.write(json.dumps(rec, ensure_ascii=False) + "\n")
            out.flush()
            continue
        acc = build_m.accessed_idents(ti)
        hit = None
        for fname, fty in st["fields"].items():
            if fname == "__vptr":
                continue
            if fname in acc and build_m.type_has_ptr(fty, info):
                hit = fname
                break
        if hit:
            rec.update(screen="skip",
                       reason="reads pointer field %s (fixture model)" % hit)
        else:
            # pointee-struct pointer-bearing check (build_m.check_row)
            bad = None
            for pty, _pn in ti["entry"]["params"]:
                if pty[0] in ("ptr", "ref") and pty[1][0] == "struct" \
                        and build_m.type_has_ptr(pty[1], info):
                    bad = "pointee layout pointer-bearing (fixture model)"
                    break
            if bad:
                rec.update(screen="skip", reason=bad)
            else:
                rec.update(screen="ok")
        out.write(json.dumps(rec, ensure_ascii=False) + "\n")
        out.flush()
        n += 1
    out.close()
    print("screened this run:", n)


if __name__ == "__main__":
    main()
