# S2-CK-S003-NEXT22 lane status (VM cargo-check)

- Lane: S2-CK-S003-NEXT22, VM cargo-check of S003 NEXT22 slice, crate fo3_esm (w01 lineage). VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes.
- Started 2026-12-05 ~09:34 JST. Target commit: 54f6e93dfbcb46f304be6868114960ca0e0573a4. Expected: check PASS; lib 221/0, integration 37/0, total 258/0.
- Transfer: commit resolved on PC = 54f6e93dfbcb46f304be6868114960ca0e0573a4 ("S003 NEXT22: node match predicate, reference refresh, paired refresh, group code resolution, transform reset, record save, slot save size, form save dispatch, sequence dispatch, group entry play"), archived the NAMED commit explicitly regardless of HEAD. PC tar A:\tmp\ck-next22.tar size 10,721,280, PC SHA-256 466D7EE48B07D3EEF226FF5F0C17D7E54FFD486BEA7400F3C9E19E001FB7E396. scp single file (options inline+quoted, never in a shell variable) completed SCP_EXIT=0. VM SHA-256 466d7ee48b07d3eef226ff5f0c17d7e54ffd486bea7400f3c9e19e001fb7e396 — MATCHES PC; size 10,721,280 matches. Extracted to step2-scratch-ck-next22/src: 404 files, exactly matching tar listing (467 members − 63 dirs). (No tool result flagged.)

## Verification (VM, cargo/rustc 1.99.1 invoked from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-next22/target; logs step2-scratch-ck-next22/check.log and run.log)
- `cargo check -p fo3_esm`: **PASS** (CHECK_EXIT=0, Finished dev profile in 26.61s). 0 errors. Exactly 2 warnings, both known pre-existing: unused import `Read`, unused mut (same as NEXT21).
- `cargo test -p fo3_esm` (full crate): **PASS** (FULL_EXIT=0) — lib **221 passed / 0 failed**; integration binaries all green: environment_fixtures 9, navm_walk 1, real_character 6, real_effects 8, real_environment 5, real_esm 6, real_navm 2 (37 total); doc-tests 0. Total **258 passed / 0 failed** (258 individual `... ok` lines counted in log).
- Test-profile builds additionally show the same pre-existing warning `unused variable: marker_id` in test "real_esm_test" (same as prior lanes; not present in cargo check).
- Baseline check: expected lib 221/0, integration 37/0, total 258/0 — **EXACT MATCH observed. No discrepancy.**

## Result
- **CHECK-PASS** for named commit 54f6e93dfbcb46f304be6868114960ca0e0573a4, crate fo3_esm, NEXT22 slice.
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/log/archive/hash).
