# S2-CK-REHOME-BESPOKE-4-FP — STATUS

Lane: S2-CK-REHOME-BESPOKE-4-FP (VM-side cargo-check lane, OpenFallout3 STEP 2)
Task: independent VM compile-check of commit 34485c033aa88ecb636613ff712cb75e63253050 on branch port/s2-w50 (PC worktree A:\Project\openfo3-s2-w50) — flag_predicates.rs +838/−0 vs int6 @ 2b5a302.
Check: `cargo check -p fo3_gamebryo_core` under flock, CARGO_BUILD_JOBS=2, private target dir.
Scratch: ~/workspace/openfallout3/step2-scratch-ck-rhb4fp/
Owner pre-authorization: git/builds/tests on this project's own worktrees pre-authorized (2026-11-26 standing + 2026-12-04 23:33 order). Local commits: NONE made by this lane.

## Stage log
- [x] Stage 0: early status written; toolchain verified (cargo/rustc 1.99.1 via rustup toolchain dir).
- [x] Stage 1: git archive (FILE form, `git -c core.autocrlf=false archive -o A:\tmp\ck-rhb4fp-34485c0.tar 34485c0...`) from PC w50 — PC HEAD verified 34485c033aa88ecb636613ff712cb75e63253050 before archiving. Tar size 15,278,080 bytes; PC SHA-256 6D1643C84ED2C83080AD08A075D2AB804E3A182AF99616FBB7355EF24361324A; scp (single file, inline quoted options) exit 0; VM SHA-256 6d1643c84ed2c83080ad08a075d2ab804e3a182af99616fbb7355ef24361324a — MATCH. Extracted via tarfile.next()+extractfile() per-member route with length checks, chunked 64 KiB reads: 520 members, no length mismatches.
- [x] Stage 2: flag_predicates.rs blob identity — method: git blob SHA-1 = SHA-1("blob <len>\0" + raw bytes) over extracted file (129,569 bytes, no CRLF present). Result: a43e7ecb75e856e1a21952accab971e131c956ce — MATCHES PC `git rev-parse 34485c0:crates/fo3_gamebryo_core/src/flag_predicates.rs` = a43e7ecb75e856e1a21952accab971e131c956ce. LF-normalized hash identical (no CRLF to normalize).
- [x] Stage 3: cargo check DONE — **CARGO_EXIT=0**. Command: `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<scratch>/target cargo check -p fo3_gamebryo_core` (cargo/rustc 1.99.1, rustup toolchain bin on PATH). Finished `dev` profile in 26.77s. Log: ~/workspace/openfallout3/step2-scratch-ck-rhb4fp/cargo-check.log
  - Errors: 0.
  - Warnings (verbatim summary lines): `warning: \`fo3_esm\` (lib) generated 2 warnings` and `warning: \`fo3_gamebryo_core\` (lib) generated 1 warning` — 3 individual warnings total, all pre-existing and unrelated to the target file: fo3_esm unused import `Read` + unused `mut` in dial.rs:471; fo3_gamebryo_core unused assignment `world` in geometry.rs:907. **Zero warnings or errors reference flag_predicates.rs.**

## Verdict
PASS — independent VM cargo check of committed tree 34485c033aa88ecb636613ff712cb75e63253050 is clean (exit 0), and the extracted flag_predicates.rs is blob-identical to the commit (git blob SHA-1 a43e7ecb75e856e1a21952accab971e131c956ce).
