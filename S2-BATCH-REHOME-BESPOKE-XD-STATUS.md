# S2-BATCH-REHOME-BESPOKE-XD — STATUS

Lane: S2-BATCH-REHOME-BESPOKE-XD (PC batch: snapshot build/test + evidence re-point for REHOME-BESPOKE-XD; NO ledger flips, NO code changes)
Commit under test: 27d8d6f04108bef0e47255bbbdf7ed5276b253ec on port/s2-w46 in A:\Project\openfo3-s2-w46 (base int6 @ b88070e; extra_data.rs blob 5f5065583aa6aa578884607204387d3365ba8ed6)
Snapshot: A:\tmp\s2snap-w46, target A:\tmp\s2t-snap-w46, lock A:\tmp\s2snap-w46.lock-S2-BATCH-REHOME-BESPOKE-XD
Tripwire: cargo test -p fo3_gamebryo_core = **226 passed / 0 failed** (213 int6 baseline + 13) AND all 13 BESPOKE-XD test names present and ok. 213 total = stale-binary signature → do NOT record re-point.

## Rows (13 extra_data BESPOKE)
L258 0x0040a130, L507 0x0040e720, L335 0x0040b940, L291 0x0040ac80, L344 0x0040bad0, L385 0x0040c510, L337 0x0040b970, L386 0x0040c530, L482 0x0040e260, L372 0x0040bf80, L411 0x0040cc00, L393 0x0040c6b0, L304 0x0040aed0.
Ledger verification (2026-12-05 19:08 JST): all 13 rows field 5 = 合格, field-1 VA matches. Ledger-S001 合格 baseline recount = **424**. NO ledger edits by this lane.

## UNPROVEN-MARKER GATE — PASS
Grep over S2-REHOME-BESPOKE-XD / S2-RA-REHOME-BESPOKE-XD / S2-CK-REHOME-BESPOKE-XD / S2-GEN-S001-BESPOKE-1/2 / S2-RA-GEN-S001-BESPOKE-1/2 STATUS files: hits are only (a) the impl lane's "no new modelled item beyond analysis" disclosure — judged NON-BLOCKING in RA-REHOME §6.1 with reasons; (b) GEN BESPOKE-1/2 "modelled" disclosure sentences — every one explicitly judged NON-BLOCKING with reasons in RA-GEN-S001-BESPOKE-1 §6 and RA-GEN-S001-BESPOKE-2 (its own gate line: "every one judged NON-BLOCKING explicitly above with reasons. No unjudged marker remains"); (c) RA-REHOME gate line confirming the same. No unexplained hit. Gate PASS.

## Stage log
- 19:08 JST: early status written; ledger baseline 424; rows verified; gate PASS. Starting PC pre-flight (telemetry, process check, w46 HEAD verify, lock).
- 19:10 JST: pre-flight PASS — telemetry: RAM free 15.98 GB, GPU 48C, A: free 86.25 GB, C: free 32.76 GB (both >= 30 GB floor). w46 HEAD = 27d8d6f04108bef0e47255bbbdf7ed5276b253ec, branch port/s2-w46, tree clean. No s2snap-w46 lock present. One other cargo (PID 29772, fo3_esm, different crate/target) — non-conflicting with private target A:\tmp\s2t-snap-w46.
- 19:11 JST: RUNNING — snapshot archive/extract + cargo check + cargo test via A:\Project\openfo3-re\staging\run-xd.ps1, started 19:11 JST.
- Snapshot: lock A:\tmp\s2snap-w46.lock-S2-BATCH-REHOME-BESPOKE-XD written (no other lane's lock present); `git archive -o A:\tmp\w46snap-xd.zip 27d8d6f` exit 0 (7,709,703 bytes); extracted to A:\tmp\s2snap-w46; ALL extracted files' mtimes reset to now. Extracted extra_data.rs blob = **5f5065583aa6aa578884607204387d3365ba8ed6** — exact match. w46 HEAD re-verified = 27d8d6f04108bef0e47255bbbdf7ed5276b253ec, porcelain empty, immediately before the run.
- cargo check -p fo3_gamebryo_core: exit 0 (19.15 s; sole warning is the pre-existing manifest unused-dependency lint on slotmap — not in the changed file; CK verified 0 warnings in extra_data.rs).
- Mid-run telemetry: RAM free 15.84 GB, GPU 48 C.
- cargo test -p fo3_gamebryo_core (CARGO_BUILD_JOBS=3, target A:\tmp\s2t-snap-w46): **226 passed / 0 failed**, TEST EXIT 0 — TRIPWIRE EXACT (213 int6 baseline + 13; not the 213 stale-binary signature). All 13 BESPOKE-XD test names verified present and ok in A:\tmp\s2snap-w46-testlog-xd.txt: base_differs_reports_type_byte_difference, has_entry_for_type_128_follows_lookup, clear_field_for_type_13_at_dword_1_only_touches_that_dword, word_for_type_36_defaults_to_one_and_reads_signed_word, byte_for_type_14_defaults_to_one, flag_bit_0_for_type_55_reads_lowest_bit_of_byte_4, clear_field_for_type_26_requires_a_match, set_float_for_type_84_writes_dword_2_and_returns_entry, remove_type_23_if_enabled_else_type_22_picks_by_flag, is_worn_reads_the_presence_bitmap, set_bit_0_for_type_55_touches_only_the_lowest_bit, byte_for_type_74_defaults_to_ff, field_address_for_type_58_points_at_payload_dword_0 (13/13 ok).
- Lock removed at end of run. No tool result was flagged.

## RE-POINT RECORD (tripwire-exact PASS)
The evidence basis for the 13 extra_data BESPOKE rows (L258 0x0040a130, L507 0x0040e720, L335 0x0040b940, L291 0x0040ac80, L344 0x0040bad0, L385 0x0040c510, L337 0x0040b970, L386 0x0040c530, L482 0x0040e260, L372 0x0040bf80, L411 0x0040cc00, L393 0x0040c6b0, L304 0x0040aed0) moves from w27 @ 1cf82d9/003a1bc to the **int6 lineage @ 27d8d6f04108bef0e47255bbbdf7ed5276b253ec** (w46, branch port/s2-w46, base int6 @ b88070eb91759a9927490ba3914f0c487952ea3a).
Full chain: analysis S2-REHOME-BESPOKE-ANALYSIS-STATUS.md → impl S2-REHOME-BESPOKE-XD-STATUS.md (commit 27d8d6f, extra_data.rs +320/−1, blob 5f5065583aa6aa578884607204387d3365ba8ed6) → RA S2-RA-REHOME-BESPOKE-XD-STATUS.md PASS 13/13 → CK S2-CK-REHOME-BESPOKE-XD-STATUS.md PASS (exit 0, blob exact) → this batch: snapshot (git archive of 27d8d6f, mtimes reset, blob re-verified) cargo check exit 0 + cargo test **226 passed / 0 failed** with all 13 BESPOKE-XD tests ok.
NO ledger edits, NO code changes by this lane.

## Final ledger recount
Initial recount: 424 合格. Final recount: **448 合格**. Delta +24 is entirely the concurrent S2-BATCH-GEN-S001-BESPOKE-3 batch's own 24 PASS-row flips (its status file records pre-edit 424 → post-flip 448, flip VAs all disjoint from the 13 XD rows). The 13 XD rows were re-verified after the run: all still field 5 = 合格, unchanged. This re-point changed the count by 0, as required.

## Verdict
PASS — re-point recorded. Batch complete 2026-12-05 ~19:17 JST.
