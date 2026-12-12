# S2-CK-GEN-NOOP-STDCALL — cargo check lane

- Commit: 7a4f1fbc3ac9bd3c09a2e0e78b51807b24123b46
- Branch: port/s2-w53
- PC worktree: A:\Project\openfo3-s2-w53
- VM scratch: ~/workspace/openfallout3/step2-scratch-ck-noop/
- Crates: fo3_gamebryo_core, fo3_physics
- Started: 2026-12-05 20:17 JST

## Stages
- [x] Status file written
- [x] PC HEAD verified == 7a4f1fbc3ac9bd3c09a2e0e78b51807b24123b46
- [x] Archive created (file form) A:\tmp\s2snap-noop.tar, PC SHA256 cc55972a10102e1f00344e15c6332dd2fac5f40a69a35de387ae7e97d69a2c8c
- [x] scp + SHA-256 verify — VM cc55972a10102e1f00344e15c6332dd2fac5f40a69a35de387ae7e97d69a2c8c == PC, 15,267,840 bytes
- [x] Extract (Python tarfile per-member) — 458 files
- [x] Blob SHA-1 identity (4 changed files) — all match PC git ls-tree, no CRLF
- [x] cargo check fo3_gamebryo_core — PASS exit 0, 3 warnings total (fo3_esm 2 pre-existing, fo3_gamebryo_core 1 pre-existing in geometry.rs; none in stdcall_noops.rs)
- [x] cargo check fo3_physics — PASS exit 0, 8 warnings total in run (fo3_esm 2, fo3_gamebryo_core 1, fo3_physics 5 — all pre-existing in mopp/assembler.rs, mopp/splitter.rs etc.; none in stdcall_noops.rs)
- [x] Report

## Results
- fo3_gamebryo_core: PASS, exit 0, Finished in 42.48s (cargo-reported), 3 warnings total (fo3_esm 2, fo3_gamebryo_core 1 in geometry.rs; none in new stdcall_noops.rs)
- fo3_physics: PASS, exit 0, Finished in 56.07s (cargo-reported), 8 warnings total (fo3_esm 2, fo3_gamebryo_core 1, fo3_physics 5 in mopp/*; none in new stdcall_noops.rs)
- Toolchain: cargo/rustc 1.99.1, CARGO_BUILD_JOBS=2, flock ~/workspace/.cargo-build.lock, separate CARGO_TARGET_DIR in scratch
- Logs: ~/workspace/openfallout3/step2-scratch-ck-noop/check-gamebryo.log, check-physics.log
- Blobs:
  - crates/fo3_gamebryo_core/src/lib.rs 846e12de23e3e940a3d1bf569cd751ed015867a9 MATCH
  - crates/fo3_gamebryo_core/src/stdcall_noops.rs aafc0da2af37b9e1f7c809f61a6dad6f244270b9 MATCH
  - crates/fo3_physics/src/lib.rs 0b1e102a95ed8046aa5cb8e0439550c9ebcd9fa8 MATCH
  - crates/fo3_physics/src/stdcall_noops.rs 26a6ba3723283538850d9ef8ba99e214d6d218fa MATCH
