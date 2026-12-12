# S2-BATCH-SETTERS-CORE — PC batch lane (snapshot verify + ledger flip)

Lane: S2-BATCH-SETTERS-CORE
Target chain tip: b87c2ab65b36a2e1841fbdcb1421454ca41aad21 (branch port/s2-w52)
Scope: 12 rows — G022:287,19; G347:256; S011:153,427,429,431; S015:83; S023:292,512,514; G289:10
Tripwires: fo3_gamebryo_core 285/0, fo3_physics 22/0, fo3_navigation 3/0

## Stages
- [x] Status file created (EARLY-STATUS RULE)
- [x] CK-SETTERS precondition: PASS — CK records ALL PASS (exit 0 each) for fo3_gamebryo_core, fo3_physics, fo3_navigation at b87c2ab (re-read after wait).
- [x] UNPROVEN-MARKER GATE on RA record: grep for unproven/modelled/modeled/disclosed/not element-proven/spot-check only/recorded-not-claimed/residual risk/could not be isolated/not isolated/risk named — NO matches. Gate clear.
- [x] Pre-edit read of 12 rows: ALL 12 currently 関数がない未実装, 8 tab fields each. Baseline recount matches coordinator exactly: G022 3, G347 0, S011 11, S015 3, S023 6, G289 0.
- [x] Snapshot build/test on PC: archive/extract/mtime-reset OK; all cargo exits 0. TRIPWIRES EXACT PASS: fo3_gamebryo_core 285 passed / 0 failed; fo3_physics 22 passed / 0 failed (21 lib + 1 integration); fo3_navigation 3 passed / 0 failed. Logs: A:\tmp\s2-core-gamebryo.log / s2-core-physics.log / s2-core-navigation.log.
- [x] Flip 12 rows + verify deltas: DONE, all deltas exact (see below).

Telemetry mid: RAM free 18.6 GB; A: free 66.17 GB; C: free 32.48 GB; GPU 1111 MiB, 0%.

## Flip list (12) + per-ledger pre/post (this batch only)
- ledger-G022: lines 287, 19 — pre 3 -> post 5 (+2)
- ledger-G347: line 256 — pre 0 -> post 1 (+1)
- ledger-S011: lines 153, 427, 429, 431 — pre 11 -> post 15 (+4)
- ledger-S015: line 83 — pre 3 -> post 4 (+1)
- ledger-S023: lines 292, 512, 514 — pre 6 -> post 9 (+3)
- ledger-G289: line 10 — pre 0 -> post 1 (+1)
Each flipped row: field 5 -> 合格, field 8 appended with the STEP2-COORDINATOR-NOTE citing S2-RA-SETTERS-CORE / S2-BATCH-SETTERS-CORE at b87c2ab; all other fields preserved (verified: 8 fields, note present, on re-read).

## Result: PASS

Telemetry before: RAM free 20.28/31.92 GB; A: free 67.66 GB; C: free 32.48 GB (floors OK); GPU 1111/8188 MiB, 7%.
Snapshot: git archive FILE-form of b87c2ab from A:\Project\openfo3-s2-w52 -> A:\tmp\s2snap-w52, target A:\tmp\s2t-snap-w52, lock A:\tmp\s2-batch-setters-core.lock, CARGO_BUILD_JOBS=2. Script: A:\Project\openfo3-re\staging\s2-core-snap.ps1 (ASCII).
Watchdog: snapshot build/test running on PC (session proc_8d48a039e7fe).
