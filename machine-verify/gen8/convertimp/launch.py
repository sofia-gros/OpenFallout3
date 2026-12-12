import os
import subprocess

BASE = r"A:\Project\openfo3-gen8\machine-verify\gen8\convertimp"
env = dict(os.environ)
env["PYTHONUTF8"] = "1"
DETACHED_PROCESS = 0x00000008
CREATE_NEW_PROCESS_GROUP = 0x00000200
p = subprocess.Popen(
    [os.path.join(os.path.dirname(BASE), "venv", "Scripts", "python.exe"),
     os.path.join(BASE, "run_seq.py")],
    stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env, cwd=BASE,
    creationflags=DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP,
    close_fds=True)
print("child pid", p.pid, flush=True)
