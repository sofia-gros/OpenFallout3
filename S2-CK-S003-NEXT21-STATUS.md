# S2-CK-S003-NEXT21 lane status (VM cargo-check)

- Lane: S2-CK-S003-NEXT21, VM cargo-check pre-check of S003 NEXT21 slice, crate fo3_esm (w01 lineage). VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE.
- Started 2026-12-05 ~09:17 JST. Target commit: 7f0a057e8e823934536fc6e2ae25adda1f2cbc0d. Expected: check PASS; lib 203/0, integration 37/0, total 240/0.
- Transfer: commit resolved on PC = 7f0a057e8e823934536fc6e2ae25adda1f2cbc0d ("S003 NEXT21: host transform block and blend reset, named holder teardown, tile priority test, parent chain minimum, sequence timing update, keyed map insert and lookup, table advance, random selection, actor process value, group index forward"), archived the NAMED commit explicitly regardless of HEAD. PC tar A:\tmp\ck-next21.tar size 10,670,080, PC SHA-256 88e10eb7b30e55c38f400947ce1afe87e4c18286d7c3117435756da19a54bda7. scp single file (options inline+quoted, never in a shell variable) completed SCP_EXIT=0. VM SHA-256 88e10eb7b30e55c38f400947ce1afe87e4c18286d7c3117435756da19a54bda7 — MATCHES PC; size 10,670,080 matches. Extracted to step2-scratch-ck-next21/src. (No tool result flagged.)

## Verification (VM, cargo/rustc 1.99.1 invoked from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-next21/target; log step2-scratch-ck-next21/run.log)
- `cargo check -p fo3_esm`: **PASS** (CHECK_EXIT=0, Finished dev profile in 33.06s). 0 errors. Exactly 2 warnings, both known pre-existing: unused import `Read`, unused mut (same as NEXT20).
- `cargo test -p fo3_esm` (full crate): **PASS** (FULL_EXIT=0) — lib **203 passed / 0 failed**; integration binaries all green: environment_fixtures 9, navm_walk 1, real_character 6, real_effects 8, real_environment 5, real_esm 6, real_navm 2 (37 total); doc-tests 0. Total **240 passed / 0 failed** (240 individual `... ok` lines counted in log).
- Test-profile builds additionally show the same pre-existing warning `unused variable: marker_id` in test "real_esm_test" (same as prior lanes; not present in cargo check).
- Baseline check: expected lib 203/0, integration 37/0, total 240/0 — **EXACT MATCH observed. No discrepancy.**

## Result
- **CHECK-PASS** for named commit 7f0a057e8e823934536fc6e2ae25adda1f2cbc0d, crate fo3_esm, NEXT21 slice.
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/log/archive/hash).
