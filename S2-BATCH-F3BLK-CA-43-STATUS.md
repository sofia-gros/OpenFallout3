# S2-BATCH-F3BLK-CA-43 — Status

Lane: S2-BATCH-F3BLK-CA-43 (PC batch build/test + ledger flip, F3BLK-CA slice 43, 25 rows)
Impl: CA-43 @ 766fb0cc1b590cad5a7349549219e40544206ba9 on A:\Project\openfo3-s2-w05 (branch port/s2-w05)
RA: S2-RA-F3BLK-CA-43 = PASS 25/25
CK: S2-CK-F3BLK-CA-43 = PASS
Started: 2026-12-05 13:32 JST

## Stage log
- 13:32 started; writing early status, running unproven-marker gate + ledger baseline.

## Gates
- UNPROVEN-MARKER GATE: PASS — grep of RA record = NO HITS.
- LEDGER BASELINE: 1,050 exactly (own pre-edit read, matches required). Lines 1053–1077 all field5=関数がない未実装 pre-flip.
- RA PASS 25/25 (incl. confirmation ledger line-1056 prose error: exe obj 0x00f615c8 / thunk 0x00d8ed30 govern; flips by line+VA unaffected). CK PASS.

## Telemetry (pre-build)
- RAM_USED_PCT=48.4 (≤85 PASS), GPU temp 45.19, A_FREE_GB=109.01, C_FREE_GB=31.13 (both ≥30 PASS)
- PC pre-check: HEAD=60fc8223f9cb6f21586870f3ba63ae0b3642d3e4 (advanced past CA-43, likely CA-44), branch port/s2-w05, porcelain=0, no live snapshot locks. Named commit 766fb0c verified present, type=commit, ancestor of HEAD (exit 0), log subject matches CA-43. Snapshot archives the named commit directly.

## Build / Test
- DONE. Script A:\Project\openfo3-re\staging\batch-ca43.ps1 run 2026-12-05T13:33:42–13:33:55+09:00 (PID 13588 via WMI Win32_Process.Create, windowless), logs A:\tmp\s2snap-ca43.log / -check.log / -test.log, snapshot A:\tmp\s2snap-w05, target A:\tmp\s2t-snap-w05, CARGO_BUILD_JOBS=3, lock A:\tmp\s2snap-w05.batch-ca43.lock created before extraction and REMOVED on completion (verified LOCK_EXISTS=False).
- Snapshot integrity: HEAD_BEFORE/MID/AFTER all 60fc8223f9cb6f21586870f3ba63ae0b3642d3e4, porcelain 0 before/after, ARCHIVE_EXIT=0, EXTRACT_EXIT=0, MTIMES_RESET=done. Archive was of named commit 766fb0c (ancestor of HEAD).
- Telemetry during build: before mem 50.2% / GPU 45.14 / A 109.01 / C 31.13; mid mem 50.8% / GPU 45.08; end mem 51.5% / GPU 45.14 / A 109 / C 31.13 — all within limits.
- cargo check -p fo3_ui: CHECK_EXIT=0, Checking fo3_ui from A:\tmp\s2snap-w05, Finished dev profile in 4.59s.
- cargo test -p fo3_ui: TEST_EXIT=0, Compiling fo3_ui observed (fresh binary, not stale); results 124+1+2+0 = 127 passed / 0 failed — TRIPWIRE PASS (expected 127; not the 125 stale signature).

## Flip
- FLIP DONE: ledger-S026.tsv lines 1053–1077 (25 rows) field 5 -> 合格, all rows preserved at 8 fields, all other fields byte-identical (verified by diff of fields 1-4,6-8 vs pre-flip copy in step2-scratch-batch-ca43/ledger-S026-pre-flip.tsv; diff = exactly 25 changed lines). Pre-flip count 1,050, post-flip count 1,075, verified by independent awk field-5 recount (=1075).
- Flip list (VAs, lines 1053-1077 in order): 0x00cb8bf0, 0x00cb8c50, 0x00cb8cb0, 0x00cb8d10, 0x00cb8d70, 0x00cb8dd0, 0x00cb8e30, 0x00cb8e90, 0x00cb8ef0, 0x00cb8f50, 0x00cb8fb0, 0x00cb9010, 0x00cb9070, 0x00cb90d0, 0x00cb9130, 0x00cb9190, 0x00cb91f0, 0x00cb9250, 0x00cb92b0, 0x00cb9310, 0x00cb9370, 0x00cb93d0, 0x00cb9430, 0x00cb9490, 0x00cb94f0
- Verdict: PASS — flip complete. No pushes.
