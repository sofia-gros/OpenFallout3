# S2-BATCH-REHOME-SL6 — STATUS

Lane: S2-BATCH-REHOME-SL6 (PC batch lane, OpenFallout3 STEP 2) — RE-POINT batch, NO new flips, NO ledger edits, NO code changes, NO pushes
Started: 2026-12-05 18:15 JST
Scratch: ~/workspace/openfallout3/step2-scratch-batch-rehome-sl6/
Target commit: REHOME-SL6-IMPL @ 8af1ec78579aee9221efca577c41bd59027c8ca8 (w41, branch port/s2-w41, base int6 @ ba5800b)

## Scope
Verify the 4 already-合格 rows' evidence basis re-points from w27 @ a865b3e to int6 lineage @ 8af1ec7:
- L339 VA 0x0040b9b0 — R47 triple get, type 15 (0x0F)
- L340 VA 0x0040b9f0 — R47 triple get, type 15
- L341 VA 0x0040ba30 — R48 triple set+get, type 15
- L342 VA 0x0040ba70 — R48 triple set+get, type 15
R9 rows L623–626 are NOT part of this batch (STAY on w27).

## Stage log
- [x] Stage 0: early status written (Improvement #22); IMPL/RA/CK records read.
- [x] Protocol step 1 — ledger verification (audit/chunks/ledger-S001.tsv):
  - L339 field1=0x0040b9b0, field5=合格 ✓
  - L340 field1=0x0040b9f0, field5=合格 ✓
  - L341 field1=0x0040ba30, field5=合格 ✓
  - L342 field1=0x0040ba70, field5=合格 ✓
  - All 4 currently 合格 — proceed (no STOP). Ledger-S001 合格 count before snapshot = 372.
- [x] UNPROVEN-MARKER GATE: grep over analysis+impl+RA+CK records for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named. Hits: only "modelled"/"disclosed" in the context of D-SL6-3 (R47/R48 create-path birth values). RA-REHOME-SL6 §3 explicitly judges D-SL6-3 "PRESERVED IDENTICALLY, NON-BLOCKING, does not re-open" with reasons (same item/scope/basis as w27, SL-5 D-SL5-1 precedent; get/set on existing entry exact). Per standing adjudications 2026-12-05 13:23/13:59, explicitly NON-BLOCKING items do not block. GATE: PASS (non-blocking only).
- [x] Stage 2: PC snapshot — telemetry pre-run: RAM free 17 GB, A: free 90.4 GB, C: free 32.9 GB (all ≥ limits); no other lane's s2snap-w41 lock present; no cargo/rustc running. Lock written: A:\tmp\s2snap-w41.lock-S2-BATCH-REHOME-SL6. git archive -o A:\tmp\s2snap-w41.tar of 8af1ec7 from A:\Project\openfo3-s2-w41 (HEAD verified 8af1ec7): 15,308,800 bytes, SHA-256 1c1de0e2ace6f395d2a0869bb6e31c7fff31c8bffc3e5ae6e93295cf41dfbfce (== CK lane's recorded archive hash ✓). Extracted 454 files to A:\tmp\s2snap-w41; ALL extracted mtimes reset to now; process check before start: no cargo/rustc against snapshot.
- [x] Stage 3: snapshot verification via A:\tmp\run-snap-w41.cmd (CARGO_BUILD_JOBS=3, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w41, cargo C:\Users\metal\.cargo\bin\cargo.exe): **cargo check exit 0; cargo test exit 0 — 173 passed / 0 failed** (TRIPWIRE EXACT: 169 post-INT-21 baseline + 4). All 4 sl6_rehome_tests present "... ok": triple_window_reads_the_planted_window_of_each_row, triple_window_set_stores_only_its_window_and_returns_the_value, triple_window_get_or_create_makes_a_zeroed_type_15_entry, triple_window_create_births_both_windows_zero_and_lands_at_tail. Telemetry post-run: RAM free 17 GB, A: free 90.0 GB, C: free 32.9 GB (all ≥ limits).
- [x] Stage 4: re-point recorded below; ledger-S001 合格 re-read at end = **372** ✓ (unchanged, as required — no ledger edits made). Snapshot lock A:\tmp\s2snap-w41.lock-S2-BATCH-REHOME-SL6 REMOVED (verified absent).

## RE-POINT RECORD (for coordinator to carry into STEP2-STATUS.md)
The evidence basis for the following 4 ledger-S001 rows moves from **w27 @ a865b3e** to the **int6 lineage @ 8af1ec78579aee9221efca577c41bd59027c8ca8** (REHOME-SL6-IMPL, w41/port/s2-w41, base int6 @ ba5800b; RA-REHOME-SL6 PASS 4/4; CK-REHOME-SL6 PASS; this batch's snapshot run: check exit 0, 173 passed / 0 failed, all 4 sl6_rehome_tests ok):
- L339 — 0x0040b9b0 — R47 type 15 (0x0F) triple get, window dwords 3/4/5 (position) — verdict unchanged: 合格
- L340 — 0x0040b9f0 — R47 type 15 triple get, window dwords 0/1/2 (rotation) — verdict unchanged: 合格
- L341 — 0x0040ba30 — R48 type 15 triple set+get, window dwords 3/4/5 (position) — verdict unchanged: 合格
- L342 — 0x0040ba70 — R48 type 15 triple set+get, window dwords 0/1/2 (rotation) — verdict unchanged: 合格
R9 rows L623–626 NOT in this batch — they STAY on the w27 basis.
No verdicts or counts changed by this re-point. ledger-S001 合格 = 372 before and after.

## Verdict: PASS — re-point verified and recorded; 173/0 tripwire exact; ledger unchanged at 372.

## Evidence chain on record
- IMPL @8af1ec7: extra_data.rs +210/−0, 4 wrappers + sl6_rehome_tests (4 tests), PC run 173/0.
- RA-REHOME-SL6: PASS 4/4, window mapping binary-verified, tail landing both sides, D-SL6-3 NON-BLOCKING.
- CK-REHOME-SL6: PASS, blob d4d7ab53 exact, check exit 0, 0 warnings in extra_data.rs.
