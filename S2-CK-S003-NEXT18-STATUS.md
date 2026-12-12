# S2-CK-S003-NEXT18 lane status (VM cargo-check)

- Lane: S2-CK-S003-NEXT18, VM cargo-check pre-check of S003 NEXT18 slice, crate fo3_esm (w01 lineage). VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged.)

## Commit verification
- Short hash supplied in brief: 3d9753b
- Resolved on PC via `git rev-parse 3d9753b`: 3d9753bd433bd525d830b89be1387a9ed5874f91 ("S003 NEXT18: outer notify setters and block load, list copy, name set, small value holders", parent be6681fb14b2dd6137c6ec65766812223b612fa1 — the NEXT17 commit, matches w01 lineage).
- At verification time PC HEAD == 3d9753bd433bd525d830b89be1387a9ed5874f91, tree A:\Project\openfo3-s2-w01. Archived the NAMED commit explicitly regardless of HEAD.

## Transfer
- PC: `git archive --format=tar -o A:\tmp\ck-next18.tar 3d9753bd433bd525d830b89be1387a9ed5874f91` — size 10,598,400, PC SHA-256 (certutil) 4c3aeb8eff0f6e283c71b64cebe3c86577374ca8ca203495f966940a0bbe56f1.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-next18/ck-next18.tar; waited for transfer completion (SCP_EXIT=0) before extracting.
- VM SHA-256: 4c3aeb8eff0f6e283c71b64cebe3c86577374ca8ca203495f966940a0bbe56f1 — MATCHES PC. Size 10,598,400 matches.
- Extracted to step2-scratch-ck-next18/src; crates/fo3_esm/src/actor_base_accessors.rs present, 574 lines.

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-next18/target; log step2-scratch-ck-next18/run.log; rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 invoked from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- `cargo check -p fo3_esm`: **PASS** (CHECK_EXIT=0, Finished in 29.18s). 0 errors. Exactly 2 warnings, both known pre-existing in untouched files: unused import `Read` in records/image_space.rs:32, unused mut in records/dial.rs:471. **No warnings in actor_base_accessors.rs.**
- `cargo test -p fo3_esm` (full crate): **PASS** (FULL_EXIT=0) — lib **172 passed / 0 failed**; integration binaries all green: environment_fixtures 9, navm_walk 1, real_character 6, real_effects 8, real_environment 5, real_esm 6, real_navm 2 (37 total); doc-tests 0. Exit 0.
- New module tests: 14 actor_base_accessors::tests all passed (byte_at_one_based_reads_from_the_start, data_block_load_skips_gated_byte_and_missing_source, data_block_load_notifies_per_store_and_clamps, flag_byte_setters_store_and_notify_with_8, level_dword_setter_stores_little_endian, list_copy_replaces_entries, level_byte_setter_gates_at_8, name_set_is_case_insensitive_and_dedupes, pair_state_checks_either_dword, name_block_load_requires_context_and_tag, seven_byte_block_fill_copy_and_gated_loads, resolved_short_value_defaults_to_zero, short_value_round_trips_and_clears, twin_dword_block_starts_zeroed).
- Baseline check: expected lib 172 passed / 0 failed (158 at NEXT17 + 14 new), all integration binaries green — **EXACT MATCH observed.**
- Note: test-profile builds additionally show one pre-existing warning `unused variable: marker_id` in test "real_esm_test" — not in actor_base_accessors.rs and not present in `cargo check` (same as NEXT17).

## Result
- **CHECK-PASS** for named commit 3d9753bd433bd525d830b89be1387a9ed5874f91, crate fo3_esm, NEXT18 slice (actor_base_accessors.rs).
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/archive/hash).
