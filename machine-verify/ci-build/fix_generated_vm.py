#!/usr/bin/env python3
"""VM adaptation of assembly64/work/fix_generated.py: iteratively drop
fo3_generated modules that fail to compile until the crate builds.
Works on a standalone copy of the crate (ci-build/check-crate).
Usage: fix_generated_vm.py <crate_dir> <target_dir> <log_path>
"""
import json, os, re, subprocess, sys

crate, target, log_path = sys.argv[1], sys.argv[2], sys.argv[3]
mods_dir = os.path.join(crate, "src", "mods")
lib_rs = os.path.join(crate, "src", "lib.rs")
cargo = os.path.expanduser("~/.cargo/bin/cargo")
env = dict(os.environ)
env["CARGO_TARGET_DIR"] = target

def log(m):
    with open(log_path, "a") as fh:
        fh.write(m + "\n")
    print(m, flush=True)

modname = re.compile(r"(m_[a-z0-9_]+)\.rs$")
dropped = []
for rnd in range(1, 31):
    p = subprocess.run([cargo, "build", "--release", "--message-format=json"],
                       cwd=crate, env=env, capture_output=True, text=True,
                       encoding="utf-8", errors="replace")
    if p.returncode == 0:
        log(f"round {rnd}: BUILD OK, dropped_total={len(dropped)}")
        break
    bad = set()
    other_err = 0
    for line in p.stdout.splitlines():
        line = line.strip()
        if not line.startswith("{"):
            continue
        try:
            msg = json.loads(line)
        except Exception:
            continue
        if msg.get("reason") != "compiler-message":
            continue
        diag = msg.get("message", {})
        if diag.get("level") != "error":
            continue
        hit = False
        for span in diag.get("spans", []):
            if not span.get("is_primary"):
                continue
            m = modname.search(span.get("file_name", "").replace("\\", "/"))
            if m:
                bad.add(m.group(1))
                hit = True
        if not hit:
            other_err += 1
    if not bad:
        log(f"round {rnd}: FAIL, no erroring modules identified (non-module errors={other_err})")
        break
    lines = open(lib_rs).read().splitlines(keepends=True)
    kept = []
    i = 0
    while i < len(lines):
        m = re.match(r"pub mod (m_[a-z0-9_]+) \{", lines[i])
        if m and m.group(1) in bad:
            i += 5  # wrapper block: mod {, #[allow], use, include!, }
            continue
        kept.append(lines[i])
        i += 1
    open(lib_rs, "w").write("".join(kept))
    for b in bad:
        f = os.path.join(mods_dir, b + ".rs")
        if os.path.exists(f):
            os.remove(f)
    dropped.extend(sorted(bad))
    log(f"round {rnd}: dropped {len(bad)} modules (non-module errors this round={other_err})")
else:
    log("round limit reached")

remaining = len([f for f in os.listdir(mods_dir) if f.endswith(".rs")]) if os.path.isdir(mods_dir) else 0
log(f"RESULT remaining_modules={remaining} dropped_total={len(dropped)}")
log("DROPPED " + " ".join(dropped))
