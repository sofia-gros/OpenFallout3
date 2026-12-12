# S2-BATCH-GEN-S001-BESPOKE-5 — STATUS (snapshot build/test + flips)

Lane: S2-BATCH-GEN-S001-BESPOKE-5 (PC batch lane, snapshot build/test + flips for 8 RA-PASS rows of BESPOKE-5)
Scope: snapshot of commit f63768e3739ee691222f06687017e0d4b77add51 on port/s2-w27; scoped check+test fo3_gamebryo_core in snapshot; flip ONLY 8 PASS rows in ledger-S001.tsv field 5 to 合格.
Baselines: coordinator S001 合格 = 478 at dispatch (verify pre-edit); expected post-flip = 486. Expected snapshot tests = 274 passed / 0 failed, 10 BESPOKE-5 new test names present.
PASS rows to flip: L590 0x00412360, L149 0x00405750, L59 0x00402350, L64 0x004027c0, L190 0x00407b10, L110 0x00404080, L843 0x0041ff20, L132 0x00404eb0.
FAIL rows NOT flipped: L312 0x0040b160, L88 0x00403360.
Target ledger: ~/workspace/openfallout3/audit/chunks/ledger-S001.tsv (field 5 only, preserve 8 fields/row)

## Stage log
- Started 2026-12-05 19:57 JST. Read impl/RA/CK status files.
- Stage: UNPROVEN-MARKER GATE — running.
- GATE: PASS. Hits: (a) NON-BLOCKING for L590 / FAIL-tied for L312; (b) modelled NON-BLOCKING (L64); (e) modelled NON-BLOCKING; (g) modelled NON-BLOCKING; "unmodelled" hit is exclusion spot-check 0x405790 (not a PASS row, exclusion sound); "spot-checked" hits are exclusion checks. No hit blocks a PASS row.
- Pre-edit ledger read: S001 合格 = 478 — MATCHES coordinator baseline 478.
- PC pre-telemetry: HEAD f63768e verified, branch port/s2-w27, clean tree. A: 87445209088 bytes free (~81 GB), C: 34602651648 bytes free (~32 GB) — both >=30 GB floor. GPU 43 C.
- 10 new test names (from RA diff): set_float_for_type_37_stores_only_when_present, field_for_type_113_defaults_to_zero, flag_byte_at_28_sets_and_clears_bit_0_by_value, effect_item_apply_kind_gates_on_holder_bits, effect_item_copy_from_source_gates_each_field, global_value_cells_return_cell_or_zero, serial_data_block_swaps_dwords_and_the_word, form_list_difference_covers_base_count_and_subset, effect_chain_total_adds_and_subtracts_gated_items, text_record_replace_only_when_different.
- Stage: snapshot build/test running on PC since 2026-12-05 ~20:00 JST (script run_snapshot.ps1 staged to A:\Project\openfo3-re\staging).
- Snapshot: git archive -o FILE form of f63768e from w27, extracted to A:\tmp\s2snap-w27, target A:\tmp\s2t-snap-w27, lock file A:\tmp\s2snap-w27.batch-bespoke5.lock written before extraction and removed on completion (verified Test-Path=False after run). All extracted files' mtimes reset to now in script. Commit re-verified in snapshot log: HEAD=f63768e3739ee691222f06687017e0d4b77add51. CARGO_BUILD_JOBS=2, cargo=C:\Users\metal\.cargo\bin\cargo.exe. First script attempt failed on PowerShell NativeCommandError (ErrorActionPreference=Stop + stderr) before cargo ran; fixed to Continue and re-ran green — noted, continued per pre-authorization.
- Snapshot result: cargo check -p fo3_gamebryo_core PASS; cargo test -p fo3_gamebryo_core = 274 passed / 0 failed (tripwire met, not 264). All 10 BESPOKE-5 new test names present in log (verified in converted UTF-8 log ~/workspace/openfallout3/step2-scratch-batch-bespoke5/snapshot-test-utf8.log): set_float_for_type_37_stores_only_when_present, field_for_type_113_defaults_to_zero, flag_byte_at_28_sets_and_clears_bit_0_by_value, effect_item_apply_kind_gates_on_holder_bits, effect_item_copy_from_source_gates_each_field, global_value_cells_return_cell_or_zero, serial_data_block_swaps_dwords_and_the_word, form_list_difference_covers_base_count_and_subset, effect_chain_total_adds_and_subtracts_gated_items, text_record_replace_only_when_different.
- Telemetry: pre A: 87445209088 B free, C: 34602651648 B free, GPU 43C; mid RAM free 23507580 KB (~22.4 GB), A: 87418265600 B, C: 34207539200 B; post RAM free 23337532 KB, A: 87414042624 B, C: 33645912064 B, GPU 43.19C — all above A:/C: 30 GB floors.
- FLIPS (only these 8, field 5 only, 8 fields preserved per row): L590 0x00412360, L149 0x00405750, L59 0x00402350, L64 0x004027c0, L190 0x00407b10, L110 0x00404080, L843 0x0041ff20, L132 0x00404eb0 -> 合格 in ~/workspace/openfallout3/audit/chunks/ledger-S001.tsv. L312 and L88 verified still 関数がない未実装 (not flipped).
- S001 counts (this lane only): pre-edit 478, post-flip 486.
- DONE.
