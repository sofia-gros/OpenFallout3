# S2-CK-N6A — Clean-check (CK) lane

- Snapshot: b9f163dd2c9ea6c705196a7a8f27b56e5ca709fc on port/s2-w108
- PC worktree: A:\Project\openfo3-s2-w108
- Slice: N6-A, 10 menu dtors, RA 10/10 PASS (RA-N6A + RA-N6A-2)
- Lane started: 2026-12-05T22:21:23Z (VM time; 2026-12-06 07:21 JST)
- Scratch: ~/workspace/openfallout3/step2-scratch-ck-n6a/
- Authorization: git/build/test pre-authorized (owner 2026-11-26 / 2026-12-04 23:33). No risk-flag stops occurred.

## VERDICT: PASS

## Measured record

### PC-side verification
- HEAD == b9f163dd2c9ea6c705196a7a8f27b56e5ca709fc ✓
- Branch: port/s2-w108 ✓
- Tracked tree clean ✓ (only untracked `target-w108/` build dir present; no tracked modifications)
- git ls-tree at b9f163d:
  - crates/fo3_gamebryo_core/src/menu_dtors_extra.rs blob 57be687cc554788bd35a35f22ee527e0eaf7837e
  - crates/fo3_gamebryo_core/src/lib.rs blob a739f244bd96629fbfc84f4f980ee9455132518a
- PC tree file count (git ls-tree -r): 476

### Archive transfer
- git archive --format=tar (uncompressed) of b9f163d, created on PC at A:\tmp\ck-n6a-b9f163d.tar
- Transferred via scp with inline quoted options (no shell-variable option storage)
- SHA-256 PC: 814b91bd5af3c9393f681bbe5da54cc9155ea38781062e566068d8de76d2b50e
- SHA-256 VM: 814b91bd5af3c9393f681bbe5da54cc9155ea38781062e566068d8de76d2b50e
- Match ✓; byte size 17,612,800 on both sides ✓
- Extracted file count: 476 == PC ls-tree count 476 ✓

### Blob check (extracted files are CRLF; LF-normalized git hash-object)
- menu_dtors_extra.rs: 57be687cc554788bd35a35f22ee527e0eaf7837e == ls-tree ✓
- lib.rs: a739f244bd96629fbfc84f4f980ee9455132518a == ls-tree ✓

### Stale-binary guard
- All extracted files' mtimes reset to NOW (touch) before building ✓
- Private CARGO_TARGET_DIR in lane scratch ✓

### VM build (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, rustup 1.99.1 toolchain PATH)
- cargo check -p fo3_gamebryo_core: exit 0
  - Warnings in snapshot's own files (menu_dtors_extra.rs, lib.rs): 0
  - Known pre-existing warnings elsewhere: fo3_esm ×2 (image_space.rs:32 unused import Read; dial.rs:471 unused mut), geometry.rs:1081 ×1 (value assigned to `world` never read)
- cargo check --tests -p fo3_gamebryo_core: exit 0
  - Warnings in snapshot's own files: 0
  - Known pre-existing (--tests): bs_simple_array_dtors.rs:1154/1158 ×2 (unused variable `header`), reserved_noops.rs:41 ×1, stdcall_noops.rs ×9 function-pointer-comparison; plus the same fo3_esm ×2 and geometry.rs:1081 ×1 as in check

### Scoped test
- cargo test -p fo3_gamebryo_core: exit 0
- **887 passed / 0 failed** / 0 ignored — exactly the required count ✓ (plus a 0-test doc/aux target, 0/0)

### Notes
- No port code, ledgers, or STEP2-STATUS.md edited. Logs: step2-scratch-ck-n6a/{check.log, check-tests.log, test.log}.
