# S2-REHOME-BESPOKE-3-FP — STATUS

Lane: S2-REHOME-BESPOKE-3-FP-IMPL (PC implementation, flag_predicates slice of BESPOKE-3 re-home)
Worktree: A:\Project\openfo3-s2-w49, branch port/s2-w49
Base: int6 @ 2a273f9ae072ba94471b7d3d4e79415b330a966d (INT-24 head — post-INT-24, required for TripleFieldSet)
Analysis: S2-REHOME-BESPOKE-3-ANALYSIS-STATUS.md — verdict RE-HOME 22/25; this slice = flag_predicates FP, 19 rows, ALL class A, expected +16 tests.

## Scope (19 rows, all class A)
- 17 rows: verbatim new-owner/free-fn carries from w27's flag_predicates.rs @ da5c94a.
- L22 0x401830: additive `flag_bit_9` method on the existing `DwordFlagSet`.
- L209 0x408fc0: additive `differs_from` method on `TripleFieldSet` (created by BESPOKE-2 L210, exists in int6 ONLY after INT-24 — base MUST be int6 @ 2a273f9, never bare b88070e).

Rows: L22 0x401830, L244 0x409c90, L789 0x41e8a0, L100 0x403810, L611 0x4138c0, L32 0x401b00, L69 0x402a10, L240 0x409af0, L213 0x4090f0, L255 0x40a060, L680 0x41cda0, L209 0x408fc0, L134 0x405070, L832 0x41f9a0, L833 0x41f9e0, L145 0x405510, L144 0x4054c0, L159 0x405ca0, L158 0x405c50.

RA-verified facts to preserve: 0x4138c0 returns (nonzero-count == 0) via sete; 0x4090f0 clamp constants are f64 1.0/0.0; 0x41cda0 thresholds 0/25/50/75/100 (stride 12); 0x408fc0 fucompp — NaN counts as different, ≡ Rust !(a == b); 0x409af0 f64 sin/cos proven by a 598,268-input sweep (carry the implementation approach).

Collision census (analysis §3): zero hits for every bespoke-3 identifier/test name in int6's flag_predicates.rs — re-verify cheaply while placing code.

## Baseline
int6 @ 2a273f9: fo3_gamebryo_core 259/0 (expected). Post-edit expectation: exactly 275/0 (259 + 16).

