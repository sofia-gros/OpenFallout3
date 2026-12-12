# S2-BATCH-F4-1B STATUS

Lane: PC snapshot verification + ledger flips for FOUR rows across three ledgers (G020/G021/G022)
Implementation: commit 658edd3a0ac90f194a997601bcf7e8f43088b2b0 on port/s2-w69
RA: S2-RA-F4-1B — 4 PASS / 0 FAIL / 17 HELD-CONFIRMED
CK: S2-CK-F4-1B PASS

## Stage log
- [x] Status file created (EARLY-STATUS)
- [x] Pre-flip ledger count read (BRIEF GATE: total = 5,752 ✓; FROM: G020=15, G021=2, G022=8; target rows verified: G020 L25 007637f0, G020 L46 00764da0, G021 L42 007c36a0, G022 L244 007f2900 — all field5=関数がない未実装)
- [x] PC snapshot created (git archive 658edd3a0ac90f194a997601bcf7e8f43088b2b0 from A:\Project\openfo3-s2-w69 -> A:\Project\openfo3-s2-snap-f41b, 460 files, ALL mtimes reset to now; PC free at start: A: 113.2 GB, C: 32.5 GB)
- [x] Snapshot tests: fo3_gamebryo_core = 392 passed / 0 failed ✓ (exit 0; Compiling fo3_gamebryo_core v0.1.0 (A:\Project\openfo3-s2-snap-f41b\crates\fo3_gamebryo_core))
- [x] Snapshot tests: fo3_combat = 108 passed / 0 failed ✓ (105 + 3 across test binaries, exit 0; Compiling fo3_combat v0.1.0 (A:\Project\openfo3-s2-snap-f41b\crates\fo3_combat))
- [x] Flips applied (4 rows; diff vs pre-flip backup = exactly the 4 target lines, field 5 only)
- [x] Recount confirmed (total 5,756)
- [x] Snapshot cleanup (A:\Project\openfo3-s2-snap-f41b incl. target-snap deleted; Test-Path = False)
- [x] Final report (incl. PC free space A:/C:)

## Results
- BRIEF GATE pre-flip total: 5,752 ✓ — FROM: G020=15, G021=2, G022=8
- Snapshot: git archive of 658edd3a0ac90f194a997601bcf7e8f43088b2b0 from A:\Project\openfo3-s2-w69 into A:\Project\openfo3-s2-snap-f41b (460 files), ALL file mtimes reset to now before building, private CARGO_TARGET_DIR inside the snapshot (target-snap).
- Snapshot tests (both exit 0, genuine fresh compile from the snapshot path):
  - fo3_gamebryo_core: **392 passed / 0 failed** — Compiling fo3_gamebryo_core v0.1.0 (A:\Project\openfo3-s2-snap-f41b\crates\fo3_gamebryo_core)
  - fo3_combat: **108 passed / 0 failed** (105 + 3 across test binaries) — Compiling fo3_combat v0.1.0 (A:\Project\openfo3-s2-snap-f41b\crates\fo3_combat)
  - Both match expected counts exactly (392/0 and 108/0).
- Flips (field 5 only, 関数がない未実装 -> 合格):
  - ledger-G020.tsv L25 (007637f0, MiddleLowProcess-side dtor FUN_007637f0), L46 (00764da0, MobileObject-side dtor FUN_00764da0)
  - ledger-G021.tsv L42 (007c36a0, two-array object dtor FUN_007c36a0)
  - ledger-G022.tsv L244 (007f2900, BSSimpleArray<SpectatorThreatInfo,1024>-side dtor FUN_007f2900)
- Recount from chunk ledgers (FNR>1, field 5 == 合格): **total 5,756** ✓; G020 15->17, G021 2->3, G022 8->9 — all TO values match exactly.
- Snapshot cleanup: A:\Project\openfo3-s2-snap-f41b (incl. target dir) deleted, verified Test-Path=False (Window 50 rule).
- PC free space (after cleanup): A: 113.1 GB, C: 32.5 GB.

## Verdict: COMPLETE — snapshot proof passed, 4 flips applied and recounted.
