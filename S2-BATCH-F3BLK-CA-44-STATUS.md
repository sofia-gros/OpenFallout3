# S2-BATCH-F3BLK-CA-44 — Status

Lane: S2-BATCH-F3BLK-CA-44 (PC batch build/test + ledger flip, F3BLK-CA slice 44, 25 rows)
Impl: CA-44 @ 60fc8223f9cb6f21586870f3ba63ae0b3642d3e4 on A:\Project\openfo3-s2-w05 (branch port/s2-w05)
RA: S2-RA-F3BLK-CA-44 = PASS 25/25
CK: S2-CK-F3BLK-CA-44 = PASS
Started: 2026-12-05 13:35 JST

## Stage log
- 13:35 started; early status written; unproven-marker gate + ledger baseline run.

## Gates
- UNPROVEN-MARKER GATE: PASS — grep of RA record for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named = NO HITS.
- LEDGER BASELINE: 1,075 exactly (own pre-edit read, matches required). Lines 1078–1102 all field5=関数がない未実装 pre-flip, all 25 rows have exactly 8 fields.
- RA PASS 25/25 (incl. note: ledger line 1098 prose labels are the same prose-error class as line 1056 — exe object 0x00f617c0 / thunk 0x00d8efd0 govern; flips by ledger LINE + object VA, unaffected). CK PASS.

## Telemetry (pre-build)
- RAM_USED_PCT=49.1 (≤85 PASS), GPU temp 45.08 C, A_FREE_GB=108.99, C_FREE_GB=31.13 (both ≥30 PASS)
- PC pre-check: HEAD=60fc8223f9cb6f21586870f3ba63ae0b3642d3e4 (== named commit exactly), branch port/s2-w05, porcelain=0, cat-file type=commit, log subject "fo3_ui: add forty-fourth block of 25 setting initializers (ledger-S026 lines 1078-1102)", no live snapshot locks.

## Build / Test
- DONE. Script A:\Project\openfo3-re\staging\batch-ca44.ps1 run 2026-12-05T13:36:17–13:36:26+09:00 (PID 15484 via WMI Win32_Process.Create, windowless), logs A:\tmp\s2snap-ca44.log / -check.log / -test.log, snapshot A:\tmp\s2snap-w05, target A:\tmp\s2t-snap-w05, CARGO_BUILD_JOBS=3, lock A:\tmp\s2snap-w05.batch-ca44.lock created before extraction and REMOVED on completion (verified LOCK_EXISTS=False).
- Snapshot integrity: HEAD_BEFORE/AFTER both 60fc8223f9cb6f21586870f3ba63ae0b3642d3e4, porcelain 0 before/after, ARCHIVE_EXIT=0, EXTRACT_EXIT=0, MTIMES_RESET=done. Archive was of the named commit itself (HEAD == named commit).
- cargo check -p fo3_ui: CHECK_EXIT=0, Checking fo3_ui from A:\tmp\s2snap-w05, Finished dev profile in 3.22s (2 pre-existing fo3_esm warnings, same as CK).
- cargo test -p fo3_ui: TEST_EXIT=0, Compiling fo3_ui observed (fresh binary, not stale); results 126+1+2+0 = 129 passed / 0 failed — TRIPWIRE PASS (expected 129; not the 127 stale signature).
- Telemetry end: RAM 49.2%, GPU 44.61 C, A_FREE_GB=108.98, C_FREE_GB=31.13 — all within limits.

## Flip
- FLIP DONE: ledger-S026.tsv lines 1078–1102 (25 rows) field 5 -> 合格, all rows preserved at 8 fields, all other fields byte-identical (verified by field-wise diff vs pre-flip copy in step2-scratch-batch-ca44/ledger-S026-pre-flip.tsv; diff = exactly 25 changed lines, only field 5 differs). Pre-flip count 1,075, post-flip count 1,100, verified by independent awk field-5 recount (=1100).
- Flip list (VAs, lines 1078-1102 in order): 0x00cb9550, 0x00cb95b0, 0x00cb9610, 0x00cb9670, 0x00cb96d0, 0x00cb9730, 0x00cb9790, 0x00cb97f0, 0x00cb9850, 0x00cb98b0, 0x00cb9910, 0x00cb9970, 0x00cb99d0, 0x00cb9a30, 0x00cb9a90, 0x00cb9af0, 0x00cb9b50, 0x00cb9bb0, 0x00cb9c10, 0x00cb9c70, 0x00cb9cd0, 0x00cb9d30, 0x00cb9d90, 0x00cb9df0, 0x00cb9e50
- Verdict: PASS — flip complete. No pushes.
