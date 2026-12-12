# S2-CK-GD STATUS — snapshot 9d56345 (GEN-THUNK G-D, 44 rows)
Started: 2026-12-06 07:25 JST (subagent)
Snapshot commit: 9d563450baa2167eb971a8fde6c154924dc498d4 on port/s2-w112
PC worktree: A:\Project\openfo3-s2-w112
Status: IN PROGRESS — PC HEAD verified
- PC HEAD: 9d563450baa2167eb971a8fde6c154924dc498d4 == snapshot commit ✓
- Branch: port/s2-w112 ✓
- Tracked tree clean: git status --porcelain shows only untracked `?? target-w112/` (no tracked modifications) ✓
- ls-tree blobs at 9d56345:
  - crates/fo3_ui/src/exit_cleanup_thunks.rs: 17c4cd146849ceda142ff2272e0794b5c8c45a75
  - crates/fo3_ui/src/lib.rs: c84db6430f65dd4256c572c8d68fc9d5cfabee38
- PC tree file count (git ls-tree -r): 476
- Archive (git archive --format=tar, uncompressed): A:\tmp\s2-ck-gd-9d56345.tar
  - PC SHA-256: 036C24CF79A51A29E8D50F2D0EB80F453B4536E855B282815F9E56AD8012422F
  - VM SHA-256: 036c24cf79a51a29e8d50f2d0eb80f453b4536e855b282815f9e56ad8012422f — MATCH
  - Size both sides: 17,520,640 bytes — MATCH
- Extracted file count (VM): 476 — MATCH vs PC ls-tree count
- Blob check (LF-normalized git hash-object, CRLF stripped):
  - exit_cleanup_thunks.rs: 17c4cd146849ceda142ff2272e0794b5c8c45a75 == ls-tree ✓
  - lib.rs: c84db6430f65dd4256c572c8d68fc9d5cfabee38 == ls-tree ✓
- Stale-binary guard: all extracted files' mtimes reset to NOW (touch) ✓
- Build (VM, rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-gd/target):
  - `cargo check -p fo3_ui`: exit 0 ✓
  - `cargo check --tests -p fo3_ui`: exit 0 ✓
  - Warnings in snapshot's own files (exit_cleanup_thunks.rs, lib.rs): ZERO in both checks ✓
  - Pre-existing warnings elsewhere (not failures): check: fo3_esm 2 (image_space.rs:32 unused import `Read`; dial.rs:471 unused mut). check --tests: same 2 + fo3_bsa 1 (hash.rs:64 unused mut). No stdcall_noops.rs / reserved_noops.rs warnings observed in this run.
- Scoped test `cargo test -p fo3_ui`: exit 101 — **232 passed / 2 failed / 234 total** (expected exactly 237 passed / 0 failed) ✗
  - Failures (reproduced on rerun, filtered hk_string_ptr run: 6 passed / 2 failed):
    - hk_string_ptr::tests::assign_stores_the_exact_pointer — panicked at crates/fo3_ui/src/hk_string_ptr.rs:96:9, assertion left==right failed, left 0x55c4884ffe90 right 0x55c4884ffe91 (off by one)
    - hk_string_ptr::tests::reassign_replaces_the_stored_pointer — panicked at crates/fo3_ui/src/hk_string_ptr.rs:142:9, assertion left==right failed, left 0x55c4884fe1f6 right 0x55c4884fe1f7 (off by one)
  - Both failures are in hk_string_ptr.rs, NOT in the snapshot's G-D files; all 14 exit_cleanup_thunks tests passed. But the protocol criterion is exact (237/0), so this is a FAIL regardless.
  - Note: cargo stopped after the lib test failure, so no doc-test suite ran; lib suite alone contained 234 tests vs the expected 237 total passed.
- Logs: ~/workspace/openfallout3/step2-scratch-ck-gd/{check.log,check-tests.log,test.log,test-hk-rerun.log}

## VERDICT: FAIL
Reason: scoped test count mismatch — measured 232 passed / 2 failed (234 total, exit 101) vs required exactly 237 passed / 0 failed. All other criteria passed (HEAD, clean tracked tree, archive SHA-256/size match, file count 476, both blob hashes match, both cargo checks exit 0, zero warnings in snapshot's own files). The 2 failing tests are in hk_string_ptr.rs (pre-existing file outside the G-D snapshot files), pointer assertions off by one, reproducible.
