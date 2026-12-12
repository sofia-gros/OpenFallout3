#!/usr/bin/env python3
"""Ship a local file to the PC via base64 chunks over ssh-pc.sh.

Usage: ship.py <local_path> <remote_windows_path>
Verifies the remote byte length at the end.
"""
import base64
import subprocess
import sys

import os

SSH = "/home/hatch/workspace/horizon-pc-setup/ssh-pc.sh"
CHUNK = int(os.environ.get("SHIP_CHUNK", "3000"))


def run(cmd: str) -> str:
    r = subprocess.run(
        [SSH, cmd], capture_output=True, text=True, errors="replace", timeout=120
    )
    return r.stdout.strip()


def main() -> int:
    local, remote = sys.argv[1], sys.argv[2]
    data = open(local, "rb").read()
    b64 = base64.b64encode(data).decode()
    parts = [b64[i : i + CHUNK] for i in range(0, len(b64), CHUNK)] or [""]
    for i, part in enumerate(parts):
        if i == 0:
            ps = f"[IO.File]::WriteAllBytes('{remote}', [Convert]::FromBase64String('{part}'))"
        else:
            ps = (
                f"$fs=[IO.File]::Open('{remote}','Append'); "
                f"$b=[Convert]::FromBase64String('{part}'); "
                f"$fs.Write($b,0,$b.Length); $fs.Close()"
            )
        run(f'powershell -NoProfile -Command "{ps}"')
    size = run(f'powershell -NoProfile -Command "(Get-Item \'{remote}\').Length"')
    ok = size == str(len(data))
    print(f"{remote}: local={len(data)} remote={size} {'OK' if ok else 'MISMATCH'}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
