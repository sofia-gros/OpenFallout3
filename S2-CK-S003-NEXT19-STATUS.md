# S2-CK-S003-NEXT19 lane status (VM cargo-check)

- Lane: S2-CK-S003-NEXT19, VM cargo-check pre-check of S003 NEXT19 slice, crate fo3_esm (w01 lineage). VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged.)

## Commit verification
- Full hash supplied in brief: adc5dcca5faad530139099d2c02b5f7efeaef471
- Resolved on PC via `git rev-parse adc5dcca5faad530139099d2c02b5f7efeaef471`: adc5dcca5faad530139099d2c02b5f7efeaef471 ("S003 NEXT19: cast field read, wide value copy, counted block, entry save, flagged owner checks, snapshot merge/equality"). Archived the NAMED commit explicitly regardless of HEAD, tree A:\Project\openfo3-s2-w01.

## Transfer
- PC: `git archive --format=tar -o A:\tmp\ck-next19.tar adc5dcca5faad530139099d2c02b5f7efeaef471` — size 10,608,640, PC SHA-256 (certutil) 9261241005a64951061360adfcf09ca56a817b6f04c9248fb7ab9ce837e217cc.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-next19/ck-next19.tar; waited for transfer completion (SCP_EXIT=0) before extracting.
- VM SHA-256: 9261241005a64951061360adfcf09ca56a817b6f04c9248fb7ab9ce837e217cc — MATCHES PC. Size 10,608,640 matches.
- Extracted to step2-scratch-ck-next19/src; crates/fo3_esm/src/entry_state.rs present, 281 lines.

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-next19/target; log step2-scratch-ck-next19/run.log; rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 invoked from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- `cargo check -p fo3_esm`: **PASS** (CHECK_EXIT=0, Finished in 33.73s). 0 errors. Exactly 2 warnings, both known pre-existing in untouched files: unused import `Read` in records/image_space.rs, unused mut in records/dial.rs. **No warnings in entry_state.rs.**
- `cargo test -p fo3_esm` (full crate): **PASS** (FULL_EXIT=0) — lib **180 passed / 0 failed**; integration binaries all green: environment_fixtures 9, navm_walk 1, real_character 6, real_effects 8, real_environment 5, real_esm 6, real_navm 2 (37 total); doc-tests 0. Exit 0. Total **217 passed / 0 failed**.
- New module tests: 7 entry_state::tests all passed (cast_field_value_reads_or_zeroes, copy_wide_value_needs_both_sides, counted_block_new_and_reset, entry_save_writes_in_order, flagged_entry_activate_or_fallback, flagged_entry_owner_check, snapshot_merge_and_equality).
- Baseline check: expected lib 180 passed / 0 failed, integration 37/0, total 217/0 — **EXACT MATCH observed.**
- Note: test-profile builds additionally show one pre-existing warning `unused variable: marker_id` in test "real_esm_test" — not in entry_state.rs and not present in `cargo check` (same as NEXT17/NEXT18).

## Result
- **CHECK-PASS** for named commit adc5dcca5faad530139099d2c02b5f7efeaef471, crate fo3_esm, NEXT19 slice (entry_state.rs).
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/archive/hash).
