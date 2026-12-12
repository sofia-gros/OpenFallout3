# S2-INT-27 — STATUS

Lane: S2-INT-27 (PC integration lane, OpenFallout3 STEP 2)
Task: merge THREE verified re-home caps into int6, in order 1,2,3, with local merge commits; run integration smoke; record contained total. NO ledger edits. Local commits only, no push.
Target: A:\Project\openfo3-int6, branch port/int-20261205, required HEAD 0865b66c5718b03d8a08e8b45982f57b573be767 — STOP if different or tree not clean.
Merge set:
1. w56 cap 9be18615a7103f02d79567ff987f26c068c95611 (REHOME-BESPOKE-4-XD, 5 rows; parent = int6 0865b66, direct child)
2. w54 cap 2dd77e6a070cf041de74f89da0e50ab5210eedd3 (REHOME-BESPOKE-5-XD, 1 row; base int6 @ 2b5a302 lineage)
3. w55 cap 9229aabdf0cedb6bbc75ec849c55062c2711b46c (REHOME-BESPOKE-5-FP, 7 rows; parent int6 @ 0865b66)
On ANY conflict or smoke mismatch: STOP, restore int6 clean, report verbatim; no improvised resolutions (INT-13 / INT-19 precedents).
Smoke: cargo test -p fo3_gamebryo_core on PC from int6 own tree, CARGO_BUILD_JOBS=2, private target dir on A:, windowless; telemetry before + mid; disk floors >=30 GB.
EXPECTED: baseline 288/0 (INT-26: 278 + RHB4-FP 10, already in 288) + RHB4-XD 5 + RHB5-XD 1 + RHB5-FP 7 = 301 passed / 0 failed, verified by NAME LIST.
Expected new test names (13):
RHB4-XD (extra_data::rehome_bespoke4_xd_tests):
- state_outputs_for_type_30_default_then_follow_entry_state
- set_byte_for_type_14_stores_creates_and_removes
- add_bits_to_byte_for_type_14_ors_with_default_one
- clear_bits_from_byte_for_type_14_ands_with_default_one
- set_dword_at_1_for_type_14_stores_creates_and_removes
RHB5-XD (extra_data::rehome_bespoke_xd_tests):
- field_for_type_113_defaults_to_zero
RHB5-FP (flag_predicates):
- flag_byte_at_28_sets_and_clears_bit_0_by_value
- effect_item_apply_kind_gates_on_holder_bits
- effect_item_copy_from_source_gates_each_field
- global_value_cells_return_cell_or_zero
- serial_data_block_swaps_dwords_and_the_word
- form_list_difference_covers_base_count_and_subset
- text_record_replace_only_when_different
CONTAINED: 5,121 + 13 = 5,134 expected.
Owner pre-authorization: git/builds/tests on project worktrees pre-authorized (2026-11-26 standing + 2026-12-04 23:33). Flagged project output: note and continue.

## Stage log
- [x] Stage 0: status written. Source records read: INT-26 (288/0 @0865b66, contained 5,121), BATCH/IMPL records for RHB4-XD (293 snapshot, 5 names), RHB5-XD (279 snapshot, 1 name), RHB5-FP (295 snapshot, 7 names).
- [x] Stage 1: pre-merge PASS — int6 HEAD == 0865b66c5718b03d8a08e8b45982f57b573be767, branch port/int-20261205, porcelain 0. Telemetry before: RAM free 22.47 GB, A: 70.46 GB, C: 32.49 GB (both >= 30 GB), GPU 44C / 1111 MiB, no cargo/rustc running. Caps fetched read-only from sibling worktrees (w56/w54/w55): cap1 FETCH_HEAD == 9be18615, parent == 0865b66, merge-base == 0865b66, diff extra_data.rs +274/-0 only, blob 6e665e530f832aa71e8259a5c417df95a411ca8b (matches CK record); cap2 FETCH_HEAD == 2dd77e6a, parent == 2b5a302, merge-base == 2b5a302, diff extra_data.rs +16/-0 only, blob 08d5d9f13fbfd7c368ede17992cb88d884e01208 (matches CK record); cap3 FETCH_HEAD == 9229aabd, parent == 0865b66, merge-base == 0865b66, diff flag_predicates.rs +546/-0 only, blob e59da1f4763209b1a22aeef619da0d4bb0a7daa5 (matches CK record). Base blobs: extra_data f22c1d9ecc9502aaf8d6de92c715e4be4dfa0ecf, flag_predicates a43e7ecb75e856e1a21952accab971e131c956ce. Baseline name list captured pre-merge (CARGO_TARGET_DIR=A:\tmp\s2t-int27, jobs=2): exactly 288 names, byte-identical set to INT-26 post-names.txt; none of the 13 expected names present. Scratch: baseline-names.txt.
- [x] Stage 2: merges ALL CLEAN (recursive, --no-ff, zero conflicts):
  - Merge 1 (w56 RHB4-XD 9be1861): merge commit **10f1f64ce59267d76e12f0ed35898cd3fc0e30fa**; extra_data.rs +274/-0 only; merged extra_data blob == 6e665e530f832aa71e8259a5c417df95a411ca8b (cap blob) EXACT; flag_predicates blob unchanged a43e7ecb; tree clean.
  - Merge 2 (w54 RHB5-XD 2dd77e6): merge commit **2277344bec0255cb4afcd3a3b48c807eee6b9709**; auto-merged extra_data.rs +16/-0 only (exactly the cap diff, no conflict markers, no extra hunks); combined extra_data blob e3b1008551694604a74c2f63d53e2fd75bd1e881 (merge1+merge2 combination, expected — neither cap blob alone); flag_predicates unchanged; tree clean.
  - Merge 3 (w55 RHB5-FP 9229aab): merge commit **596de0d89f29dab5e70cea00e20720d54828e5b4** (= new int6 HEAD); flag_predicates.rs +546/-0 only; merged flag_predicates blob == e59da1f4763209b1a22aeef619da0d4bb0a7daa5 (cap blob) EXACT; extra_data blob unchanged e3b10085; tree clean.
