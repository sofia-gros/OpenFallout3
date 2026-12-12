# S2-BATCH-REHOME-SL4 STATUS
Lane: S2-BATCH-REHOME-SL4 (record-only re-point, NO flips)
Started: 2026-12-05 18:00 JST dispatch
Stage: INIT - verifying ledger rows + baseline count
Target commit: 884193f60d1818e30f46f3c43f220830fe2e00bb (w39, stacked on SL3 cap 6a98882)
Rows: 15 GEN-S001-SL4 cast-compare rows

## Stage 1 - Ledger verification (DONE)
- Baseline ledger-S001 合格 count observed BEFORE run: 334 (not 342; concurrent SL6 had not landed at read time)
- All 15 rows verified: file line + VA match IMPL record exactly, field5 verdict = 合格 for every row:
  217 0x004091f0, 219 0x00409260, 221 0x004092d0, 223 0x00409340, 227 0x00409440,
  690 0x0041d050, 707 0x0041d430, 723 0x0041d7b0, 725 0x0041d820,
  762 0x0041e140, 764 0x0041e1a0, 766 0x0041e200,
  674 0x0041cbb0, 727 0x0041d8c0, 790 0x0041e8d0
- No row non-合格 -> proceed (this batch never flips)
- IMPL/RA/CK evidence on record confirmed (RA PASS 15/15, CK PASS at 884193f)

## Stage 2 - Snapshot build (STARTING)
- Building git archive snapshot of 884193f on PC, dir A:\tmp\s2snap-w39, target A:\tmp\s2t-snap-w39
- Telemetry PRE: RAM used 44.9% (free 17.6 GB), A: free 92.5 GB, C: free 33.2 GB - within limits
- Lock check: no s2snap-w39.lock* file present (SL3 lock was removed) -> no live lock, proceeding
- PC worktree A:\Project\openfo3-s2-w39 HEAD = 884193f60d1818e30f46f3c43f220830fe2e00bb, status clean (no porcelain output)
- Snapshot build RUNNING since stage-2 start (git archive -> extract -> mtime reset -> cargo check/test)
- Snapshot: lock written A:\tmp\s2snap-w39.lock-S2-BATCH-REHOME-SL4; git archive zip (FILE form) exit 0, 7,690,601 bytes; extracted 454 files to A:\tmp\s2snap-w39; ALL mtimes reset to now; extra_data.rs present
- cargo check/test RUNNING now (CARGO_TARGET_DIR=A:\tmp\s2t-snap-w39, CARGO_BUILD_JOBS=3)
- cargo check: exit 0 (Finished 3.56s; only pre-existing warnings: unused_assignments elsewhere + slotmap unused_dependencies manifest warning; none attributed to extra_data.rs in output tail - full log A:\tmp\s2-batch-sl4-check.log on PC)
- cargo test RUNNING now

## Stage 3 - Snapshot build results (DONE)
- GPU temp: ~46C pre, ~45-46C post (nvidia-smi csv read 46.70 / 45.69)
- Telemetry MID: RAM used 46.1%, A: free 92.5 GB, C: free 33.2 GB. POST: RAM 46.1%, A: 92.5 GB, C: 33.2 GB. All within limits (RAM <=85%, drives >=30 GB). No anomalies.
- cargo check -p fo3_gamebryo_core: exit 0 (log A:\tmp\s2-batch-sl4-check.log on PC)
- cargo test -p fo3_gamebryo_core: exit 0, **169 passed / 0 failed** (+ 0-test doctest suite ok) (log A:\tmp\s2-batch-sl4-test.log on PC)
- TRIPWIRE: EXACT PASS - total is 169 (not stale 147) AND log contains all 22 sl4_rehome_tests, all ok, 0 FAILED lines:
  byte_compare_table_covers_every_row; byte_range_projection_covers_exactly_the_three_range_variants; bytes_compare_table_covers_every_row; cell_dword_compare_table_covers_every_row; direct_compare_sl4_table_covers_every_row; every_byte_compare_differs_on_unequal_first_byte; every_byte_compare_differs_when_other_absent_or_wrong_kind; every_byte_compare_differs_when_receiver_type_differs; every_byte_compare_ignores_all_but_the_first_byte; every_bytes_compare_differs_on_first_and_last_byte_of_range; every_bytes_compare_differs_when_other_absent_or_wrong_kind; every_bytes_compare_differs_when_receiver_type_differs; every_bytes_compare_matches_on_equal_range; every_cell_dword_compare_differs_on_unequal_payload; every_cell_dword_compare_differs_when_other_absent_or_wrong_kind; every_cell_dword_compare_differs_when_receiver_type_differs; every_cell_dword_compare_matches_on_equal_payload; every_direct_compare_sl4_differs_on_unequal_payload; every_direct_compare_sl4_differs_when_cast_fails; every_direct_compare_sl4_ignores_receiver_type; every_direct_compare_sl4_matches_on_equal_payload; range_compare_is_bit_exact_not_float
- Lane lock A:\tmp\s2snap-w39.lock-S2-BATCH-REHOME-SL4 REMOVED after run (verified LOCK_EXISTS_AFTER=False)

## RE-POINT STATEMENT (step 4)
The verification basis of the following 15 ledger-S001 rows is NOW the int6-lineage commit 884193f60d1818e30f46f3c43f220830fe2e00bb (worktree openfo3-s2-w39, real BsExtraData model), confirmed by snapshot test 169/0 at this lane:
- line 217, VA 0x004091f0 [R1]
- line 219, VA 0x00409260 [R1]
- line 221, VA 0x004092d0 [R1]
- line 223, VA 0x00409340 [R1]
- line 227, VA 0x00409440 [R1]
- line 690, VA 0x0041d050 [R10]
- line 707, VA 0x0041d430 [R10]
- line 723, VA 0x0041d7b0 [R10]
- line 725, VA 0x0041d820 [R10]
- line 762, VA 0x0041e140 [R27]
- line 764, VA 0x0041e1a0 [R27]
- line 766, VA 0x0041e200 [R27]
- line 674, VA 0x0041cbb0 [R26]
- line 727, VA 0x0041d8c0 [R26]
- line 790, VA 0x0041e8d0 [R26]

NO verdicts changed BY THIS LANE: this lane made no ledger edits at all and no code changes; local only, no pushes.
Ledger-S001 field-5 counts: PRE (read by this lane before the run) = 334 合格. POST recount = 342 合格.
The +8 delta is NOT this lane's doing: the concurrent BATCH-GEN-S001-SL6 landed during this run (ledger mtime 2026-12-05 18:00:35 JST; its status records its own flip of exactly 8 disjoint rows - lines 339,340,341,342,623,624,625,626 - 334 -> 342). This lane's 15 re-point rows are disjoint from those 8 and were 合格 before and remain 合格 after (re-verified in the post recount).

Flags: none. No tool output was flagged during this run.
## Verdict: PASS - record-only re-point complete, 15/15 rows re-pointed to 884193f, tripwire exact.