## Stage log
- [x] Stage 0: early status written; analysis + GEN + RA records read in full.
- [x] Stage 1: worktree A:\Project\openfo3-s2-w49 created as LOCAL clone of openfo3-int6; HEAD verified == 2a273f9ae072ba94471b7d3d4e79415b330a966d; branch port/s2-w49 created at that HEAD; git identity set (sofia-gros <sofiagros4@gmail.com>); origin re-pointed to the GitHub URL; tree clean. Telemetry at setup: A: ~90.8 GB free, C: ~35.2 GB free (both >= 30 GB floor).
- [x] Stage 2: baseline cargo test -p fo3_gamebryo_core = **259 passed / 0 failed** exactly (PC, w49, CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-w49; pre-run process check: a cargo/rustc pair was building fo3_viewer --release against openfo3-int6 — another lane's milestone build — nothing running against w49). Collision census re-verified locally: zero hits for all 46 bespoke-3 identifiers/test names in int6's flag_predicates.rs @ 2a273f9; TripleFieldSet present with copy_from (separate-impl differs_from target confirmed); DwordFlagSet present and identical in shape.
- [x] Stage 3: implemented 19 rows in crates/fo3_gamebryo_core/src/flag_predicates.rs ONLY. Method: extracted w27 @ da5c94a sections verbatim (source sha256 2de19db1…, matches the analysis's fetched-file hash) — flag_bit_9 snippet into the existing DwordFlagSet impl; the 528-line bespoke-3 owner/free-fn block (incl. the separate TripleFieldSet::differs_from impl block) inserted before the tests module; the 16 bespoke-3 tests appended to the tests module. Local diff vs int6 @ 2a273f9: +690 lines, 0 removed, 0 modified. Uploaded to w49 (sha256 b2f2f85b… verified on PC); git diff --stat on PC: 1 file, +690/−0. Naming gate re-checked: no canon addresses / decompiler identifiers in the added lines beyond int6's existing field-offset doc convention.
- [x] Stage 4: post-edit cargo test -p fo3_gamebryo_core = **275 passed / 0 failed** exactly (259 + 16; PC, w49, CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-w49; pre-run process check: no cargo/rustc running).
- [x] Stage 5: committed on port/s2-w49 (single commit, flag_predicates.rs only, +690/−0); tree clean after commit; parent = 2a273f9. NO ledger edits. Local only, no push.

## Commit
**d7317c5f300bd54b7c0dfc743b925858635c5408** on port/s2-w49 (parent 2a273f9ae072ba94471b7d3d4e79415b330a966d), 1 file (crates/fo3_gamebryo_core/src/flag_predicates.rs), +690/−0.

## Implemented rows (19, all in flag_predicates.rs)
L22 0x401830 (`DwordFlagSet::flag_bit_9`, additive on existing owner), L244 0x409c90 (`RotationFieldSet::copy_rotation_and_mark_dirty`), L789 0x41e8a0 (`TimedValueFields::copy_from_if_present`), L100 0x403810 (`index_of_value_in_chain` over `SearchNodeChain`), L611 0x4138c0 (`EmbeddedNodeChain::has_no_nonzero_values`), L32 0x401b00 (`ZeroedRecordFields::new_zeroed`), L69 0x402a10 (`TextRecordAt3C::text_copy`), L240 0x409af0 (`sine_and_cosine`), L213 0x4090f0 (`ClampedValueAt8::store_clamped`), L255 0x40a060 (`LinkedDwordHolder::differs_from`), L680 0x41cda0 (`threshold_bucket`), L209 0x408fc0 (`TripleFieldSet::differs_from`, additive separate impl block on the INT-24-landed owner), L134 0x405070 (`byte_or_shared_fallback` over `ByteHolderAt4`/`SharedByteFallback`), L832 0x41f9a0 (`KeyedEntryChain::has_key_with_flag_above_minus_one`), L833 0x41f9e0 (`KeyedEntryChain::has_key_with_flag_minus_one`), L145 0x405510 (`CastTargetFieldsA::copy_from_cast_source`), L144 0x4054c0 (`CastTargetFieldsA::differs_from_cast_source`), L159 0x405ca0 (`CastTargetFieldsB::copy_from_cast_source`), L158 0x405c50 (`CastTargetFieldsB::differs_from_cast_source`).

## Test evidence
PC, w49, CARGO_BUILD_JOBS=3, private target A:\tmp\s2t-w49: baseline (pre-edit) `cargo test -p fo3_gamebryo_core` = **259 passed / 0 failed**; post-edit = **275 passed / 0 failed** (259 + 16 carried tests, exactly the expected delta). Carried tests (16): dword_flag_set_reads_bit_9, rotation_field_set_copy_stores_all_nine_and_sets_both_dirty_bytes, timed_value_fields_copy_only_runs_with_a_source, index_of_value_in_chain_walks_from_the_head, embedded_node_chain_reports_whether_all_values_are_zero, zeroed_record_fields_start_at_zero, text_record_copy_returns_the_stored_text, sine_and_cosine_at_zero_are_exact, clamped_value_store_clamps_and_keeps_nan, linked_dword_holder_difference_covers_presence_and_value, threshold_bucket_uses_the_binary_thresholds, triple_field_set_difference_treats_nan_as_different, byte_or_shared_fallback_prefers_the_owner_and_resets_the_shared, keyed_entry_chain_flag_checks_continue_past_key_only_matches, cast_target_fields_a_copy_and_difference_follow_the_source_layout, cast_target_fields_b_copy_and_difference_follow_the_source_layout. Conditional rows pin both branches incl. absent/not-found (None-source copies no-op, None difference = true, absent chain index = 0, shared-fallback write-0 on every None call) — carried verbatim from the RA-verified w27 tests.

## Flags
- The exec result carrying the worktree-clone git output was flagged by an execution-risk check. This is the project's own git output on its own worktree, covered by the owner's pre-authorization in the brief (2026-11-26 standing instruction + 2026-12-04 order); noted here and the lane CONTINUES, per the brief and the standing execution-risk rule.