- [x] Stage 3: smoke PASS in int6 own tree (CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=A:\tmp\s2t-int27, private target on A:). Telemetry before: RAM free 22.47 GB, A: 70.46 GB, C: 32.49 GB, GPU 44C. Mid: RAM free 19.96 GB, A: 67.98 GB, C: 32.48 GB, GPU 44C, cargo/rustc active. Workspace cargo check exit 0 (log A:\Project\openfo3-re\staging\s2int27-check.log). cargo test -p fo3_gamebryo_core: TEST_EXIT=0, **301 passed / 0 failed** exactly. NAME-LIST VERIFIED (scratch baseline-names.txt 288 / post-names.txt 301): delta = exactly the 13 expected names, zero removals — extra_data::rehome_bespoke4_xd_tests::{state_outputs_for_type_30_default_then_follow_entry_state, set_byte_for_type_14_stores_creates_and_removes, add_bits_to_byte_for_type_14_ors_with_default_one, clear_bits_from_byte_for_type_14_ands_with_default_one, set_dword_at_1_for_type_14_stores_creates_and_removes}, extra_data::rehome_bespoke_xd_tests::field_for_type_113_defaults_to_zero, flag_predicates::tests::{flag_byte_at_28_sets_and_clears_bit_0_by_value, effect_item_apply_kind_gates_on_holder_bits, effect_item_copy_from_source_gates_each_field, global_value_cells_return_cell_or_zero, serial_data_block_swaps_dwords_and_the_word, form_list_difference_covers_base_count_and_subset, text_record_replace_only_when_different}; all 13 individually "... ok" in the test log (301 ok lines total). PC logs: A:\Project\openfo3-re\staging\s2int27-test.log / s2int27-post-list-raw.log; local copies in scratch.
- [x] Stage 4: final verification — int6 HEAD 596de0d89f29dab5e70cea00e20720d54828e5b4, branch port/int-20261205, tree clean (porcelain 0). Final telemetry: RAM free 20.31 GB, A: 67.68 GB, C: 32.48 GB (both >= 30 GB floors), GPU 44C.

## VERDICT: PASS
- All three merges CLEAN, in order 1,2,3, local merge commits only, no push:
  - Merge 1 (RHB4-XD, w56 9be18615): 10f1f64ce59267d76e12f0ed35898cd3fc0e30fa — extra_data.rs +274/-0, merged blob == cap blob 6e665e530f832aa71e8259a5c417df95a411ca8b EXACT.
  - Merge 2 (RHB5-XD, w54 2dd77e6a): 2277344bec0255cb4afcd3a3b48c807eee6b9709 — extra_data.rs +16/-0 auto-merged, no conflict; combined blob e3b1008551694604a74c2f63d53e2fd75bd1e881.
  - Merge 3 (RHB5-FP, w55 9229aabd): 596de0d89f29dab5e70cea00e20720d54828e5b4 (= final int6 HEAD) — flag_predicates.rs +546/-0, merged blob == cap blob e59da1f4763209b1a22aeef619da0d4bb0a7daa5 EXACT.
- Smoke: workspace check exit 0; fo3_gamebryo_core **301 passed / 0 failed**, name-list verified (288 baseline + exactly the 13 expected additions, 0 removals).
- CONTAINED: 5,121 + 13 = **5,134**.
- No ledger edits. No exe build. Local commits only, no push.
- Flags: none. No tool result was flagged in this lane.
