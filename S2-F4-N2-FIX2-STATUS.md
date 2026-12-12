# S2-F4-N2-FIX2 STATUS
Started 2026-12-06
Task: Fix 2 warnings in ni_runtime_dtors.rs tests (blends_block never read)
Worktree: A:\Project\openfo3-s2-w92 branch port/s2-w92 HEAD expected 643eb4d
Status: starting - verifying HEAD/clean
- HEAD verified 643eb4d03dace7bda3ede896e7aab6cbe8f9a169, branch port/s2-w92, clean before edit.
- Mechanism: assert_eq!(blends_block[0], 3) / assert_eq!(blends_block[0], 0) immediately after each assignment, before destroy. Production reads count via raw pointer (header+4 array, count at header), which rustc cannot track, hence unused-assignment lint. Safe-code assert genuinely reads the value, pins it, and does not mutate memory, so destroy observes identical input.
- Diff vs 643eb4d: 1 file, 2 insertions, 0 deletions. Hunks at ni_runtime_dtors.rs @@ -3507 (test multi_target_nonzero_header_count_scalar_deletes_blends) and @@ -3546 (test multi_target_zero_header_count_manager_frees_header), both inside mod fam4_n2_dtor_tests (test code only).
- Verification running on PC.
- Verification (PC, cargo.exe, private CARGO_TARGET_DIR=A:\tmp\s2-f4-n2-fix2-target):
  - cargo test -p fo3_gamebryo_core: 529 passed / 0 failed (count unchanged); both named tests ok.
  - cargo check -p fo3_gamebryo_core --tests: exit 0, ZERO warnings mentioning ni_runtime_dtors.rs. Remaining warnings only pre-existing: fo3_esm x2, geometry.rs x1, bs_simple_array_dtors.rs x2, reserved_noops.rs x1.
- Commit (local, NO PUSH): 83c95e9ee2dae5d97f978eba6fa0032d4151d62b on port/s2-w92, parent 643eb4d. Worktree clean after commit.
- Status: COMPLETE
