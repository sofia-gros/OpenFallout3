# S2-CK-N2 compile check — STATUS
- Lane: S2-CK-N2 (compile check), VM-side only
- Target commit: dbe619f0bc98b62e9d32308920302e1b2c17d648 (branch port/s2-w92, base 31e065d)
- PC worktree: A:\Project\openfo3-s2-w92
- Changed files: crates/fo3_gamebryo_core/src/ni_runtime_dtors.rs, crates/fo3_nif/src/bhk_runtime_dtors.rs
- Started: 2026-12-06 04:23 JST
- Stage: COMPLETE — verdict FAIL (see below; all compiles exit 0, but target-file warning criterion not met)

## Hashes (all MATCH)
- Archive: git archive tar of dbe619f, created on PC at A:\tmp\s2-ck-n2-dbe619f.tar, size 16414720
- Archive SHA-256 PC: 62AFBBBA423B8B568274A36BB25784C12724A40F16C186BD5210E52629340F5F
- Archive SHA-256 VM: 62afbbba423b8b568274a36bb25784c12724a40f16c186bd5210e52629340f5f
- PC git blob ni_runtime_dtors.rs: c305e7ef87b1d7485ad322945df07163d017ea40
- VM LF-normalized blob ni_runtime_dtors.rs: c305e7ef87b1d7485ad322945df07163d017ea40 (MATCH)
- PC git blob bhk_runtime_dtors.rs: 61c44c7fac83b0ebcb2f7a2cb5125ee26c111686
- VM LF-normalized blob bhk_runtime_dtors.rs: 61c44c7fac83b0ebcb2f7a2cb5125ee26c111686 (MATCH)
- Note: tar extraction carries CRLF; LF normalization performed for hash verification (raw CRLF hash-object values differ, as expected).
- All extracted files' mtimes reset to now (2026-12-05T19:24:16Z) before building.

## Cargo checks (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-n2/target, cargo/rustc 1.99.1)
Diagnostic-warning counts below exclude cargo's per-crate "generated N warnings" summary lines.
1. cargo check -p fo3_gamebryo_core — exit 0, 0 errors, 3 diagnostic warnings, 0 in target files
2. cargo check -p fo3_gamebryo_core --tests — exit 0, 0 errors, 8 diagnostic warnings, **2 in target file ni_runtime_dtors.rs**
3. cargo check -p fo3_nif — exit 0, 0 errors, 3 diagnostic warnings, 0 in target files
4. cargo check -p fo3_nif --tests — exit 0, 0 errors, 3 diagnostic warnings, 0 in target files
Logs: step2-scratch-ck-n2/check-{gb,gb-tests,nif,nif-tests}.log ; summary: step2-scratch-ck-n2/checks-summary.txt

## Warnings in target files (must be 0 — NOT met)
- ni_runtime_dtors.rs:3477:9 — warning: value assigned to `blends_block` is never read (`blends_block[0] = 3;`, test multi_target_nonzero_header_count_scalar_deletes_blends)
- ni_runtime_dtors.rs:3516:9 — warning: value assigned to `blends_block` is never read (`blends_block[0] = 0;`, test multi_target_zero_header_count_manager_frees_header)
- These are NEW: PC-side `git diff 31e065d..dbe619f` shows both files are pure additions (2091 + 522 insertions, 0 deletions) and both flagged lines are added lines in that diff.
- bhk_runtime_dtors.rs: 0 warnings in all forms.

## Pre-existing / other-file warnings (not target files)
- fo3_esm (all 4 forms, 2 each): unused import `Read` at crates/fo3_esm/src/records/image_space.rs:32; variable does not need to be mutable at crates/fo3_esm/src/records/dial.rs:471
- fo3_gamebryo_core lib (all 4 forms, 1): value assigned to `world` is never read at crates/fo3_gamebryo_core/src/geometry.rs:1072
- fo3_gamebryo_core --tests only (3 extra, non-target): unused variable `header` x2 at crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs:1154,1158; function pointer comparisons at crates/fo3_gamebryo_core/src/reserved_noops.rs:41

## Verdict: FAIL (per stated PASS criteria)
- Archive + blob hashes match: YES. All four check forms exit 0: YES. No new warnings attributable to target files: NO — 2 new warnings in ni_runtime_dtors.rs test code (lines 3477, 3516).
- Therefore PASS criteria are not fully met. Compilation itself succeeds with 0 errors in all four forms.
