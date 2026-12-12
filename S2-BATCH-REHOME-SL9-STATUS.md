# S2-BATCH-REHOME-SL9 — Status: COMPLETE (re-point PASS)

Lane: S2-BATCH-REHOME-SL9 (PC batch, re-point only — NO new flips, NO ledger edits, NO code changes, NO pushes)
Date: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-batch-rehome-sl9/
Target commit: e463b0b9d1ccf3b9479db0b1fd41c4dce25f52c2 (w44, branch port/s2-w44, base int6 @ 92f62253ac3842da01b217673490b62d3c0b96d8)
Rows (2, ledger-S001 lines): 34 (0x00401bb0), 152 (0x00405930) — already 合格, basis to move w27 @ 0b315eb → int6 lineage @ e463b0b.
Tripwire: cargo test -p fo3_gamebryo_core in snapshot = 203 passed / 0 failed (189 int6 baseline + 14 tes_form), all 14 tes_form tests ok.
Expected ledger-S001 合格 before AND after: 399 (unchanged).

## Stage log
- [x] Stage 0: early status written.
- [x] Stage 1: ledger verification — L34 f1=0x00401bb0 f5=合格, L152 f1=0x00405930 f5=合格 (own awk read of audit/chunks/ledger-S001.tsv). Ledger-S001 合格 before run = 399.
- [x] UNPROVEN-MARKER GATE: grep over S2-REHOME-SL9-STATUS.md, S2-RA-REHOME-SL9-STATUS.md, S2-CK-REHOME-SL9-STATUS.md, S2-GEN-S001-SL9-FIX-STATUS.md, S2-RA-GEN-S001-SL9-FIX-STATUS.md for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named. Hits only inside D-FIX-2/3/4 (and descriptive "correctly modelled") — RA-FIX record explicitly judges D-FIX-1..5 NON-BLOCKING with reasons, and RA-REHOME-SL9 §5 confirms all preserved identically and NON-BLOCKING. No unexplained hit. GATE: PASS.
- [x] Stage 2: PC snapshot build/test — lock: no other lane lock present at first check; own lock A:\tmp\s2snap-w44.lock-S2-BATCH-REHOME-SL9 written before extraction, REMOVED at end (verified LOCK_REMOVED). w44 HEAD verified e463b0b9d1ccf3b9479db0b1fd41c4dce25f52c2, branch port/s2-w44, clean — re-verified immediately before the run. git archive -o A:\tmp\s2snap-w44.tar of e463b0b (FILE form): 15,370,240 bytes, SHA-256 BB715202018B75679138BA621066F9763D9F1C9464B891337D280ED5C2BC3B0A (== CK lane's recorded archive hash for this commit ✓). Extracted 456 files to A:\tmp\s2snap-w44 (455 int6 + tes_form.rs ✓), ALL mtimes reset to now. No other lane's cargo running before start (NO_CARGO). Telemetry: pre-run FreeRAM ~16.0 GB, GPU 47.75C, A: 88.04 GB, C: 32.76 GB; post-run FreeRAM ~15.1 GB, A: 87.58 GB, C: 32.76 GB (all ≥30 GB ✓).
  - cargo check -p fo3_gamebryo_core (snapshot A:\tmp\s2snap-w44, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w44, CARGO_BUILD_JOBS=3): Finished in 18.27s, 0 errors (only pre-existing manifest unused_dependencies warning, not in changed files). Log: A:\tmp\s2snap-w44-check.log on PC.
  - cargo test -p fo3_gamebryo_core: exit 0, **203 passed / 0 failed** — TRIPWIRE EXACT (189 int6 baseline + 14). All 14 tes_form tests present "... ok": magic_item_component_construction_zeroes; magic_item_form_construction; magic_item_form_construction_with_current_file; magic_item_object_construction; magic_item_object_construction_with_current_file; tes_form_base_construction_compiling_file_keeps_zero_id; tes_form_base_construction_counter_wraps_on_skip; tes_form_base_construction_counter_wraps_on_success; tes_form_base_construction_low_id_becomes_800; tes_form_base_construction_registers_file_list_entry; tes_form_base_construction_skips_used_ids; tes_form_base_construction_stores; tes_form_base_construction_with_current_file_allocates_id; tes_form_base_construction_zero_counter_becomes_800. Log: A:\tmp\s2snap-w44-test.log on PC.
- [x] Stage 3: re-point recorded below; final ledger recount = 399 ✓ (unchanged, no ledger edits).

## RE-POINT STATEMENT
The evidence basis of the following 2 ledger-S001 rows moves from w27 @ 0b315eb to the int6 lineage @ **e463b0b9d1ccf3b9479db0b1fd41c4dce25f52c2** (w44, branch port/s2-w44, base int6 @ 92f62253ac3842da01b217673490b62d3c0b96d8), confirmed by this lane's snapshot cargo check (Finished, 0 errors) + cargo test **203 passed / 0 failed** with all 14 tes_form tests ok, and the evidence chain S2-REHOME-SL9-ANALYSIS-STATUS.md + S2-REHOME-SL9-STATUS.md (impl) + S2-RA-REHOME-SL9-STATUS.md (PASS, identity proven, D-FIX-1…5 preserved identically NON-BLOCKING) + S2-CK-REHOME-SL9-STATUS.md (PASS, exit 0, 0 warnings in changed files, tes_form.rs blob ca418fb68aaaf72dc55855e0268eb0aef6a0d591 exact):
L34 0x00401bb0, L152 0x00405930.

NO verdicts changed: ledger-S001 field-5 合格 recount = 399 before and 399 after. No ledger edits, no code changes, no pushes by this lane.

## VERDICT
PASS — re-point recorded for both rows to int6 lineage @ e463b0b; tripwire exact (203/0, 14/14 tes_form tests ok); ledger-S001 合格 still 399.

Flags: none. No tool result was flagged. PC failures: 0.
