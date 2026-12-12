# S2-CK-N3E — compile check slice N3-E commit 056a8c4

- Started: 2026-12-06 05:22 JST
- Target: commit 056a8c4d1f97059f5eb8b14ec01d9d8e3bec4f97 on branch port/s2-w97 (PC worktree A:\Project\openfo3-s2-w97, parent b16892b confirmed in PC git log)
- Changed file: crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs only
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-n3e/ (logs: check1.log, check2.log)
- PC git status: HEAD == 056a8c4, no tracked changes; only untracked `target-n3e/` build directory present on PC

## Hashes
- PC archive: A:\tmp\s2-ck-n3e.tar, 16547840 bytes, created via git archive of 056a8c4
- Archive SHA-256 PC: 92448500c4596071ed4585bd3c2ddd42a439c85818bea075be42a06bee20e565
- Archive SHA-256 VM: 92448500c4596071ed4585bd3c2ddd42a439c85818bea075be42a06bee20e565 — MATCH (scp exit 0, transfer completed before extraction)
- Blob: PC git object for crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs = 83b8c1a5fdc400c03c3e2767fb7acf935f51c449
- Blob VM: LF-normalized extracted file = 83b8c1a5fdc400c03c3e2767fb7acf935f51c449 — MATCH (extracted file carries CRLF; raw hash 47e5167c7c8e460dc618a7543403d1e9003746d9)
- Extracted to step2-scratch-ck-n3e/src/, ALL extracted files' mtimes reset to NOW before building

## Checks
Toolchain: cargo/rustc 1.99.1 (rustup toolchain PATH), flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch (step2-scratch-ck-n3e/target)

- cargo check -p fo3_gamebryo_core: EXIT 0, 0 errors, 3 warnings:
  - fo3_esm image_space.rs:32 unused import `Read`
  - fo3_esm dial.rs:471 unused mut
  - fo3_gamebryo_core geometry.rs:1072 value assigned to `world` never read
  All known pre-existing. ni_runtime_dtors.rs: 0 warnings, file not mentioned in log.
- cargo check -p fo3_gamebryo_core --tests: EXIT 0, 0 errors, 6 warnings (the 3 above plus):
  - bs_simple_array_dtors.rs:1154 unused variable `header`
  - bs_simple_array_dtors.rs:1158 unused variable `header`
  - reserved_noops.rs:41 function pointer comparison
  All known pre-existing (--tests only set as expected). ni_runtime_dtors.rs: 0 warnings, file not mentioned in log.
- No other warnings in either form.

## VERDICT: PASS
Archive SHA-256 PC == VM, blob hash matches PC git object, both check forms exit 0, 0 errors and 0 warnings attributable to ni_runtime_dtors.rs.
