# S2-BATCH-REHOME-BESPOKE-5-FP — STATUS (PC re-point batch lane)

Lane: S2-BATCH-REHOME-BESPOKE-5-FP (snapshot verify + basis-move record; NO ledger edits, NO code changes)
Slice commit: 9229aabdf0cedb6bbc75ec849c55062c2711b46c on branch port/s2-w55 (worktree A:\Project\openfo3-s2-w55), parent int6 @ 0865b66c5718b03d8a08e8b45982f57b573be767
Evidence on record: RA-REHOME-BESPOKE-5-FP 7 PASS / 0 FAIL; CK-REHOME-BESPOKE-5-FP PASS.
Rows (ledger-S001): L149 0x00405750, L59 0x00402350, L64 0x004027c0, L190 0x00407b10, L110 0x00404080, L843 0x0041ff20, L132 0x00404eb0 — basis move w27 lineage -> int6 lineage @ 9229aab (record only; coordinator updates total 427 -> 434).

## Stage log
- [x] Stage 0: status file written (this file).
- [x] Stage 1: UNPROVEN-MARKER GATE: PASS / NON-BLOCKING. Grep hits only in the RA disclosures section: (b) L64 String-clone model, (c) L132 whole-String compare, (d) L843 absent-other UB-class (owner 2026-12-05 ruling), (e) EffectHolder by value, (f) RecordTypeTable Vec index, (g) L190 held [i32; 6] — all explicitly judged NON-BLOCKING with reasons in the RA record; no unproven/spot-check/residual-risk/not-isolated marker attaches to any of the 7 rows.
- [x] Stage 2: ledger-S001 field-5 check: all 7 lines in audit/chunks/ledger-S001.tsv stand at field 5 = 合格 (L149 0x00405750, L59 0x00402350, L64 0x004027c0, L190 0x00407b10, L110 0x00404080, L843 0x0041ff20, L132 0x00404eb0 — VAs match brief). No ledger edits.
- Slice test names (from impl record S2-REHOME-BESPOKE-5-FP-STATUS.md): flag_byte_at_28_sets_and_clears_bit_0_by_value; effect_item_apply_kind_gates_on_holder_bits; effect_item_copy_from_source_gates_each_field; global_value_cells_return_cell_or_zero; serial_data_block_swaps_dwords_and_the_word; form_list_difference_covers_base_count_and_subset; text_record_replace_only_when_different.
- [x] Stage 3: PC snapshot: W55_HEAD=9229aabdf0cedb6bbc75ec849c55062c2711b46c verified; archive -o FILE form OK; extracted to A:\tmp\s2snap-w55 (456 files), mtimes reset to now; lock A:\tmp\s2snap-w55.lock held during run, removed on completion. Telemetry BEFORE: RAM free 21.64 GB, A: 73.71 GB free, C: 32.49 GB free (both >= 30 GB floor), GPU 44 C / 1117 MiB used. MID: RAM free 21.63 GB, A: 72.92 GB, C: 32.49 GB, GPU 44 C. AFTER: RAM free 21.73 GB, A: 72.92 GB, C: 32.49 GB, GPU 44 C.
- [x] Stage 4: TRIPWIRE MET: cargo test -p fo3_gamebryo_core (CARGO_BUILD_JOBS=2, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w55), CARGO_EXIT=0 — **295 passed / 0 failed** exactly (log A:\tmp\s2snap-w55-test.log on PC). All 7 slice test names FOUND-OK in log: flag_byte_at_28_sets_and_clears_bit_0_by_value; effect_item_apply_kind_gates_on_holder_bits; effect_item_copy_from_source_gates_each_field; global_value_cells_return_cell_or_zero; serial_data_block_swaps_dwords_and_the_word; form_list_difference_covers_base_count_and_subset; text_record_replace_only_when_different.
- [x] Stage 5: basis-move record below.

## RESULT: PASS

## Basis-move statement
The verification basis for the 7 ledger-S001 rows L149 0x00405750, L59 0x00402350, L64 0x004027c0, L190 0x00407b10, L110 0x00404080, L843 0x0041ff20, L132 0x00404eb0 moves from the w27 lineage to the int6 lineage @ commit 9229aabdf0cedb6bbc75ec849c55062c2711b46c (branch port/s2-w55, parent int6 @ 0865b66c5718b03d8a08e8b45982f57b573be767): RA-REHOME-BESPOKE-5-FP 7 PASS / 0 FAIL (blob e59da1f4763209b1a22aeef619da0d4bb0a7daa5), CK-REHOME-BESPOKE-5-FP PASS, unproven-marker gate NON-BLOCKING (disclosures (b)-(g) all RA-judged non-blocking), all 7 ledger lines verified at field 5 = 合格 pre-move, and this lane's snapshot run = 295 passed / 0 failed with all 7 slice test names present. NO ledger edits made by this lane; coordinator updates the re-pointed total (427 -> 434) from this report.
Flags: none. No tool result was flagged in this lane.
