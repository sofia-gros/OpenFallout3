# S2-BATCH-REHOME-SL5 STATUS
Lane: S2-BATCH-REHOME-SL5 (PC batch, record-only re-point, NO flips, NO ledger edits, NO code changes)
Started: 2026-12-05 18:14 JST dispatch
Target commit: 84f17a28bc632e82e5ef876115087e5de18e663d (w40, branch port/s2-w40, base int6 @ ba5800b)
Rows: 7 ledger-S001 rows already 合格 (flipped by BATCH-GEN-S001-SL5 on w27 basis @ 78f77cd)
Scratch: ~/workspace/openfallout3/step2-scratch-batch-rehome-sl5/
Snapshot: A:\tmp\s2snap-w40, target A:\tmp\s2t-snap-w40, lock A:\tmp\s2snap-w40.lock-S2-BATCH-REHOME-SL5

## Stage 1 - Ledger verification (DONE)
- Ledger: ~/workspace/openfallout3/audit/chunks/ledger-S001.tsv
- Baseline 合格 count (field 5 / index 4) BEFORE run: 372 (recounted from raw ledger: 合格 372, 関数がない未実装 388, 現代化層 79, 関数あるが中身が違う 4, +1 header)
- All 7 rows verified: line + VA (field 1) match task, verdict = 合格 for every row:
  L804 0x0041ed40 t29, L811 0x0041f030 t53, L813 0x0041f120 t27, L830 0x0041f8f0 t94, L834 0x0041fa20 t115, L825 0x0041f6c0 t120, L826 0x0041f740 t121
- No row non-合格 -> proceed (this batch never flips)

## Evidence chain (on record, confirmed)
- REHOME-SL5-IMPL @ 84f17a2: extra_data.rs +205/-0, 7 ctors + sl5_rehome_tests (S2-REHOME-SL5-STATUS.md)
- RA-REHOME-SL5: PASS 7/7, incl. fresh D-SL5-1 RE-JUDGEMENT PASS for types 29/27/115 in empty-Vec form; D-SL5-2 preserved identically
- CK-REHOME-SL5: PASS (blob 01cf59b8 exact, check exit 0, 0 warnings in extra_data.rs)

## UNPROVEN-MARKER GATE (DONE)
Grep over analysis + impl + RA + CK records for: unproven / modelled / modeled / disclosed / not element-proven / spot-check only / recorded-not-claimed / residual risk / could not be isolated / not isolated / risk named
- Hits: analysis S2-REHOME-SL5-ANALYSIS-STATUS.md lines 51-52,54,100 use "modelled"/"disclosed" for D-SL5-1 (types 53/94 preserved identically; types 29/27/115 changed in representation, flagged for fresh RA re-judgement); RA S2-RA-REHOME-SL5-STATUS.md line 77 "Weakness (named, non-blocking, inherent to D-SL5-1)".
- Reading: GATE PASS / NON-BLOCKING. The D-SL5-1 item was freshly re-judged PASS by RA-REHOME-SL5 for 29/27/115 (not a non-blocking inheritance), preserved identically for 53/94, and the RA test weakness is explicitly judged NON-BLOCKING with reasons. No other marker hits. Per standing adjudications 2026-12-05 13:23/13:59, explicitly NON-BLOCKING items do not block.

## Stage 2 - Snapshot build (RUNNING)
- Telemetry PRE: FreeRAM 17.1 GB, A free 90.8 GB, C free 32.9 GB (all >=30 GB floor)
- Lock check: no s2snap-w40.lock* / other *.lock* present -> wrote A:\tmp\s2snap-w40.lock-S2-BATCH-REHOME-SL5
- PC worktree A:\Project\openfo3-s2-w40 HEAD = 84f17a28bc632e82e5ef876115087e5de18e663d, status clean
- git archive -o A:/tmp/s2snap-w40.zip 84f17a2 (FILE form) exit 0, 7,692,464 bytes; extracted 454 files to A:\tmp\s2snap-w40; ALL mtimes reset to now; extra_data.rs present
- Process check before cargo: no cargo/rustc running against snapshot (Get-Process cargo,rustc returned none)
- cargo check + test RUNNING (CARGO_BUILD_JOBS=3, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w40)

## Stage 3 - Snapshot build results (DONE)
- Telemetry MID: FreeRAM 17.1 GB, A free 90.7 GB, C free 32.9 GB. POST: FreeRAM 17.0 GB, A free 90.4 GB, C free 32.9 GB. All >=30 GB floor, no anomalies.
- cargo check -p fo3_gamebryo_core: exit 0 (Finished 13.04s; log A:\tmp\s2-batch-sl5-check.log on PC; only pre-existing manifest warning in tail)
- cargo test -p fo3_gamebryo_core: exit 0, **174 passed / 0 failed** (+ 0-test suite ok) (log A:\tmp\s2-batch-sl5-test.log on PC)
- TRIPWIRE: EXACT PASS - 174 passed / 0 failed (169 post-INT-21 baseline + 5) AND all 5 sl5_rehome_tests present "... ok", 0 FAILED lines:
  every_container_ctor_builds_empty_head_entry; every_member_ctor_builds_single_dword_entry; member_alloc_list_entries_hold_no_pointer_dword; member_and_container_ctor_tables_cover_every_row; member_ctor_names_are_keyed_by_decimal_type_byte
- Lane lock A:\tmp\s2snap-w40.lock-S2-BATCH-REHOME-SL5 REMOVED after run (verified LOCK_EXISTS_AFTER=False)

## RE-POINT STATEMENT (step 6)
The verification/evidence basis of the following 7 ledger-S001 rows is NOW the int6 lineage @ **84f17a28bc632e82e5ef876115087e5de18e663d** (w40, branch port/s2-w40, base int6 @ ba5800b), confirmed by snapshot test 174/0 at this lane. It moves FROM the w27 basis @ 78f77cd (BATCH-GEN-S001-SL5 flip basis):
- L804 0x0041ed40 t29
- L811 0x0041f030 t53
- L813 0x0041f120 t27
- L830 0x0041f8f0 t94
- L834 0x0041fa20 t115
- L825 0x0041f6c0 t120
- L826 0x0041f740 t121

NO verdicts changed BY THIS LANE: no ledger edits, no code changes, local only, no pushes.
Ledger-S001 合格 recount at end: **372** (unchanged, verified from raw ledger; all 7 rows re-verified 合格 post-run).

Flags: none. No tool output was flagged during this run.
## Verdict: PASS - record-only re-point complete, 7/7 rows re-pointed to int6 lineage @ 84f17a2, tripwire exact.
