# S2-BATCH-LOADSAVE-T4 — PC snapshot build/test + flip 17 RA-PASS rows
Lane: S2-BATCH-LOADSAVE-T4. Subject commit d44fcfbb41560a1d6ac6d6c79a5691f3a7896b09 branch port/s2-w13 worktree A:\Project\openfo3-s2-w13 crate fo3_nif.
Scope: snapshot build/test (git archive, A:\tmp\s2snap-w13, target A:\tmp\s2t-snap-w13), then flip ONLY 17 named rows field5.
Excluded NOT flip: G067:105 008332a0, G067:232 0083b830, G069:276 00850400 (RA-FAIL).
Baselines coordinator 2026-12-05 ~15:52: G067 143->154 (+11), G068 51->52 (+1), G069 156->157 (+1), G072 92->95 (+3), G073 2->3 (+1)
Flip targets: G067 lines 58,71,240,241,265,266,290,323,326,329,330; G068 88; G069 324; G072 186,237,289; G073 19
Stage: started 2026-12-05 15:53 JST - gate checks + ledger locate + telemetry + snapshot build pending
Gate: grep hits only modelled/disclosed re FAIL rows 008332a0/0083b830/00850400 (excluded) + RA modelling note "Correct as modelled" for that excluded row; no hit bearing on 17. PASS gate.
Ledger baselines verified: G067 143, G068 51, G069 156, G072 92, G073 2 — all match. All 17 target VAs verified vs RA PASS list; excluded 3 VAs verified. Pre-flip copies saved in scratch.
Telemetry before: RAM 36.1% used, GPU nvidia-smi 39C-ish / low util, 1591/8188 MiB, A: free 102.97 GB, C: free 30.87 GB (both >=30 PASS). No foreign s2snap-w13 lock.
Script: A:\Project\openfo3-re\staging\s2batch-loadsave-t4.ps1 SHA-256 f655c9a448d9d3cade7c7c97a6253d1193da01783a3411081a23e5232eecdf0c (PC hash verified match). Launched via WMI Win32_Process.Create PID 4408 RET=0 at ~15:58 JST. Log A:\tmp\s2batch-loadsave-t4.log, lock A:\tmp\s2snap-w13.batch-loadsave-t4.lock, snapshot A:\tmp\s2snap-w13 target A:\tmp\s2t-snap-w13 CARGO_BUILD_JOBS=3.
Build running since ~15:58 JST.

## Build result — PASS
- Snapshot: LIVE_HEAD=d44fcfbb41560a1d6ac6d6c79a5691f3a7896b09 (equals subject), ARCHIVE_EXIT=0, EXTRACT_EXIT=0, FILE_COUNT=378, MTIMES_RESET done, lock removed on completion (LOCK_EXISTS=False verified).
- cargo check -p fo3_nif: CHECK_EXIT=0 (one pre-existing manifest warning: unused dependency fo3_gamebryo_core).
- cargo test -p fo3_nif: TEST_EXIT=0 — **106 passed / 0 failed** (76 baseline + 30 new), doc-tests 0/0. TRIPWIRE PASS: all 30 new T4 test functions present BY NAME in log with "... ok" (plus the updated spec_table_covers_ninety_rows_with_unique_entries), total is 106 not 76. Full log in scratch s2batch-loadsave-t4.log.
- Note: FAIL rows' fixtures (dynamic_effect/skin_instance/camera tests) pass as written per brief — those 3 rows were NOT flipped.

## Flip result — DONE (17 rows, field 5 -> 合格 only)
Byte-diff vs each ledger's own pre-flip copy: exactly the stated lines changed, field 5 only, every changed line NF=8.
- ledger-G067.tsv: 143 -> 154 (+11) lines 58,71,240,241,265,266,290,323,326,329,330 (00863c60,008261a0,00838b60,00838c40,00836950,00836a10,00851ce0,0083cc70,0083d2f0,0083d530,0083d740)
- ledger-G068.tsv: 51 -> 52 (+1) line 88 (00825c70)
- ledger-G069.tsv: 156 -> 157 (+1) line 324 (00855850)
- ledger-G072.tsv: 92 -> 95 (+3) lines 186,237,289 (00ac1e10,00ac5fa0,00aca9a0)
- ledger-G073.tsv: 2 -> 3 (+1) line 19 (00ac4240)
- G072 note: ledger contains 8 pre-existing continuation lines (459,461,473,476,478,511,534,536 — embedded-newline body-verdict text, NF=1) identical in pre and post copies; untouched. All changed/target lines are NF=8.
- Excluded verified untouched: G067:105 008332a0, G067:232 0083b830, G069:276 00850400.

## Result: COMPLETE — snapshot build/test PASS at d44fcfb, 17 RA-PASS rows flipped with exact count sequences.
