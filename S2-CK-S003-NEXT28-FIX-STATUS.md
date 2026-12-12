# S2-CK-S003-NEXT28-FIX — VM cargo-check pre-check

Lane: S2-CK-S003-NEXT28-FIX
Task: VM `cargo check -p fo3_esm` for commit 78aea298673889ec02d3eb22f50cc2cc3d865fd3
PC worktree: A:\Project\openfo3-s2-w01, branch port/s2-w01
Started: 2026-12-05 11:52 JST
Mode: READ-ONLY (no ledger/code edits)

## Stages
- [x] 1. PC rev-parse named commit → 78aea298673889ec02d3eb22f50cc2cc3d865fd3 (exists, exact match)
- [x] 2. PC git archive → A:\tmp\next28fix-78aea29.tar; PC SHA-256 B65720ED14C6AAA40C62B2EB673EC83CFA8B90D8E87509B49388C52949FD45C4; size 10,885,120 bytes
- [x] 3. scp (options inline/quoted) to ~/workspace/openfallout3/step2-scratch-ck-next28fix/next28fix-78aea29.tar; VM SHA-256 b65720ed14c6aaa40c62b2eb673ec83cfa8b90d8e87509b49388c52949fd45c4 — MATCH; size 10,885,120 — MATCH. Transfer completed before extraction.
- [x] 4. Python tarfile next()+extractfile() extraction with per-member length checks: 470 members, 0 length mismatches. Extracted crates/fo3_esm/src/tagged_holders.rs contains `truncate_value_to_i32` (4 occurrences).
- [x] 5. VM cargo check -p fo3_esm (flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private CARGO_TARGET_DIR): EXIT 0, finished in 21.80s.

## Results
- VERDICT: PASS
- Evidence commit: 78aea298673889ec02d3eb22f50cc2cc3d865fd3
- Tar SHA-256 (PC↔VM): b65720ed14c6aaa40c62b2eb673ec83cfa8b90d8e87509b49388c52949fd45c4 — match; size 10,885,120 both sides
- Tar members: 470; extraction length errors: 0
- cargo check exit code: 0
- Warnings: exactly 2, both the known pre-existing fo3_esm ones — unused import `Read` (crates/fo3_esm/src/records/image_space.rs:32) and unused `mut` (crates/fo3_esm/src/records/dial.rs:471). No new warnings.
- Full log: ~/workspace/openfallout3/step2-scratch-ck-next28fix/cargo-check.log
