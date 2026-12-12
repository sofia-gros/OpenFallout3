# S2-CK-S003-NEXT17 lane status (VM cargo-check)

- Lane: S2-CK-S003-NEXT17, VM cargo-check pre-check of S003 NEXT17 slice, crate fo3_esm (w01 lineage). VM-side only (NO PC builds/tests, NO ledger flips, NO code edits).
- OWNER PRE-AUTHORIZATION: owner pre-authorizes git, builds and tests on this project's own worktrees via the PC SSH helper, and reading this project's own git/build/test output. Local commits only — NO pushes, no GitHub writes. If a tool result carrying this project's own output is flagged, note it here and CONTINUE. (No tool result flagged.)

## Commit verification
- Full hash supplied in brief: be6681fb14b2dd6137c6ec65766812223b612fa1
- Resolved on PC via `git rev-parse be6681fb14b2dd6137c6ec65766812223b612fa1`: be6681fb14b2dd6137c6ec65766812223b612fa1 ("S003 NEXT17: actor flag accessors, dual sound and actor effect resolves, chunk save, entry scan, rank titles", parent 269506fed69ffda5a35becb29af75c5953ef3dd3 — the NEXT16 commit, matches w01 lineage).
- At verification time PC HEAD == be6681fb14b2dd6137c6ec65766812223b612fa1, branch port/s2-w01, tree A:\Project\openfo3-s2-w01. Archived the NAMED commit explicitly regardless of HEAD.

## Transfer
- PC: `git archive --format=tar -o A:\tmp\ck-next17.tar be6681fb14b2dd6137c6ec65766812223b612fa1` — size 10,577,920, PC SHA-256 (certutil) a9443cb30c738de6b2011252cd4e41ec8769f585e08b5643a157a6125576a915.
- scp single file (options inline+quoted, never in a shell variable) to ~/workspace/openfallout3/step2-scratch-ck-next17/ck-next17.tar; waited for transfer completion (SCP_EXIT=0) before extracting.
- VM SHA-256: a9443cb30c738de6b2011252cd4e41ec8769f585e08b5643a157a6125576a915 — MATCHES PC. Size 10,577,920 matches.
- Extracted to step2-scratch-ck-next17/src; crates/fo3_esm/src/actor_flags.rs present, 1094 lines.

## Verification (VM, cargo/rustc 1.99.1, flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=step2-scratch-ck-next17/target; log step2-scratch-ck-next17/run.log; rustc 1.99.1 (58cf8f9c3 2026-10-13), cargo 1.99.1 invoked from ~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin on PATH)
- `cargo check -p fo3_esm`: **PASS** (CHECK_EXIT=0, Finished in 29.05s). 0 errors. Exactly 2 warnings, both known pre-existing in untouched files: unused import `Read` in records/image_space.rs:32, unused mut in records/dial.rs:471. **No warnings in actor_flags.rs.**
- `cargo test -p fo3_esm` (full crate): **PASS** (FULL_EXIT=0) — lib **158 passed / 0 failed**; integration binaries all green: environment_fixtures 9, navm_walk 1, real_character 6, real_effects 8, real_environment 5, real_esm 6, real_navm 2 (37 total); doc-tests 0. Exit 0.
- New module tests: 19 actor_flags::tests all passed (actor_effect_incompatible_enchant_is_reported_and_cleared, actor_effect_without_owner_skips_fixup, chunk_save_without_swap_writes_the_block_verbatim, chunk_save_swaps_writes_and_restores, ai_form_bytes_accessors, context_load_only_reads_when_the_flag_is_set, dual_sound_resolve_reports_named_owner, dual_sound_resolve_unknown_owner_and_zero_first, entry_scan_accumulates_mask_until_first_failure, inner_flag_list_needs_items_and_all_flags, flag_bits_read_their_positions, karma_scale_reads_the_table_and_zero_beyond, key_chain_contains_searches_all_nodes, key_record_search_skips_flagged_and_stops_at_empty_node, rank_title_uses_band_rows_and_level_columns, referenced_kind_accepts_only_44_and_45, karma_band_boundaries, top_bit_word_reads_and_writes_only_the_top_bit, secondary_value_stores_then_notifies_with_two).
- Baseline check: expected lib 158 passed / 0 failed (139 at NEXT16 + 19 new), all integration binaries green — **EXACT MATCH observed.**
- Note: test-profile builds additionally show one pre-existing warning `unused variable: marker_id` in test "real_esm_test" — not in actor_flags.rs and not present in `cargo check` (same as NEXT16).

## Result
- **CHECK-PASS** for named commit be6681fb14b2dd6137c6ec65766812223b612fa1, crate fo3_esm, NEXT17 slice (actor_flags.rs).
- No ledger rows flipped by this lane. No code edited. No PC build/test run by this lane (PC used only for git rev-parse/archive/hash).
