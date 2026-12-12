# S2-W3-F3BLK-CA-30 status — f3blk_00ca0000 frontier, thirtieth slice (ledger-S026)

- Lane start: 2026-12-05 11:10 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-29 commit 9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8 (to verify: PC HEAD == 9bdfd5e, tree clean). Prior slices 1-29 implemented 725 rows.
- Scope: next 25 initializer rows in VA order starting at exe-verified frontier 0x00cb11c0, target crates/fo3_ui/src/setting_collection.rs (new block THIRTIETH_BLOCK_SETTINGS), header counts 725→750, blocks 29→30, +2 tests.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief, re-verified this lane). Scripts/output: step2-scratch-ca30/.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 101 passed / 0 failed (CA-29 baseline 99/0 + 2 new tests).
- Stage: PC HEAD verification + candidate enumeration + exe audit in progress (pre-code).

- PC HEAD verified == 9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8, branch port/s2-w05, tree clean (git status --porcelain empty). Base tar SHA-256 727f4cba14bb435ddb5fad53a2fabdadf97db18dbd6c10f572412b1cf27b1c34 (VM sha256sum; extraction via tarfile next/extractfile with length checks, 377 files); raw setting_collection.rs 7c0b801c… / lib.rs c9fc117c… = CA-29 recorded post-commit hashes.
- FRONTIER VERIFIED in exe: 0x00cb11c0 fVATSTargetFOVMultFarDist, object 0x00f60620, bits 0x44dac000, thunk 0x00d8d8b0 — matches brief. BITS DECODE: 0x44dac000 = f32 **1750.0** (CA-29 record's gloss of 1755.0 was wrong; RA-CA-29's 1750.0 decode is correct — bits are canon).

## Pre-code candidate table (ledger-S026 lines 728–752, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True)

| # | VA | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|
| 1 | 0x00cb11c0 | 0x00f60620 | fVATSTargetFOVMultFarDist | 0x44dac000 (f32 1750) | 0x00d8d8b0 | 関数がない未実装 | absent |
| 2 | 0x00cb1220 | 0x00f6062c | fVATSTargetFOVMinDist | 0x43160000 (f32 150) | 0x00d8d8c0 | 関数がない未実装 | absent |
| 3 | 0x00cb1280 | 0x00f60638 | fVATSTargetFOVMinFOV | 0x3fc00000 (f32 1.5) | 0x00d8d8d0 | 関数がない未実装 | absent |
| 4 | 0x00cb12e0 | 0x00f60644 | fVATSTargetRotateMult | 0x3ecccccd (f32 0.4) | 0x00d8d8e0 | 関数がない未実装 | absent |
| 5 | 0x00cb1340 | 0x00f60650 | fVATSTargetScanRotateMult | 0x3f333333 (f32 0.7) | 0x00d8d8f0 | 関数がない未実装 | absent |
| 6 | 0x00cb13a0 | 0x00f6065c | fVATSTargetActorZMultNear | 0x3f4ccccd (f32 0.8) | 0x00d8d900 | 関数がない未実装 | absent |
| 7 | 0x00cb1400 | 0x00f60668 | fVATSTargetActorZMultFar | 0x3e4ccccd (f32 0.2) | 0x00d8d910 | 関数がない未実装 | absent |
| 8 | 0x00cb1460 | 0x00f60674 | fVATSTargetActorZMultFarDist | 0x432f0000 (f32 175) | 0x00d8d920 | 関数がない未実装 | absent |
| 9 | 0x00cb14c0 | 0x00f60680 | fVATSTargetActorHeightPanMult | 0x3e4ccccd (f32 0.2) | 0x00d8d930 | 関数がない未実装 | absent |
| 10 | 0x00cb1520 | 0x00f6068c | fVATSMoveCameraXPercent | 0x00000000 (f32 0) | 0x00d8d940 | 関数がない未実装 | absent |
| 11 | 0x00cb1580 | 0x00f60698 | fVATSMoveCameraYPercent | 0x3e19999a (f32 0.15) | 0x00d8d950 | 関数がない未実装 | absent |
| 12 | 0x00cb15e0 | 0x00f606a4 | fVATSMoveCameraMaxSpeed | 0x469c4000 (f32 20000) | 0x00d8d960 | 関数がない未実装 | absent |
| 13 | 0x00cb1640 | 0x00f606b0 | fVATSMoveCameraLimbPercent | 0x3dcccccd (f32 0.1) | 0x00d8d970 | 関数がない未実装 | absent |
| 14 | 0x00cb16a0 | 0x00f606bc | fVATSMoveCameraLimbMult | 0x3eb33333 (f32 0.35) | 0x00d8d980 | 関数がない未実装 | absent |
| 15 | 0x00cb1700 | 0x00f606c8 | fProjectileMaxDistance | 0x47000000 (f32 32768) | 0x00d8d990 | 関数がない未実装 | absent |
| 16 | 0x00cb1760 | 0x00f606d4 | iAimingNumIterations | 0x0000000a (i32 10) | 0x00d8d9a0 | 関数がない未実装 | absent |
| 17 | 0x00cb17c0 | 0x00f606e0 | iArrowInventoryChance | 0x00000032 (i32 50) | 0x00d8d9b0 | 関数がない未実装 | absent |
| 18 | 0x00cb1820 | 0x00f606ec | iArrowMaxRefCount | 0x0000000f (i32 15) | 0x00d8d9c0 | 関数がない未実装 | absent |
| 19 | 0x00cb1880 | 0x00f606f8 | fArrowFakeMass | 0x3e800000 (f32 0.25) | 0x00d8d9d0 | 関数がない未実装 | absent |
| 20 | 0x00cb18e0 | 0x00f60704 | fProjectileCollisionImpulseScale | 0x3f800000 (f32 1) | 0x00d8d9e0 | 関数がない未実装 | absent |
| 21 | 0x00cb1940 | 0x00f60710 | fProjectileKnockMultClutter | 0x3e19999a (f32 0.15) | 0x00d8d9f0 | 関数がない未実装 | absent |
| 22 | 0x00cb19a0 | 0x00f6071c | fProjectileKnockMultProp | 0x3f800000 (f32 1) | 0x00d8da00 | 関数がない未実装 | absent |
| 23 | 0x00cb1a00 | 0x00f60728 | fProjectileKnockMultBiped | 0x3fe00000 (f32 1.75) | 0x00d8da10 | 関数がない未実装 | absent |
| 24 | 0x00cb1a60 | 0x00f60734 | fProjectileKnockMultTrap | 0x3d4ccccd (f32 0.05) | 0x00d8da20 | 関数がない未実装 | absent |
| 25 | 0x00cb1ac0 | 0x00f60740 | fProjectileKnockMinMass | 0x40a00000 (f32 5) | 0x00d8da30 | 関数がない未実装 | absent |

