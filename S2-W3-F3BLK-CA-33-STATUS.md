# S2-W3-F3BLK-CA-33 status — f3blk_00ca0000 frontier, thirty-third slice (ledger-S026)

- Lane start: 2026-12-05 11:30 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-32 commit 2856bb1a436a33abb823d963950b5c5896a5e3c8.
- Scope: next 25 initializer rows in VA order starting at exe frontier 0x00cb2de0, target crates/fo3_ui/src/setting_collection.rs (new block THIRTY_THIRD_BLOCK_SETTINGS), header counts 800→825, blocks 32→33, +2 tests. Expected ledger-S026 lines 803–827.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 re-verified this lane. Scripts/output: step2-scratch-ca33/.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 107 passed / 0 failed (CA-32 baseline 105/0 + 2 new tests). A count of 105 = stale-binary signature, never accept.
- Base VERIFIED: PC HEAD == 2856bb1a436a33abb823d963950b5c5896a5e3c8, branch port/s2-w05, tree clean (git status --porcelain empty). Base tree hashes: setting_collection.rs da1e50e3… / lib.rs bf8bf2f1… = CA-32 recorded post-commit hashes.
- FRONTIER VERIFIED in exe: 0x00cb2de0 fCombatGiantCreatureReachMult, object 0x00f609a4, bits 0x40000000 (f32 2.0), thunk 0x00d8dd60 — matches brief exactly.

## Pre-code candidate table (ledger-S026 lines 803–827, all verdicts read this lane from the canonical ledger) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True)

| # | VA | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|
| 1 | 0x00cb2de0 | 0x00f609a4 | fCombatGiantCreatureReachMult | 0x40000000 (f32 2.0) | 0x00d8dd60 | 関数がない未実装 | absent |
| 2 | 0x00cb2e40 | 0x00f609b0 | fCreatureDefaultTurningSpeed | 0x42340000 (f32 45) | 0x00d8dd70 | 関数がない未実装 | absent |
| 3 | 0x00cb2ea0 | 0x00f609bc | iCombatCastDrainMinimumValue | 0x00000001 (i32 1) | 0x00d8dd80 | 関数がない未実装 | absent |
| 4 | 0x00cb2f00 | 0x00f609c8 | fCombatLineOfSightTimer | 0x3e800000 (f32 0.25) | 0x00d8dd90 | 関数がない未実装 | absent |
| 5 | 0x00cb2f60 | 0x00f609d4 | fCombatCollectAlliesTimer | 0x3f800000 (f32 1.0) | 0x00d8dda0 | 関数がない未実装 | absent |
| 6 | 0x00cb2fc0 | 0x00f609e0 | fCombatMonitorBuffsTimer | 0x40400000 (f32 3.0) | 0x00d8ddb0 | 関数がない未実装 | absent |
| 7 | 0x00cb3020 | 0x00f609ec | fCombatInTheWayTimer | 0x3f800000 (f32 1.0) | 0x00d8ddc0 | 関数がない未実装 | absent |
| 8 | 0x00cb3080 | 0x00f609f8 | fCombatBuffStandoffTimer | 0x40400000 (f32 3.0) | 0x00d8ddd0 | 関数がない未実装 | absent |
| 9 | 0x00cb30e0 | 0x00f60a04 | fCombatBuffMaxTimer | 0x40c00000 (f32 6.0) | 0x00d8dde0 | 関数がない未実装 | absent |
| 10 | 0x00cb3140 | 0x00f60a10 | fCombatRangedStandoffTimer | 0x40c00000 (f32 6.0) | 0x00d8ddf0 | 関数がない未実装 | absent |
| 11 | 0x00cb31a0 | 0x00f60a1c | iAICombatMaxAllySummonCount | 0x00000003 (i32 3) | 0x00d8de00 | 関数がない未実装 | absent |
| 12 | 0x00cb3200 | 0x00f60a28 | fAICombatNoAreaEffectAllyDistance | 0x43af0000 (f32 350) | 0x00d8de10 | 関数がない未実装 | absent |
| 13 | 0x00cb3260 | 0x00f60a34 | fAICombatTargetUnreachablePriorityMult | 0x3e800000 (f32 0.25) | 0x00d8de20 | 関数がない未実装 | absent |
| 14 | 0x00cb32c0 | 0x00f60a40 | fAIUpdateMovementRestrictionsDistance | 0x42400000 (f32 48) | 0x00d8de30 | 関数がない未実装 | absent |
| 15 | 0x00cb3320 | 0x00f60a4c | iAICombatRestoreHealthPercentage | 0x0000001e (i32 30) | 0x00d8de40 | 関数がない未実装 | absent |
| 16 | 0x00cb3380 | 0x00f60a58 | iAICombatRestoreMagickaPercentage | 0x0000001e (i32 30) | 0x00d8de50 | 関数がない未実装 | absent |
| 17 | 0x00cb33e0 | 0x00f60a64 | iAICombatRestoreFatiguePercentage | 0x0000001e (i32 30) | 0x00d8de60 | 関数がない未実装 | absent |
| 18 | 0x00cb3440 | 0x00f60a70 | fAIMagicTimer | 0x40400000 (f32 3.0) | 0x00d8de70 | 関数がない未実装 | absent |
| 19 | 0x00cb34a0 | 0x00f60a7c | iAICombatMinDetection | 0xffffffce (i32 -50) | 0x00d8de80 | 関数がない未実装 | absent |
| 20 | 0x00cb3500 | 0x00f60a88 | sActivateNPCCalmed | 0x00dedbf4 (string ptr → "is calmed and cannot respond.") | 0x00d8de90 | 関数がない未実装 | absent |
| 21 | 0x00cb3560 | 0x00f60a94 | sActivateCreatureCalmed | 0x00dedc28 (string ptr → "The creature is calmed and cannot respond.") | 0x00d8dea0 | 関数がない未実装 | absent |
| 22 | 0x00cb35c0 | 0x00f60aa0 | fCombatVulnerabilityMod | 0x3dcccccd (f32 0.1) | 0x00d8deb0 | 関数がない未実装 | absent |
| 23 | 0x00cb3620 | 0x00f60aac | fCombatRelativeDamageMod | 0x42c80000 (f32 100) | 0x00d8dec0 | 関数がない未実装 | absent |
| 24 | 0x00cb3680 | 0x00f60ab8 | fCombatDamageScale | 0x3f000000 (f32 0.5) | 0x00d8ded0 | 関数がない未実装 | absent |
| 25 | 0x00cb36e0 | 0x00f60ac4 | fCombatDistanceMin | 0x43c80000 (f32 400) | 0x00d8dee0 | 関数がない未実装 | absent |

