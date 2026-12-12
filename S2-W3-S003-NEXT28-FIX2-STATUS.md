# S2-W3-S003-NEXT28-FIX2 — FINISHER (VM lane, PC worktree w01)

- Lane: S2-W3-S003-NEXT28-FIX2. Finisher for S2-W3-S003-NEXT28-FIX. Scope: ONE element — f64->i32 conversion in form_value (row 0045bd90) in crates/fo3_esm/src/tagged_holders.rs. No ledger flips. Local commit only, no pushes.
- Started: 2026-12-05 11:50 JST (from predecessor state, Improvement #21).

## Stages
- [x] Read predecessor status; re-verified SHA-256: patched 24261659ae10c221239ff5bcb2a307a56debf336737f9ef2b396d54843cbec55 OK; pristine d0b6794397a44009ac8471e6cd2c416df30fa6e4a3f223fb6719a6c2c8df566b OK
- [x] Diff patched vs pristine: exactly +57/-5 content lines (helper truncate_value_to_i32 + 2 call sites + doc comment + 1 new test form_value_conversion_matches_the_original_edges). Naming grep on added lines: ZERO matches (no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses).
- [x] VM tests (flock, CARGO_BUILD_JOBS=2): lib 287 passed / 0 failed, integration 37 / 0 (9+1+6+8+5+6+2), doc 0 — total 324, EXACTLY as expected
- [x] PC check: HEAD a2d8eedfa9662c727c6265d645e0fa3ada3ed6ee, branch port/s2-w01, tree clean before transfer. Running cargo (PID 14732, `cargo test -p fo3_esm`) identified as the NEXT28 batch against snapshot A:\tmp\s2snap-w01 (mtime 11:45, staged s2-batch-next28.ps1 11:45) — not the worktree; proceeded per brief.
- [x] Transfer: scp (inline quoted options) to A:\Project\openfo3-s2-w01; PC raw SHA-256 = 24261659AE10C221239FF5BCB2A307A56DEBF336737F9EF2B396D54843CBEC55 — EXACT match to VM patched hash (no line-ending divergence); PC git diff --stat = +57/-5, one file only.
- [x] Local commit on port/s2-w01 (no push). Tree clean after commit.

## Commit
**78aea298673889ec02d3eb22f50cc2cc3d865fd3** on port/s2-w01 — "S003 NEXT28-FIX: cvttsd2si edge semantics for form_value row 0045bd90" (parent a2d8eed). Recorded 2026-12-05 immediately after commit.

## VM cargo-check pre-check (lane S2-CK-S003-NEXT28-FIX, 2026-12-05)
- Verdict: PASS. Evidence commit 78aea298673889ec02d3eb22f50cc2cc3d865fd3 (rev-parse confirmed on PC, exact).
- Tar A:\tmp\next28fix-78aea29.tar: PC SHA-256 B65720ED14C6AAA40C62B2EB673EC83CFA8B90D8E87509B49388C52949FD45C4; VM SHA-256 b65720ed14c6aaa40c62b2eb673ec83cfa8b90d8e87509b49388c52949fd45c4 — MATCH; size 10,885,120 bytes both sides.
- Extraction (Python tarfile next()+extractfile(), per-member length checks): 470 members, 0 length mismatches; extracted crates/fo3_esm/src/tagged_holders.rs contains `truncate_value_to_i32` (4 occurrences).
- cargo check -p fo3_esm (VM, flock, CARGO_BUILD_JOBS=2, toolchain 1.99.1): exit 0, 21.80s. Warnings: exactly 2, both known pre-existing (unused import `Read` records/image_space.rs:32; unused `mut` records/dial.rs:471). No new warnings.
- Full log: ~/workspace/openfallout3/step2-scratch-ck-next28fix/cargo-check.log; lane status: ~/workspace/openfallout3/S2-CK-S003-NEXT28-FIX-STATUS.md
