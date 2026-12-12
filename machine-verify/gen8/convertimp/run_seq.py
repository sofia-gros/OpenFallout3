import os
import subprocess

BASE = r"A:\Project\openfo3-gen8\machine-verify\gen8\convertimp"
GEN8 = os.path.dirname(BASE)
PY = os.path.join(GEN8, "venv", "Scripts", "python.exe")
env = dict(os.environ)
env["PYTHONUTF8"] = "1"
log = open(os.path.join(BASE, "run.log"), "ab")
for name, adapter in (("baseline", "adapter_baseline.py"),
                      ("patched", "adapter_patched.py")):
    out = os.path.join(BASE, name + "_out.jsonl")
    log.write(("=== %s ===\n" % name).encode())
    log.flush()
    p = subprocess.run(
        [PY, os.path.join(BASE, "driver.py"),
         os.path.join(BASE, adapter),
         os.path.join(BASE, "convert_rows.jsonl"), out, "4"],
        stdout=log, stderr=log, env=env, cwd=BASE)
    log.write(("=== %s exit %d ===\n" % (name, p.returncode)).encode())
    log.flush()
log.write(b"ALL DONE\n")
log.close()
