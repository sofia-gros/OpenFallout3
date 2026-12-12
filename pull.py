#!/usr/bin/env python3
"""Pull a file from the PC via base64 over ssh-pc.sh.

Usage: pull.py <remote_windows_path> <local_path>
"""
import base64
import subprocess
import sys

SSH = "/home/hatch/workspace/horizon-pc-setup/ssh-pc.sh"


def main() -> int:
    remote, local = sys.argv[1], sys.argv[2]
    cmd = f"powershell -NoProfile -Command \"[Convert]::ToBase64String([IO.File]::ReadAllBytes('{remote}'))\""
    r = subprocess.run([SSH, cmd], capture_output=True, text=True, errors="replace", timeout=180)
    b64 = "".join(r.stdout.split())
    data = base64.b64decode(b64)
    with open(local, "wb") as f:
        f.write(data)
    print(f"{local}: {len(data)} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
