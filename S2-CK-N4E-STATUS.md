# S2-CK-N4E — compile check slice N4-E commit 9f9aa0a

Status: COMPLETE — PASS (2026-12-06)
Target: commit 9f9aa0a8c9665042b5b86328a6f80ec3719f3583 on branch port/s2-w103 (PC worktree A:\Project\openfo3-s2-w103, parent b16892b)
Changes: new crates/fo3_gamebryo_core/src/lock_free_dtors.rs + one lib.rs registration line

## Verification
- [x] PC HEAD == 9f9aa0a8c9665042b5b86328a6f80ec3719f3583, branch port/s2-w103, parent b16892b ("Port N3-C..."), tracked tree clean (only untracked target-w103/)
- [x] Archive: tar (git archive --format=tar, uncompressed), 16,527,360 bytes
  - SHA-256 PC: 19a819600953faaa8609ef0e784af6ec0a433319cc3f5e2ae7387190bec2c78b
  - SHA-256 VM: 19a819600953faaa8609ef0e784af6ec0a433319cc3f5e2ae7387190bec2c78b
  - PC == VM: YES. scp with inline quoted options only. Extraction clean, no EOF errors.
- [x] Blob check (LF-normalized git hash-object on VM == git ls-tree on PC):
  - lock_free_dtors.rs: ad1c7864f8f9e1fd763c005e5a671b894d452f5b == ad1c7864f8f9e1fd763c005e5a671b894d452f5b PASS
  - lib.rs: 06bdfd89a88d4562dd977c436c39a44ef3d317f5 == 06bdfd89a88d4562dd977c436c39a44ef3d317f5 PASS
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

ZERO warnings attributable to lock_free_dtors.rs or lib.rs.

Logs: ~/workspace/openfallout3/step2-scratch-ck-n4e/check1.log, check2.log
Result: PASS
