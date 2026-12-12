# S2-BATCH-BESPOKE-6 STATUS
Lane: S2-BATCH-BESPOKE-6 (PC batch: snapshot build/test + ledger flips)
Subject commit: 353a66461264cf7e3634619f8d4dcc5e6326edd9 (port/s2-w63)
Started: 2026-12-05 22:51 JST
Stage: STARTED — evidence read (impl 349/0, RA PASS 22/FAIL 2/HELD 1, CK PASS)
Flip list (22): 308,309,311,314,319,320,322,349,359,370,376,392,404,428,435,441,445,457,481,484,488,493
Do NOT flip: 381 (FAIL), 447 (FAIL), 492 (HELD)
Baselines (coordinator): S001 489, total 5697. Expected post: S001 511, total 5719.
Gate grep: hits only L359 (modelled/blocked), L370 (modelled), L381 (disclosed, NOT in flip list), L493 (modelled) in impl record; RA judged L359/L370/L493 NON-BLOCKING with reasons. No unjudged marker on any flip row. GATE PASS.
Pre-flip ledger: all 22 rows field5 = 関数がない未実装 (verified), S001 489, total 5697 — matches coordinator.
Telemetry pre: FreeMem 22.14 GB, A: 115.23 GB free, C: 32.48 GB free (floors OK), HEAD w63 = 353a664 matches, no lock/snap present.
Snapshot script: A:\Project\openfo3-re\staging\s2-batch-bespoke-6.ps1 SHA256 DD0CEC488953725B089AE26918EFC11B507FF4FF5CF91F59B9680331D10796C7 (matches local).
Stage: snapshot launching.
Snapshot (WMI pid 10252): archive of 353a664 from A:\Project\openfo3-s2-w63 into A:\tmp\s2snap-w55, mtimes reset, target A:\tmp\s2t-snap-w55, cargo test -p fo3_gamebryo_core via cmd /c, exit 0.
TRIPWIRE PASS: 349 passed / 0 failed. All 24 bespoke_get_or_create_tests present and ok by name.
Telemetry during/after: FreeMem ~22.0 GB, A: 114.83->115.24 GB free, C: 32.47 GB free (floors OK).
FLIP DONE (22 rows, field 5 only -> 合格): 308,309,311,314,319,320,322,349,359,370,376,392,404,428,435,441,445,457,481,484,488,493
NOT flipped: 381 (RA FAIL), 447 (RA FAIL), 492 (HELD).
Post-flip recount: S001 489 -> 511, all-ledger total 5697 -> 5719. Delta verified: exactly the 22 listed lines changed, field 5 only, all rows NF=8 (pre-flip copy in step2-scratch-batch-bespoke-6/).
CLEANUP: deleted A:\tmp\s2t-snap-w55, A:\tmp\s2snap-w55, A:\tmp\s2snap-w55.tar; lock gone (verified False).
Stage: DONE - PASS, flipped 22.
