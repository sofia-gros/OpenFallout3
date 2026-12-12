#!/usr/bin/env python3
"""Inventory for the 2026-12-11 state snapshot (v2, streaming).

Scope: project-root loose files + machine-verify/** of
~/workspace/openfallout3. Everything else at the top level is out of
scope and reported as excluded with a reason. Results stream to
snapshot_manifest.jsonl one file per line so an interrupted run keeps
its progress. No network access.
"""

import hashlib
import json
import os
import sys
from collections import Counter

ROOT = "/home/hatch/workspace/openfallout3"
OUT = os.path.join(ROOT, "machine-verify", "snapshot_manifest.jsonl")

SKIP_DIRS = {"target", "target2", "target3", "__pycache__", "node_modules",
             ".git"}
BIN_EXTS = {".exe", ".esm", ".bsa", ".esp", ".dll", ".pdb", ".rlib",
            ".o", ".obj", ".lib", ".a", ".so", ".dylib", ".zip", ".tar",
            ".tgz", ".gz", ".7z", ".rar", ".pkl", ".pickle", ".whl",
            ".msi", ".cab"}
SKIP_NAMES = {"push_cache.json", "snapshot_manifest.jsonl",
              "snapshot_push_cache.json"}
MAX_FILE = 95 * 1024 * 1024


def _blob_sha_full(path):
    # sha1 over header+content, streamed
    size = os.path.getsize(path)
    h = hashlib.sha1()
    h.update(b"blob " + str(size).encode("ascii") + b"\x00")
    with open(path, "rb") as fh:
        while True:
            chunk = fh.read(1 << 20)
            if not chunk:
                break
            h.update(chunk)
    return h.hexdigest()


def classify(rel, size):
    name = rel.rsplit("/", 1)[-1]
    if name in SKIP_NAMES:
        return "push/manifest cache (regenerable)"
    ext = os.path.splitext(name)[1].lower()
    if ext in BIN_EXTS:
        return f"binary/archive ext {ext}"
    if size > MAX_FILE:
        return "single file > 95MB"
    return None


def walk(base, prefix, out, stats):
    for dirpath, dirnames, filenames in os.walk(base):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for name in sorted(filenames):
            full = os.path.join(dirpath, name)
            rel = os.path.relpath(full, ROOT).replace(os.sep, "/")
            try:
                size = os.path.getsize(full)
            except OSError:
                out.write(json.dumps({"path": rel, "excluded": "unreadable",
                                      "size": -1}) + "\n")
                stats["excl_n"] += 1
                continue
            reason = classify(rel, size)
            if reason:
                out.write(json.dumps({"path": rel, "excluded": reason,
                                      "size": size}) + "\n")
                stats["excl_n"] += 1
                stats["excl_bytes"] += size
                if size > 10 * 1024 * 1024:
                    stats["big_excl"].append((rel, size, reason))
                continue
            sha = _blob_sha_full(full)
            out.write(json.dumps({"path": rel, "size": size,
                                  "sha": sha}) + "\n")
            stats["incl_n"] += 1
            stats["incl_bytes"] += size
            top = rel.split("/", 1)[0] if "/" in rel else "(root)"
            st = stats["per_top"].setdefault(top, [0, 0])
            st[0] += 1
            st[1] += size
            if size > 10 * 1024 * 1024:
                stats["big_incl"].append((rel, size))
        out.flush()


def main():
    stats = {"incl_n": 0, "incl_bytes": 0, "excl_n": 0, "excl_bytes": 0,
             "per_top": {}, "big_incl": [], "big_excl": []}
    with open(OUT, "w") as out:
        # root loose files
        for name in sorted(os.listdir(ROOT)):
            full = os.path.join(ROOT, name)
            if not os.path.isfile(full):
                continue
            size = os.path.getsize(full)
            reason = classify(name, size)
            if reason:
                out.write(json.dumps({"path": name, "excluded": reason,
                                      "size": size}) + "\n")
                stats["excl_n"] += 1
                stats["excl_bytes"] += size
                continue
            sha = _blob_sha_full(full)
            out.write(json.dumps({"path": name, "size": size,
                                  "sha": sha}) + "\n")
            stats["incl_n"] += 1
            stats["incl_bytes"] += size
            st = stats["per_top"].setdefault("(root)", [0, 0])
            st[0] += 1
            st[1] += size
            if size > 10 * 1024 * 1024:
                stats["big_incl"].append((name, size))
        out.flush()
        walk(os.path.join(ROOT, "machine-verify"), "machine-verify",
             out, stats)

    print(f"INCLUDED: {stats['incl_n']} files, "
          f"{stats['incl_bytes'] / 1e9:.3f} GB")
    print(f"EXCLUDED (in scope): {stats['excl_n']} files, "
          f"{stats['excl_bytes'] / 1e9:.3f} GB")
    print("\n-- included per top-level --")
    for top, (n, b) in sorted(stats["per_top"].items(),
                              key=lambda kv: -kv[1][1]):
        print(f"  {top}: {n} files, {b / 1e6:.1f} MB")
    print("\n-- included files > 10MB --")
    for rel, size in sorted(stats["big_incl"], key=lambda kv: -kv[1]):
        print(f"  {size / 1e6:.1f} MB  {rel}")
    print("\n-- excluded files > 10MB in scope --")
    for rel, size, reason in sorted(stats["big_excl"],
                                    key=lambda kv: -kv[1])[:40]:
        print(f"  {size / 1e6:.1f} MB  [{reason}]  {rel}")
    print(f"\nmanifest: {OUT}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
