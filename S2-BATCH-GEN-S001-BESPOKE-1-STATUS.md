# S2-BATCH-GEN-S001-BESPOKE-1 — STATUS

Lane: S2-BATCH-GEN-S001-BESPOKE-1 (PC batch: snapshot build/test + ledger flips)
Scope: commit 1cf82d9377606e58f4cd41c1ffe935b3d1d68157 on branch port/s2-w27 in A:\Project\openfo3-s2-w27; 25 bespoke rows in crates/fo3_gamebryo_core (extra_data.rs + flag_predicates.rs)
RA: PASS 25/25. CK: PASS (exit 0, 0 warnings; blobs extra_data.rs 8c3ee2a6…, flag_predicates.rs 33aa95f6…).

## Stages
- [x] Read impl/RA/CK records
- [x] Baseline (Improvement #18): pre-edit ledger-S001.tsv field-5 合格 count = 374 — matches expected sequence value 374 exactly. Total lines 844.
- [x] UNPROVEN-MARKER GATE: grep over impl+RA+CK for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named. Hits: only "modelled"/"disclosed" in impl disclosures and RA rows. All are explicitly judged NON-BLOCKING in RA Disclosure judgements 1-6 with reasons (lookup seam 0x40a4c0, 0x40a130 publication, 0x4018e0 text holder, 0x41cb90 shift, 0x40cc00 entry-pointer, layout-only owners). No unexplained marker hit. GATE PASS.
- [x] Snapshot build/test (git archive snapshot A:\tmp\s2snap-w27, target A:\tmp\s2t-snap-w27)
- [x] Flips — done, post count 399

Flip list (25, from impl record):
extra_data (9): L258 0x0040a130, L507 0x0040e720, L335 0x0040b940, L291 0x0040ac80, L344 0x0040bad0, L353 0x0040bc00, L385 0x0040c510, L372 0x0040bf80, L411 0x0040cc00
flag_predicates (16): L18 0x004017f0, L290 0x0040ac70, L438 0x0040d2c0, L303 0x0040aec0, L305 0x0040af00, L54 0x00402260, L798 0x0041eb40, L161 0x00405d00, L252 0x00409fa0, L128 0x004049d0, L673 0x0041cb90, L143 0x004054a0, L193 0x00408b20, L206 0x00408e30, L27 0x004018e0, L678 0x0041cd30
Expected post-flip: 374 + 25 = 399.

## Log
- Started 2026-12-05 18:39 JST. Baseline + gate done.
- PC pre-check: HEAD 1cf82d9377606e58f4cd41c1ffe935b3d1d68157, branch port/s2-w27, clean tree, no cargo/rustc processes. Telemetry before: RAM free ~16.3 GB, GPU 49C, A: free 94,558,035,968 B (~88 GB), C: free 35,306,991,616 B (~32.9 GB) — both >=30 GB floors.
- Lock: no other lane lock for s2snap-w27 present; wrote A:\tmp\s2snap-w27.lock-S2-BATCH-GEN-S001-BESPOKE-1.
- Snapshot: git archive -o A:/tmp/s2snap-w27-bespoke1.tar 1cf82d9 (exit 0), extracted to A:\tmp\s2snap-w27 (exit 0), all extracted mtimes reset to now.
- Running: cargo check + cargo test -p fo3_gamebryo_core from snapshot, CARGO_BUILD_JOBS=3, target A:\tmp\s2t-snap-w27 — started ~18:42 JST.
- HEAD re-verified immediately before run: 1cf82d9377606e58f4cd41c1ffe935b3d1d68157, clean tree.
- RESULT: cargo check exit 0; cargo test exit 0 — **198 passed / 0 failed**. TRIPWIRE PASS (exact 198, not stale 175). All 23 new BESPOKE-1 test names present and ok in log (extra_data 9: base_differs_reports_type_byte_difference, has_entry_for_type_128_follows_lookup, clear_field_for_type_13_at_dword_1_only_touches_that_dword, word_for_type_36_defaults_to_one_and_reads_signed_word, byte_for_type_14_defaults_to_one, byte_for_type_80_defaults_to_zero, flag_bit_0_for_type_55_reads_lowest_bit_of_byte_4, clear_field_for_type_26_requires_a_match, set_float_for_type_84_writes_dword_2_and_returns_entry; flag_predicates 14: flag_byte_at_a_reads_only_bit_0, flag_byte_at_d_reads_bits_7_and_6, flag_byte_at_b_reads_bit_7, flag_byte_at_f_reads_bit_6, far_field_presence_is_nonzero_test, dword_at_c_differs_compares_the_dword, byte_swapped_dword_swaps_in_place, four_word_digest_swaps_every_word, flag_dword_at_58_combines_bits_25_and_26, word_flags_at_c_tests_bits_with_wrapped_index, timed_record_fields_resets_store_the_two_value_sets, unit_scale_triple_starts_at_zero_zero_one, text_holder_falls_back_to_empty_string, pending_flag_set_and_clear). Warnings seen are pre-existing manifest unused-dependency (slotmap/thiserror) + reserved_noops fn-pointer warning — none in the changed files.
- Telemetry after: RAM free ~16.0 GB, GPU 47C. (Run completed in ~12 s, so no separate mid-run sample; before/after captured.) Lock file removed after run.
- FLIPS DONE: exactly the 25 lines above flipped — only field 5 changed to 合格, all 8 fields and every other byte preserved (VA asserted per line pre- and post-flip). Post-flip ledger-S001 合格 count = **399** exactly (374 + 25). Per Improvement #13: only this flip list + this ledger's pre/post counts recorded, no cumulative totals.

## Verdict: PASS — tripwire exact, 25/25 rows flipped, 374 → 399.
