#!/usr/bin/env python3
"""Pointer-field screen for method rows (fixture-model gate).

Batch-2 copy of gen8/calib-tl/screen_m.py with path constants
redirected to the VM layout (vmrun bundle + workspace canon/exe);
logic unchanged. See the original for the full rationale.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
BUNDLE = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/gen8/rerun/vmrun/gen8")
BROOT = os.path.expanduser("~/workspace/openfallout3")
EXE = os.path.join(BROOT, "playercam-work", "Fallout3.exe")
CANON = os.path.join(BROOT, "f3_decomp")
sys.path.insert(0, BUNDLE)
sys.path.insert(0, os.path.join(BUNDLE, "work"))
sys.path.insert(0, os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/gen"))

import extract  # noqa: E402
extract.EXE_PATH = EXE
extract.CANON_ROOT = CANON
img = extract.Image(EXE)
import defindex  # noqa: E402
defindex.CANON_ROOT = CANON
defindex.UNITS_JSON = os.path.join(CANON, "build", "units.json")

import gen  # noqa: E402
from emit import GenFail  # noqa: E402
from cpp import ParseError  # noqa: E402
extract.Image.__init__.__defaults__ = (EXE,)
import build_m  # noqa: E402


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