- Exe audit summary: all 25 initializers + frontier share ONE identical 28-instruction normalized signature — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (slot +4 = Register). Object VAs read from each initializer's push AND its thunk, never stride-computed. No modernization-layer forwarding thunk in this span. No row stopped. Type per row from exe: 22 f32 rows + THREE i32 rows (#16 iAimingNumIterations=10, #17 iArrowInventoryChance=50, #18 iArrowMaxRefCount=15; names start 'i' 0x69, all others 'f' 0x66). 0x53-gate: every name starts 'f' (0x66) or 'i' (0x69) — gate branch never taken for all 25 rows.
- Next frontier row (verified in exe, NOT implemented): 0x00cb1b20 fMineExteriorRadiusMult, object 0x00f6074c, bits 0x3f800000 (f32 1.0), thunk 0x00d8da40.
- Stage: generation next. VM test expectation stated above: 101 passed / 0 failed.

- VM VERIFICATION (before transfer): flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — **101 passed, 0 failed** (98 unit incl. 2 new thirtieth-block tests and 750-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-29 was 99/0, +2 as expected — expectation stated above BEFORE running). Aggregate prefix check before testing: first 725 entries of the new 750-entry aggregate are an EXACT prefix of the CA-29 base array, 750 distinct entries, tail = the 25 new block-30 initializer fns in exe VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits.
- Stage: transfer to PC + commit done.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **9c68a297ae41a0b4f6e190f8e7d78a2d21be9cfc** on port/s2-w05, stacked on 9bdfd5e (CA-29). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions — identical shape to CA-29). Post-commit tree verified clean, HEAD = 9c68a29.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: THIRTIETH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 725→750 / 29→30 blocks; lib.rs exports THIRTIETH_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (added-lines grep: ZERO hits; only hex literals are value-bit patterns). Unit tests in established style: thirtieth_block_settings_carry_measured_names_and_value_bits (22 f32 reads + 3 i32 reads: iAimingNumIterations=10, iArrowInventoryChance=50, iArrowMaxRefCount=15) and register_inserts_each_thirtieth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 750 with thirtieth-block lookup.
- Implemented rows (25, VA order 0x00cb11c0–0x00cb1ac0): fVATSTargetFOVMultFarDist, fVATSTargetFOVMinDist, fVATSTargetFOVMinFOV, fVATSTargetRotateMult, fVATSTargetScanRotateMult, fVATSTargetActorZMultNear, fVATSTargetActorZMultFar, fVATSTargetActorZMultFarDist, fVATSTargetActorHeightPanMult, fVATSMoveCameraXPercent, fVATSMoveCameraYPercent, fVATSMoveCameraMaxSpeed, fVATSMoveCameraLimbPercent, fVATSMoveCameraLimbMult, fProjectileMaxDistance, iAimingNumIterations, iArrowInventoryChance, iArrowMaxRefCount, fArrowFakeMass, fProjectileCollisionImpulseScale, fProjectileKnockMultClutter, fProjectileKnockMultProp, fProjectileKnockMultBiped, fProjectileKnockMultTrap, fProjectileKnockMinMass.
- Transferred-file SHA-256 verified on PC before commit (raw CRLF bytes: setting_collection.rs e45e848c…, lib.rs acf1ec21… — both matched VM-side hashes, re-verified in-place in the worktree after copy).
- Pre-commit PC process check (Window 19): tasklist showed NO cargo.exe and NO rustc.exe running — no conflict.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00cb1b20 (fMineExteriorRadiusMult, object 0x00f6074c, bits 0x3f800000 f32 1.0, thunk 0x00d8da40 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~11:20 JST.
