# S2-CK-N5B — compile check of slice N5-B commit b387656

- Started: 2026-12-06 06:29 JST
- Target: commit b387656 on branch port/s2-w106 (PC worktree A:\Project\openfo3-s2-w106, parent e52c7ab)
- Changes: new crates/fo3_gamebryo_core/src/menu_dtors.rs + lib.rs registration line
- Result: **PASS**

## Verification
- PC HEAD: b387656f07389d27115dd97eecb380b6b2a2562f (branch port/s2-w106, parent e52c7ab confirmed via git log)
- Tracked tree clean: yes (only untracked `target-w106/` on PC)
- Archive form: **tar** (uncompressed `git archive --format=tar`, 16,619,520 bytes)
- SHA-256 (PC): cc53c55527cde17652ced2118bc80a4b1402eeaa9d83f7cd36b23478168a32e2
- SHA-256 (VM): cc53c55527cde17652ced2118bc80a4b1402eeaa9d83f7cd36b23478168a32e2 — **PC == VM ✓**
- Transfer: scp with inline quoted options, completed, size verified before extraction; extraction clean (no EOF errors)

## Blob check (LF-normalized git hash-object vs git ls-tree at b387656)
- menu_dtors.rs: 8b6c22036ca368be928060e71615cae0f2166350 — **match ✓**
- lib.rs: aa41ccb9b10da541f6388134fcf276b1ad9dcc2f — **match ✓**
- (Extracted files are CRLF; raw hash differs, LF-normalized hash matches exactly as protocol specifies.)

## Stale-binary guard
- All extracted files' mtimes reset to NOW before building ✓

## Cargo checks (VM, rustup 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch)
- `cargo check -p fo3_gamebryo_core`: **exit 0**
- `cargo check -p fo3_gamebryo_core --tests`: **exit 0**

## Warning list (full, attributed)
Check 1 (lib) — 3 warnings, all known pre-existing:
1. fo3_esm image_space.rs:32 unused import `Read`
2. fo3_esm dial.rs:471 unused mut
3. fo3_gamebryo_core geometry.rs:1072 never-read assignment to `world`

Check 2 (--tests) — same 3 plus 3 known pre-existing test-only warnings:
4. bs_simple_array_dtors.rs:1154 unused variable `header`
5. bs_simple_array_dtors.rs:1158 unused variable `header`
6. reserved_noops.rs:41 function-pointer comparison

- Warnings attributable to menu_dtors.rs or lib.rs: **ZERO**

Logs: step2-scratch-ck-n5b/check1.log, step2-scratch-ck-n5b/check2.log
