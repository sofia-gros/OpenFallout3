# S2-BATCH-REHOME-SL7 — Status: COMPLETE (re-point PASS)

Lane: S2-BATCH-REHOME-SL7 (PC batch, re-point only — NO new flips, NO ledger edits, NO code changes, NO pushes)
Date: 2026-12-05 JST
Scratch: ~/workspace/openfallout3/step2-scratch-batch-rehome-sl7/
Target commit: d695f6e82b77fe5b42ea5f86eef7b929ff059aef (w42, branch port/s2-w42, base int6 @ ba5800b)
Rows (19, ledger-S001 lines): 17, 19, 20, 21, 23, 24, 25, 56, 58, 84, 116, 117, 122, 123, 163, 164, 200, 201, 203 — already 合格, basis to move w27 @ dde9279 → int6 lineage @ d695f6e.
Tripwire: cargo test -p fo3_gamebryo_core in snapshot = 180 passed / 0 failed, all 11 flag_predicates tests ok.
Expected ledger-S001 合格 at end: 372 (unchanged).

## Stage log
- [x] Stage 0: early status written (this file)
- [x] Stage 1: ledger verification — all 19 lines verified personally from audit/chunks/ledger-S001.tsv (8 fields each, field1 VA exact, field5=合格): L17 0x004017e0, L19 0x00401800, L20 0x00401810, L21 0x00401820, L23 0x00401860, L24 0x00401870, L25 0x00401890, L56 0x004022f0, L58 0x00402330, L84 0x00403250, L116 0x00404590, L117 0x004045a0, L122 0x00404650, L123 0x00404660, L163 0x00405e00, L164 0x00405e10, L200 0x00408ce0, L201 0x00408cf0, L203 0x00408d70. All match RA record. Ledger-S001 合格 before run = 372.
- [x] UNPROVEN-MARKER GATE: grep over analysis+impl+RA+CK for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named. Hits only: (1) D-SL7-1 "modelled" — RA §4 explicitly PRESERVED, NON-BLOCKING with reasons (canon unconditional dereference, null path canon-undefined / owner UB ruling); (2) RA "recorded-not-claimed" — refers only to impl lane's test run not re-run by read-only RA; THIS batch re-runs tests, which is the cure; (3) RA "Residual risk: none beyond W1–W3 and the D-SL7-1 modelled item" — W3 re-noted as modelling surface only, NON-BLOCKING. Per standing adjudications 2026-12-05 13:23/13:59, explicitly NON-BLOCKING items do not block. GATE: PASS.
- [x] Stage 2: PC snapshot build/test — lock waited: another lane's lock A:\tmp\s2snap-w41.lock-S2-BATCH-REHOME-SL6 present at first check (~18:18 JST), cleared on poll; own lock A:\tmp\s2snap-w42.lock-S2-BATCH-REHOME-SL7 written, REMOVED at end (verified LOCK_REMOVED). w42 HEAD verified d695f6e82b77fe5b42ea5f86eef7b929ff059aef, branch port/s2-w42, clean. git archive -o A:\tmp\s2snap-w42.tar of d695f6e: exit 0, 15,319,040 bytes, SHA-256 9e338d12d87a6e3853b73acb2c25683e87e90d82553d2dde0b8eaff7132b3a42 (== CK lane's recorded archive hash ✓). Extracted 455 files to A:\tmp\s2snap-w42, flag_predicates.rs 17,530 bytes (CRLF archive form ✓), ALL mtimes reset to now, process check NO_CARGO before start. Telemetry pre-run: FreeRAM 17.27 GB, A: free 89.92 GB, C: free 32.90 GB; post-run: FreeRAM 16.51 GB, A: free 89.52 GB, C: free 33.07 GB (all ≥30 GB ✓).
  - cargo check -p fo3_gamebryo_core (snapshot A:\tmp\s2snap-w42, CARGO_TARGET_DIR=A:\tmp\s2t-snap-w42, CARGO_BUILD_JOBS=3): exit 0.
  - cargo test -p fo3_gamebryo_core: exit 0, **180 passed / 0 failed** — TRIPWIRE EXACT (169 baseline + 11). All 11 flag_predicates tests present "... ok": byte_flag_at_80_reads_bit_2_only; byte_flags_at_28_bits_5_and_6_are_independent; chained_flag_ref_gates_each_value_on_its_own_holder_bit; dword_flag_set_ignores_neighbouring_bits; dword_flag_set_reads_each_of_the_four_bits; dword_index_3_sign_test_reads_the_fourth_dword; inverted_bit_0_reads_only_the_stored_bit_0_inverted; inverted_setter_a0_round_trips_through_the_getter; inverted_setter_bc_stores_the_complement_of_its_argument; sign_tests_at_a8_share_the_same_elements; sign_tests_distinguish_positive_negative_and_zero. Logs: A:\tmp\s2snap-w42-check.log / A:\tmp\s2snap-w42-test.log on PC.
- [x] Stage 3: re-point recorded below; final ledger recount = 372 ✓ (unchanged, no ledger edits).

## RE-POINT STATEMENT
The evidence basis of the following 19 ledger-S001 rows moves from w27 @ dde9279 to the int6 lineage @ **d695f6e82b77fe5b42ea5f86eef7b929ff059aef** (w42, branch port/s2-w42, base int6 @ ba5800b), confirmed by this lane's snapshot cargo check exit 0 + cargo test **180 passed / 0 failed** with all 11 flag_predicates tests ok:
L17 0x004017e0, L19 0x00401800, L20 0x00401810, L21 0x00401820, L23 0x00401860, L24 0x00401870, L25 0x00401890, L56 0x004022f0, L58 0x00402330, L84 0x00403250, L116 0x00404590, L117 0x004045a0, L122 0x00404650, L123 0x00404660, L163 0x00405e00, L164 0x00405e10, L200 0x00408ce0, L201 0x00408cf0, L203 0x00408d70.

NO verdicts changed: ledger-S001 field-5 合格 recount = 372 before and 372 after. No ledger edits, no code changes, no pushes by this lane.

## VERDICT
PASS — re-point recorded for all 19 rows to int6 lineage @ d695f6e; tripwire exact (180/0, 11/11 flag_predicates ok); ledger-S001 合格 still 372.

Flags: none. No tool result was flagged. PC failures: 0 (Improvement #26 not triggered; two PowerShell probes exited 1 with empty output on empty process/lock queries — re-queried with explicit markers and confirmed clean, not counted as failures of any operation).
