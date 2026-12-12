# S2-CK-N4F — compile check slice N4-F commit e52c7ab

Status: COMPLETE — PASS (2026-12-06)
Target: commit e52c7ab2cab9af3880c1f09ffbb865decfe0ce40 on branch port/s2-w104 (PC worktree A:\Project\openfo3-s2-w104, parent b16892b)
Changes: new crates/fo3_gamebryo_core/src/tile_dtors.rs + one lib.rs registration line

## Verification
- [x] PC HEAD == e52c7ab2cab9af3880c1f09ffbb865decfe0ce40, branch port/s2-w104, parent b16892b ("Port N3-C..."), tracked tree clean (only untracked target-w104/)
- [x] Archive: tar (git archive --format=tar, uncompressed), 16,558,080 bytes
  - SHA-256 PC: 35c13c1de6556486007436caa83c3783977f8f17f61630da981d5ce69cbc7042
  - SHA-256 VM: 35c13c1de6556486007436caa83c3783977f8f17f61630da981d5ce69cbc7042
  - PC == VM: YES. scp with inline quoted options only. Extraction clean, no EOF errors.
- [x] Blob check (LF-normalized git hash-object on VM == git ls-tree on PC):
  - tile_dtors.rs: ba7588607fb35252b85c886bea5cfebd45e69075 == ba7588607fb35252b85c886bea5cfebd45e69075 PASS
  - lib.rs: 63944d69e45fb51d5dbdf2063d8a89fca464197a == 63944d69e45fb51d5dbdf2063d8a89fca464197a PASS
- [x] Stale-binary guard: all extracted files' mtimes reset to NOW before building
- [x] cargo check -p fo3_gamebryo_core — exit 0 (rustup 1.99.1, flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch)
- [x] cargo check -p fo3_gamebryo_core --tests — exit 0

## Warning attribution (FULL list)
cargo check (lib):
1. fo3_esm image_space.rs:32 unused import `Read` — known pre-existing
2. fo3_esm dial.rs:471 unused mut — known pre-existing
3. fo3_gamebryo_core geometry.rs:1072 never-read assignment to `world` — known pre-existing

cargo check --tests (adds):
4. fo3_gamebryo_core bs_simple_array_dtors.rs:1154 unused variable `header` — known pre-existing (tests only)
5. fo3_gamebryo_core bs_simple_array_dtors.rs:1158 unused variable `header` — known pre-existing (tests only)
6. fo3_gamebryo_core reserved_noops.rs:41 function-pointer comparison — known pre-existing (tests only)

ZERO warnings attributable to tile_dtors.rs or lib.rs.

Logs: ~/workspace/openfallout3/step2-scratch-ck-n4f/check1.log, check2.log
Result: PASS
