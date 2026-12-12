# S2-CK-F3BLK-CA-27 — VM cargo-check pre-check of CA-27

- Lane: S2-CK-F3BLK-CA-27
- Commit to verify: 8a3acd97352f06e6a3acd27f8b6cca21b321b18e
- PC worktree: A:\Project\openfo3-s2-w05
- Crate: fo3_ui
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-ca27/
- Started: 2026-12-05 10:41 JST

## Stage log
- [10:41] Status file created. Starting: git archive named commit on PC.
- [10:42] PC git archive done: HEAD on PC worktree == 8a3acd97352f06e6a3acd27f8b6cca21b321b18e (named commit verified present), tar A:\tmp\ck-ca27.tar, 10455040 bytes, PC SHA-256 0F992AEB17083E9A9D3FEDD8A6D922751A43FD9513C6B89F29C83958B744B5B8.
- What is running: scp of the single tar to VM scratch, since ~10:42 JST.
- [10:43] scp complete, VM SHA-256 matches PC. Extraction via Python tarfile next()+extractfile() per member with length checks: 440 archive members total, 377 files extracted, 377 files on disk (matches expected 377).
- What is running: cargo check -p fo3_ui under flock, since ~10:43 JST (see Check section).
- [10:44] cargo check finished PASS (exit 0, 17.68s). Status finalised. Nothing running.

## Archive
- PC tar: A:\tmp\ck-ca27.tar
- PC SHA-256: 0F992AEB17083E9A9D3FEDD8A6D922751A43FD9513C6B89F29C83958B744B5B8
- VM SHA-256: 0f992aeb17083e9a9d3fedd8a6d922751a43fd9513c6b89f29c83958b744b5b8
- Hash match: YES (10455040 bytes both sides)
- Archive member count (total, incl. dirs): 440
- Archive member file count: 377
- Extracted file count: 377 (on-disk count also 377)

## Check
- Command: `flock -w 1800 ~/workspace/.cargo-build.lock env PATH="/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH" CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/hatch/workspace/openfallout3/step2-scratch-ck-ca27/target cargo check -p fo3_ui` (run in extracted tree ~/workspace/openfallout3/step2-scratch-ck-ca27/tree)
- Toolchain: cargo/rustc 1.99.1 (rustup toolchain bin dir on PATH; ~/.cargo/bin shims absent on this VM)
- Log: ~/workspace/openfallout3/step2-scratch-ck-ca27/check.log
- Result: PASS — exit 0, `Finished dev profile in 17.68s`
- Errors: 0
- Warnings: 2, both pre-existing in dependency fo3_esm, exactly as expected:
  1. unused import `Read` — crates/fo3_esm/src/records/image_space.rs:32 (`use std::io::{self, Cursor, Read};`)
  2. unused `mut` — crates/fo3_esm/src/records/dial.rs:471 (`let mut finish_response`)
  - fo3_ui itself: 0 warnings, 0 errors.

## Verdict
- PASS — independent VM compile gate at exact commit 8a3acd97352f06e6a3acd27f8b6cca21b321b18e for crate fo3_ui: 0 errors, 2 known pre-existing fo3_esm warnings.
- No code or ledgers edited/flipped by this lane (check only).
- Completed: 2026-12-05 ~10:44 JST. Nothing running.
