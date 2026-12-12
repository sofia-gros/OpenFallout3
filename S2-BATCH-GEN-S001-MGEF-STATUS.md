# S2-BATCH-GEN-S001-MGEF — PC batch lane (snapshot build/test + ledger flips)
Started: 2026-12-05 19:28 JST
Scope: MGEF slice of ledger-S001 — 4 rows currently 関数はあるが中身が違う
Impl commit: 5d566089f8aa947ce02fd4c407c15c6ed5436088 on port/s2-w45 (A:\Project\openfo3-s2-w45, base int6 @ b88070e)
RA: 4/4 PASS, D1-D5 NON-BLOCKING. CK: PASS exit 0.
Flip set (4):
- L48 VA 0x00402070
- L60 VA 0x004023b0
- L107 VA 0x00403a20
- L129 VA 0x004049f0
Baseline + sequence (Improvement #18): coordinator-measured S001 = 449 合格. Wait until pre-edit count is exactly 449 or 473; if 473 attribute +24 to BATCH-GEN-S001-BESPOKE-4 (disjoint). Any other value -> STOP.
Sequence: status -> unproven-marker gate -> baseline poll -> snapshot build/test on PC (never live worktree, git archive file form, mtimes reset, lane lock) -> HEAD stability -> flips (+4 only) -> record.
Progress: status written, reading chain records.
Gate: RA marker grep hits only 'disclosed' in L48/L129/D2 contexts — all judged NON-BLOCKING (D1-D5 + 2 minor observations). PASS.
Rows verified: L48 0x00402070, L60 0x004023b0, L107 0x00403a20, L129 0x004049f0 — all 8 fields, field5=関数はあるが中身が違う.
Baseline: pre-edit S001 合格 = 473 (= 449 coordinator + 24 from BATCH-GEN-S001-BESPOKE-4, disjoint rows, already landed).
Progress: starting PC snapshot build.
Progress: snapshot extracted, mtimes reset, starting cargo check+test Sat Dec  5 10:29:16 UTC 2026

## RESULT — COMPLETE
- UNPROVEN-MARKER GATE: PASS. Hits were 'disclosed' only, in D1/D2 contexts; RA judged D1-D5 + 2 minor observations all NON-BLOCKING with binary evidence.
- Baseline: pre-edit S001 合格 = 473 (coordinator 449 + 24 from BATCH-GEN-S001-BESPOKE-4, disjoint rows, already landed before this lane's edit).
- Note: ledger's actual verdict string is 関数あるが中身が違う (no は); the 4 flip rows were the only 4 rows in the ledger with that verdict. Verified by codepoints before editing.
- Telemetry: RAM free 16710 MB, A: free 83.6 GB, C: free 32.8 GB (both >=30 GB floors), GPU temp ~47 C.
- Snapshot: w45 HEAD verified 5d566089f8aa947ce02fd4c407c15c6ed5436088 + clean tree before AND after run. Lane lock A:\tmp\s2snap-w45.lock-mgef created, removed on completion. git archive -o file form -> A:\tmp\s2snap-w45, target A:\tmp\s2t-snap-w45, all extracted mtimes reset to now. CARGO_BUILD_JOBS=3.
- cargo check -p fo3_esm: exit 0 (only 2 baseline warnings in untouched files).
- cargo test -p fo3_esm: exit 0, **374 passed / 0 failed** (lib 337 + env 9 + navm_walk 1 + real_character 6 + real_effects 8 + real_environment 5 + real_esm 6 + real_navm 2 + doc 0). All 9 new MGEF tests present in log: layer_ignores_hostile_and_detrimental_bits, load_time_actor_value_override_applies, hostile_condition_count_counts_conditions_of_hostile_items, reports_failed_efit_and_orphan_condition, archetype_override_table_matches_measured_bits, counter_effect_count_follows_subrecord_order, from_record_rejects_non_mgef_header, load_clears_the_load_cleared_flag_bit, short_data_keeps_load_preset.
- FLIPS (field 5 only, 関数あるが中身が違う -> 合格, all 8 fields preserved, diff vs pre-edit copy = exactly these 4 lines):
  - L48 0x00402070
  - L60 0x004023b0
  - L107 0x00403a20
  - L129 0x004049f0
- S001 合格: 473 -> 477 (+4 exactly).
