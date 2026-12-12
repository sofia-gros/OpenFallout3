#!/usr/bin/env python3
"""Stage-2 driver regeneration from the stage-1 runs' real gb_tables.

1. Merge retrieved/b0*-s1-art/job/gb_tables.json (per batch) into
   calib/gb_tables.json (union; rows a batch did not cover keep the
   stage-1 placeholder entries).
2. Free drivers: back up calib/drivers -> calib/drivers_stage1, then
   re-run gendriver.py against the real tables.
3. Method drivers: patch pristine calib/drivers_m with the real
   tables into calib/drivers_m_stage2 (via a patch work dir).

Run after all stage-1 artifacts are retrieved.  gendriver is run by
the caller (venv python) between steps 2's backup and step 3; this
script does 1 + backup + 3 and prints the gendriver reminder.
"""
import json
import os
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CALIB = os.path.join(HERE, "calib")
PY = os.path.expanduser(
    "~/workspace/openfallout3/machine-verify/gen8/venv/bin/python")


def main():
    merged = json.load(open(os.path.join(CALIB, "gb_tables.json"),
                            encoding="utf-8"))
    covered = 0
    for b in ("b01", "b02", "b03", "b04", "b05", "b06"):
        p = os.path.join(HERE, "retrieved", "%s-s1-art" % b, "job",
                         "gb_tables.json")
        if not os.path.exists(p):
            print("MISSING stage-1 gb_tables for", b)
            continue
        g = json.load(open(p))
        for va, ents in g.items():
            merged[va] = ents
            covered += 1
    json.dump(merged, open(os.path.join(CALIB, "gb_tables.json"), "w"),
              indent=0)
    res = sum(1 for v in merged.values() for e in v
              if "unresolved" not in e)
    unr = sum(1 for v in merged.values() for e in v
              if "unresolved" in e)
    print("gb_tables merged: batch rows=%d resolved=%d unresolved=%d"
          % (covered, res, unr))

    s1 = os.path.join(CALIB, "drivers_stage1")
    if not os.path.exists(s1):
        shutil.copytree(os.path.join(CALIB, "drivers"), s1)
        print("backed up stage-1 free drivers")
    r = subprocess.run([PY, os.path.join(CALIB, "gendriver.py"), CALIB],
                       capture_output=True, text=True)
    print(r.stdout.strip().split("\n")[-1])
    if r.returncode != 0:
        print(r.stderr[-2000:])
        return 1

    work = os.path.join(HERE, "work", "stage2_patch")
    if os.path.exists(work):
        shutil.rmtree(work)
    os.makedirs(work)
    shutil.copy(os.path.join(CALIB, "casemeta.json"), work)
    shutil.copy(os.path.join(CALIB, "gb_tables.json"), work)
    shutil.copytree(os.path.join(CALIB, "drivers_m"),
                    os.path.join(work, "drivers_m"))
    r = subprocess.run([PY, os.path.join(CALIB, "patch_gb.py"), work],
                       capture_output=True, text=True)
    print(r.stdout.strip().split("\n")[-1])
    if r.returncode != 0:
        print(r.stderr[-2000:])
        return 1
    dst = os.path.join(CALIB, "drivers_m_stage2")
    if os.path.exists(dst):
        shutil.rmtree(dst)
    shutil.move(os.path.join(work, "drivers_m"), dst)
    print("stage-2 method drivers:", len(os.listdir(dst)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
