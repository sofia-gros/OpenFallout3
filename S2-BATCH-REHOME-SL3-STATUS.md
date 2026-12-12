# S2-BATCH-REHOME-SL3 — Status: COMPLETE (record-only re-point PASS)

Lane: S2-BATCH-REHOME-SL3 — RECORD-ONLY re-point of 16 already-flipped GEN-S001-SL3 mutator rows. NO new flips, NO ledger edits, NO code changes, NO census change.
Date: 2026-12-05 JST.

## Ledger verification (step 1–2)
- All 16 rows verified 合格 in canonical ledger ~/workspace/openfallout3/audit/chunks/ledger-S001.tsv (field 5), file-line numbering, VA exact match vs IMPL record for every row.
- Baseline recount BEFORE run: 合格 = 334. Recount AFTER run: 合格 = 334. No verdicts changed.

## Snapshot build (step 3, Improvement #20)
- Source: `git archive --format=zip -o A:\tmp\s2snap-w39.zip` (FILE form) of commit 6a988820243c25fa34b0bcf3c3ec23203668e871 from A:\Project\openfo3-s2-w39 (live worktree untouched; concurrent REHOME-SL4-IMPL lane unaffected).
- Extracted to A:\tmp\s2snap-w39 (454 files); ALL extracted files' mtimes reset to now (stale-binary trap guard). Target dir A:\tmp\s2t-snap-w39. CARGO_BUILD_JOBS=3.
- Lane lock A:\tmp\s2snap-w39.lock-S2-BATCH-REHOME-SL3 written before extraction, REMOVED after run (verified lockExists=False).
- cargo check -p fo3_gamebryo_core: exit 0, Finished in 16.73s (1 manifest warning re slotmap unused_dependencies; none in extra_data.rs).
- cargo test -p fo3_gamebryo_core: **147 passed / 0 failed** (plus 0-test doctest suite ok).
- TRIPWIRE: EXACT PASS — total is 147 (not stale 139) AND log contains all 8 new sl3_rehome_tests, all ok:
  child_key_rows_are_not_claimed; container_pointer_set_or_remove; paired_pointer_set_or_remove; saved_pointer_set_remove_and_take; set_arms_store_bit_exact_for_every_rehomed_type; set_or_remove_creates_stores_and_removes; set_or_remove_tables_cover_every_row; set_or_remove_zero_keeps_entry_hidden_behind_flag_gate.

## Telemetry
- Pre: RAM used ~44.5% (free 17.7 / 31.9 GB), GPU 45°C, A: free 93 GB, C: free 33.2 GB.
- Mid: RAM used 45.3%. Post: RAM used 45.7%, GPU 46°C, A: free 92.6 GB, C: free 33.2 GB. All within limits (RAM ≤85%, drives ≥30 GB). No anomalies.

## RE-POINT STATEMENT (step 4)
The verification basis of the following 16 ledger-S001 rows is NOW the int6-lineage commit 6a98882 (worktree openfo3-s2-w39, real BsExtraData model), confirmed by snapshot test 147/0 at this lane:
- line 470, VA 0x0040ddf0 (t66)
- line 472, VA 0x0040ded0 (t66)
- line 474, VA 0x0040df30 (t61)
- line 476, VA 0x0040e010 (t61)
- line 528, VA 0x0040ff30 (t33)
- line 529, VA 0x0040fff0 (t34)
- line 553, VA 0x00411170 (t7)
- line 556, VA 0x00411340 (t129)
- line 557, VA 0x00411420 (t8)
- line 558, VA 0x00411500 (t89)
- line 567, VA 0x00411890 (t12)
- line 568, VA 0x00411950 (t20)
- line 569, VA 0x00411a50 (t20)
- line 583, VA 0x00412020 (t120)
- line 585, VA 0x00412110 (t121)
- line 589, VA 0x00412290 (t97)

The 6 STAY rows (ledger-S001 lines 617, 618, 619, 646, 647, 648 — types 56/58/82) REMAIN on the w27 basis @ b90c0b1 and are NOT part of this re-point.

NO verdicts changed: ledger-S001 field-5 合格 recount = 334 before and 334 after. No ledger edits were made by this lane; no code changes; local only, no pushes.

Flags: none. No tool output was flagged during this run.
