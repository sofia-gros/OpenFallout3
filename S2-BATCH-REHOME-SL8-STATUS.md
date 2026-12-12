# S2-BATCH-REHOME-SL8 — Status: COMPLETE (re-point PASS)

Lane: S2-BATCH-REHOME-SL8 (PC batch, re-point only — NO new flips, NO ledger edits, NO code changes, NO pushes)
Date: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-batch-rehome-sl8/
Target commit: 7df32b389023e05796d2fa32db8a1a6f8fa72e8c (w43, branch port/s2-w43, base int6 @ 92f62253ac3842da01b217673490b62d3c0b96d8)
Rows (11, ledger-S001 lines): 91, 92, 93, 112, 113, 114, 115, 118, 119, 120, 121 — already 合格, basis to move w27 @ 5781ee3 → int6 lineage @ 7df32b3.
Tripwire: cargo test -p fo3_gamebryo_core in snapshot = 199 passed / 0 failed (189 post-INT-22 baseline + 10), all 10 SL-8 tests ok.
Expected ledger-S001 合格 at end: 374 (unchanged).

## Stage log
- [x] Stage 0: early status written (Improvement #22).
- [x] Stage 1: ledger verification — all 11 lines verified personally from audit/chunks/ledger-S001.tsv (field1 VA exact, field5=合格): L91 0x00403500, L92 0x00403550, L93 0x004035a0, L112 0x004044f0, L113 0x00404510, L114 0x00404530, L115 0x00404560, L118 0x004045b0, L119 0x004045d0, L120 0x004045f0, L121 0x00404620. All match analysis table + RA record. Ledger-S001 合格 before run = 374.
- [x] UNPROVEN-MARKER GATE: grep over analysis+impl+RA+CK for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named. Hits only: "modelled" in D-SL8-2 and D-SL8-3 (analysis §Disclosures + RA §4) — both explicitly judged PRESERVED, NON-BLOCKING in the RA record with reasons (D-SL8-2: unrepresented domain is exactly the canon-faulting / non-invocable inputs; D-SL8-3: both helper paths re-traced by RA, agree on every input R34 can produce). Per standing adjudications 2026-12-05 13:23/13:59, explicitly NON-BLOCKING items do not block. GATE: PASS.
- [x] Stage 2: PC snapshot build/test — lock: no other lane lock present at first check; own lock A:\tmp\s2snap-w43.lock-S2-BATCH-REHOME-SL8 written before extraction, REMOVED at end (verified LOCK_REMOVED). w43 HEAD verified 7df32b389023e05796d2fa32db8a1a6f8fa72e8c, branch port/s2-w43, clean. git archive -o A:\tmp\s2snap-w43.tar of 7df32b3 (FILE form): exit 0, 15,360,000 bytes, SHA-256 79e1c4f131d21c5db942604983339f588560c30f822282cec8779e355f4aa5dc (== CK lane's recorded archive hash for this commit ✓). Extracted 455 files to A:\tmp\s2snap-w43, flag_predicates.rs 33,868 bytes (CRLF archive form ✓), ALL mtimes reset to now. Process check after extraction found another lane's cargo test (PID 3372, not against this snapshot dir) — waited until NO_CARGO before starting. Telemetry pre-run: FreeRAM 15.14–15.60 GB, A: free 88.65–88.93 GB, C: free 32.89 GB; post-run: FreeRAM 15.47 GB, A: free 88.08 GB, C: free 32.88 GB (all ≥30 GB ✓).
  - cargo check -p fo3_gamebryo_core (snapshot A:\tmp\s2snap-w43, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w43, CARGO_BUILD_JOBS=3): exit 0.
  - cargo test -p fo3_gamebryo_core: exit 0, **199 passed / 0 failed** — TRIPWIRE EXACT (189 baseline + 10). All 10 SL-8 tests present "... ok": counter_absolute_value_via_float_overflows_to_the_indefinite_value; counter_absolute_value_via_float_rounds_before_converting; counter_decay_at_a8_shares_the_same_elements; counter_decay_keeps_positive_values_unstored; counter_step_away_at_a8_shares_the_same_elements; counter_step_away_from_zero_moves_each_sign_and_zero; counter_step_away_from_zero_wraps_at_the_extremes; counter_step_toward_zero_converges_and_stops_at_zero; node_chain_predicate_requires_a_matching_kind_with_bit_22_clear; node_chain_predicate_walks_past_non_matching_nodes. Logs: A:\tmp\s2snap-w43-check.log / A:\tmp\s2snap-w43-test.log on PC.
- [x] Stage 3: re-point recorded below; final ledger recount = 374 ✓ (unchanged, no ledger edits).

## RE-POINT STATEMENT
The evidence basis of the following 11 ledger-S001 rows moves from w27 @ 5781ee3 to the int6 lineage @ **7df32b389023e05796d2fa32db8a1a6f8fa72e8c** (w43, branch port/s2-w43, base int6 @ 92f62253ac3842da01b217673490b62d3c0b96d8), confirmed by this lane's snapshot cargo check exit 0 + cargo test **199 passed / 0 failed** with all 10 SL-8 tests ok, and the evidence chain S2-REHOME-SL8-ANALYSIS-STATUS.md + S2-REHOME-SL8-STATUS.md (impl) + S2-RA-REHOME-SL8-STATUS.md (PASS 11/11) + S2-CK-REHOME-SL8-STATUS.md (PASS):
L91 0x00403500, L92 0x00403550, L93 0x004035a0, L112 0x004044f0, L113 0x00404510, L114 0x00404530, L115 0x00404560, L118 0x004045b0, L119 0x004045d0, L120 0x004045f0, L121 0x00404620.

NO verdicts changed: ledger-S001 field-5 合格 recount = 374 before and 374 after. No ledger edits, no code changes, no pushes by this lane.

## VERDICT
PASS — re-point recorded for all 11 rows to int6 lineage @ 7df32b3; tripwire exact (199/0, 10/10 SL-8 tests ok); ledger-S001 合格 still 374.

Flags: none. No tool result was flagged. PC failures: 0 (Improvement #26 not triggered).