- Exe audit summary: all 25 initializers + frontier share ONE identical 28-instruction normalized signature — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (slot +4 = Register). Object VAs read from each initializer's push AND its thunk, never stride-computed (deltas happened to be uniform 0xc here, but each was read individually). No modernization-layer forwarding thunk in this span. No row stopped. (Ledger line 823 describes row 21's object with a variant class name, but the exe audit shows the identical signature/vtable/thunk shape as all other rows — implemented in the established style like prior variant-labelled rows.)
- Type per row from exe: 17 f32 rows + SIX i32 rows (#3,11,15,16,17,19 — incl. iAICombatMinDetection = -50) + TWO string-pointer rows (#20, #21, 's' prefix; value slot holds a pointer to the default string shown above — same handling as the established sFirstPersonSkeleton precedent: store the pointer bits, assert value_bits only).
- 0x53-gate: every name starts 'f' (0x66), 'i' (0x69) or 's' (0x73) — none equals 0x53, gate branch never taken for all 25 rows.
- Next frontier row (verified in exe, NOT implemented): 0x00cb3740 fCheckPositionFallDistance, object 0x00f60ad0, bits 0x42900000 (f32 72.0), thunk 0x00d8def0.
- AGGREGATE VERIFICATION (before testing): first 800 entries of the new 825-entry aggregate are an EXACT prefix of the CA-32 base array, 825 distinct entries, tail = the 25 new block-33 initializer fns in exe VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits (302 added lines across both files).
- VM VERIFICATION (before transfer): flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — **107 passed, 0 failed** (104 unit incl. 2 new thirty-third-block tests and 825-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-32 was 105/0, +2 as expected — expectation stated above BEFORE running).
- Stage: transfer to PC + commit done.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **f19f8c3593f4b495b9f6ae87445dc3006a2106af** on port/s2-w05, stacked on 2856bb1 (CA-32). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions — identical shape to CA-32). Post-commit tree verified clean, HEAD = f19f8c3.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: THIRTY_THIRD_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 800→825 / 32→33 blocks; lib.rs exports THIRTY_THIRD_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (added-lines grep: ZERO hits; only hex literals are value-bit patterns). Unit tests in established style: thirty_third_block_settings_carry_measured_names_and_value_bits (17 f32 reads + 6 i32 reads: iCombatCastDrainMinimumValue=1, iAICombatMaxAllySummonCount=3, iAICombatRestoreHealthPercentage=30, iAICombatRestoreMagickaPercentage=30, iAICombatRestoreFatiguePercentage=30, iAICombatMinDetection=-50 + 2 string-pointer rows asserted by value_bits) and register_inserts_each_thirty_third_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 825 with thirty-third-block lookup.
- Implemented rows (25, VA order 0x00cb2de0–0x00cb36e0): fCombatGiantCreatureReachMult, fCreatureDefaultTurningSpeed, iCombatCastDrainMinimumValue, fCombatLineOfSightTimer, fCombatCollectAlliesTimer, fCombatMonitorBuffsTimer, fCombatInTheWayTimer, fCombatBuffStandoffTimer, fCombatBuffMaxTimer, fCombatRangedStandoffTimer, iAICombatMaxAllySummonCount, fAICombatNoAreaEffectAllyDistance, fAICombatTargetUnreachablePriorityMult, fAIUpdateMovementRestrictionsDistance, iAICombatRestoreHealthPercentage, iAICombatRestoreMagickaPercentage, iAICombatRestoreFatiguePercentage, fAIMagicTimer, iAICombatMinDetection, sActivateNPCCalmed, sActivateCreatureCalmed, fCombatVulnerabilityMod, fCombatRelativeDamageMod, fCombatDamageScale, fCombatDistanceMin.
- Transferred-file SHA-256 verified on PC before commit (raw CRLF bytes: setting_collection.rs 04c15fc7…, lib.rs 3f7c7a8c… — both matched VM-side hashes, re-verified in-place in the worktree after copy).
- Pre-commit PC process check: NO cargo/rustc process running on the PC, and w05 has NO target directory at all (Test-Path False) — no conflict, proceeded per brief.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00cb3740 (fCheckPositionFallDistance, object 0x00f60ad0, bits 0x42900000 f32 72.0, thunk 0x00d8def0 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~11:36 JST.
