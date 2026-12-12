# S2-INT-26 — STATUS

Lane: S2-INT-26 (PC integration lane, OpenFallout3 STEP 2)
Task: merge ONE cap into int6 — w50 cap 34485c033aa88ecb636613ff712cb75e63253050 (port/s2-w50; flag_predicates.rs +838/-0 only).
Target: A:\Project\openfo3-int6, branch port/int-20261205, required HEAD 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 — STOP if different.
Expected merged flag_predicates.rs blob: a43e7ecb75e856e1a21952accab971e131c956ce (w50 cap blob). Base int6-side blob at base: 85ac1d48…
Expected merge: CLEAN (cap parent IS 2b5a302). If conflict or blob differs: STOP, restore int6 to 2b5a302 clean (merge --abort / reset per INT-13/INT-19), report, no improvised resolution.
Smoke: in int6 own tree/target on A:, CARGO_BUILD_JOBS=3, quoted set "VAR=value": workspace cargo check exit 0; cargo test -p fo3_gamebryo_core = 288 passed / 0 failed EXACTLY, proven by NAME-LIST diff: baseline 278 @2b5a302 + 10 RHB4-FP names = 288.
10 RHB4-FP test names (from S2-REHOME-BESPOKE-4-FP-STATUS.md):
- bit_word_at_c_tests_and_sets_bits_below_30
- keyed_slot_chain_search_and_flag_write
- state_value_at_c_uses_the_binary_table
- typed_item_array_sets_marker_only_on_matching_type
- linked_form_item_candidate_is_gated_by_table_flag_and_type_byte
- linked_form_chain_candidate_match_uses_identity_and_bit_22
- linked_form_chain_predicates_follow_holder_flags
- swappable_word_groups_swap_every_word
- dword_link_difference_covers_presence_and_values
- pair_chain_difference_covers_marker_values_and_length
CONTAINED: 5,104 -> 5,121 (17 rows enter). No ledger edits. No exe build. Local commits only, no push.
Disk: C: sampled 29.67 GB by previous lane (under 30 GB floor; disk-guard lane owns C: recovery — do NOT delete). If A: <30 GB, STOP.
Owner pre-authorization: git/builds/tests on project worktrees pre-authorized (2026-11-26 standing + 2026-12-04 23:33). Flagged project output: note and continue.

## Stage log
- [x] Stage 0: status written.
- [x] Stage 1: pre-merge checks PASS — int6 HEAD == 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5, branch port/int-20261205, porcelain empty; no cargo/rustc processes on PC; w50 cap 34485c0 parent == 2b5a302, diff flag_predicates.rs +838/-0 only, cap blob a43e7ecb75e856e1a21952accab971e131c956ce EXACT; int6 base blob 85ac1d484dd61dc10c57e8806da26db14f3da650 EXACT. Telemetry: A: 80.94 GB free, C: 29.66 GB free (C: under floor, disk-guard lane owns it, nothing deleted), RAM free 22.68/31.92 GB, GPU temp ~43C.
- [x] Stage 1b: baseline name-list captured pre-merge @2b5a302: exactly 278 names (scratch baseline-names.txt; raw log A:\Project\openfo3-re\staging\s2int26-baseline-list-raw.log); none of the 10 RHB4-FP names present.
- [x] Stage 2: merge CLEAN (recursive, --no-ff): merge commit **0865b66c5718b03d8a08e8b45982f57b573be767**; flag_predicates.rs +838/-0 only; tree clean after.
- [x] Stage 3: merged flag_predicates.rs blob == a43e7ecb75e856e1a21952accab971e131c956ce EXACT.
- [x] Stage 4: smoke PASS in int6 own tree/target (CARGO_BUILD_JOBS=3). Mid-smoke telemetry: A: 80.92 GB, C: 32.5 GB free, RAM free 22.88 GB, GPU ~43C, no cargo/rustc before smoke. Workspace cargo check exit 0 (log s2int26-check.log). cargo test -p fo3_gamebryo_core: **288 passed / 0 failed** exactly; name-list diff baseline(278) -> post(288) shows ONLY the 10 RHB4-FP additions (all flag_predicates::tests::*), zero removals/changes; all 10 individually "... ok" in test log (288 ok lines). Name-lists: scratch baseline-names.txt / post-names.txt; PC logs in A:\Project\openfo3-re\staging\s2int26-*.log.
- [x] Stage 5: final verification — int6 HEAD 0865b66c5718b03d8a08e8b45982f57b573be767, tree clean. Final disk: A: 79.78 GB, C: 32.49 GB free (both >= 30 GB at end; C: had been 29.66 at start, recovered by disk-guard lane; nothing deleted by this lane).

## VERDICT: PASS
- Merge CLEAN: w50 cap 34485c033aa88ecb636613ff712cb75e63253050 into int6 @2b5a302 -> merge commit **0865b66c5718b03d8a08e8b45982f57b573be767** (branch port/int-20261205).
- Merged flag_predicates.rs blob == a43e7ecb75e856e1a21952accab971e131c956ce EXACT. Only file changed: flag_predicates.rs +838/-0.
- Smoke: workspace check exit 0; fo3_gamebryo_core 288/0 name-list verified.
- CONTAINED: 5,104 -> **5,121** (17 RHB4-FP rows now in int6).
- No ledger edits. No exe build (EXE-21 lane follows). Local commit only, no push.
- Flags: none.
