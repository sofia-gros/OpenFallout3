# S2-W3-F3BLK-CA-34 status — f3blk frontier, thirty-fourth slice (ledger-S026)

- Lane start: 2026-12-05 11:34 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-33 commit f19f8c3593f4b495b9f6ae87445dc3006a2106af.
- Scope: next 25 initializer rows in VA order starting at exe frontier 0x00cb3740, target crates/fo3_ui/src/setting_collection.rs (new block THIRTY_FOURTH_BLOCK_SETTINGS), header counts 825→850, blocks 33→34, +2 tests. Expected ledger-S026 lines 828–852.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 to re-verify this lane). Scripts/output: step2-scratch-ca34/.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 109 passed / 0 failed (CA-33 baseline 107/0 + 2 new tests). A count of 107 = stale-binary signature, never accept.
- Base VERIFIED: PC HEAD == f19f8c3593f4b495b9f6ae87445dc3006a2106af, branch port/s2-w05, tree clean (git status --porcelain empty).
- FRONTIER VERIFIED in exe: 0x00cb3740 fCheckPositionFallDistance, object 0x00f60ad0, bits 0x42900000 (f32 72.0), thunk 0x00d8def0 — matches brief exactly. Exe MD5 cca1519163124089e768cfe336c416a5 re-verified this lane.

## Pre-code candidate table (ledger-S026 lines 828–852, all verdicts read this lane from the canonical ledger audit/chunks/ledger-S026.tsv) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True)

| # | VA | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|
| 1 | 0x00cb3740 | 0x00f60ad0 | fCheckPositionFallDistance | 0x42900000 (f32 72.0) | 0x00d8def0 | 関数がない未実装 | absent |
| 2 | 0x00cb37a0 | 0x00f60adc | fAICombatSlopeDifference | 0x42400000 (f32 48) | 0x00d8df00 | 関数がない未実装 | absent |
| 3 | 0x00cb3800 | 0x00f60ae8 | fPhysicsDamage1Mass | 0x41200000 (f32 10) | 0x00d8df10 | 関数がない未実装 | absent |
| 4 | 0x00cb3860 | 0x00f60af4 | fPhysicsDamage2Mass | 0x42480000 (f32 50) | 0x00d8df20 | 関数がない未実装 | absent |
| 5 | 0x00cb38c0 | 0x00f60b00 | fPhysicsDamage3Mass | 0x42c80000 (f32 100) | 0x00d8df30 | 関数がない未実装 | absent |
| 6 | 0x00cb3920 | 0x00f60b0c | fPhysicsDamage1Damage | 0x3f800000 (f32 1.0) | 0x00d8df40 | 関数がない未実装 | absent |
| 7 | 0x00cb3980 | 0x00f60b18 | fPhysicsDamage2Damage | 0x40a00000 (f32 5.0) | 0x00d8df50 | 関数がない未実装 | absent |
| 8 | 0x00cb39e0 | 0x00f60b24 | fPhysicsDamage3Damage | 0x41200000 (f32 10) | 0x00d8df60 | 関数がない未実装 | absent |
| 9 | 0x00cb3a40 | 0x00f60b30 | fPhysicsDamageSpeedBase | 0x3f800000 (f32 1.0) | 0x00d8df70 | 関数がない未実装 | absent |
| 10 | 0x00cb3aa0 | 0x00f60b3c | fPhysicsDamageSpeedMult | 0x38d1b717 (f32 0.0001) | 0x00d8df80 | 関数がない未実装 | absent |
| 11 | 0x00cb3b00 | 0x00f60b48 | fPhysicsDamageSpeedMin | 0x43fa0000 (f32 500) | 0x00d8df90 | 関数がない未実装 | absent |
| 12 | 0x00cb3b60 | 0x00f60b54 | fGetHitPainMult | 0x3fc00000 (f32 1.5) | 0x00d8dfa0 | 関数がない未実装 | absent |
| 13 | 0x00cb3bc0 | 0x00f60b60 | fBeamWidthDefault | 0x40a00000 (f32 5.0) | 0x00d8dfb0 | 関数がない未実装 | absent |
| 14 | 0x00cb3c20 | 0x00f60b6c | iMessIntactLimbDismemberChance | 0x0000004b (i32 75) | 0x00d8dfc0 | 関数がない未実装 | absent |
| 15 | 0x00cb3c80 | 0x00f60b78 | iMessIntactLimbExplodeBonus | 0x00000032 (i32 50) | 0x00d8dfd0 | 関数がない未実装 | absent |
| 16 | 0x00cb3ce0 | 0x00f60b84 | iMessCrippledLimbExplodeBonus | 0x00000032 (i32 50) | 0x00d8dfe0 | 関数がない未実装 | absent |
| 17 | 0x00cb3d40 | 0x00f60b90 | iMessTargetedLimbExplodeBonus | 0x00000032 (i32 50) | 0x00d8dff0 | 関数がない未実装 | absent |
| 18 | 0x00cb3da0 | 0x00f60b9c | iMessTorsoExplodeChance | 0x00000032 (i32 50) | 0x00d8e000 | 関数がない未実装 | absent |
| 19 | 0x00cb3e00 | 0x00f60ba8 | iCombatCrippledTorsoHitStaggerChance | 0x00000032 (i32 50) | 0x00d8e010 | 関数がない未実装 | absent |
| 20 | 0x00cb3e60 | 0x00f60bb4 | iDismemberBloodDecalCount | 0x0000000a (i32 10) | 0x00d8e020 | 関数がない未実装 | absent |
| 21 | 0x00cb3ec0 | 0x00f60bc0 | fExplodeLimbRemovalDelay | 0x3e800000 (f32 0.25) | 0x00d8e030 | 関数がない未実装 | absent |
| 22 | 0x00cb3f20 | 0x00f60bcc | fExplodeLimbRemovalDelayVATS | 0x3e800000 (f32 0.25) | 0x00d8e040 | 関数がない未実装 | absent |
| 23 | 0x00cb3f80 | 0x00f60bd8 | fBloodSplatterDuration | 0x40a00000 (f32 5.0) | 0x00d8e050 | 関数がない未実装 | absent |
| 24 | 0x00cb3fe0 | 0x00f60be4 | fBloodSplatterFadeStart | 0x3f4ccccd (f32 0.8) | 0x00d8e060 | 関数がない未実装 | absent |
| 25 | 0x00cb4040 | 0x00f60bf0 | fBloodSplatterMinSize | 0x3ccccccd (f32 0.025) | 0x00d8e070 | 関数がない未実装 | absent |

- Exe audit summary: all 25 initializers + frontier share ONE identical 28-instruction normalized signature — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (slot +4 = Register). Object VAs read from each initializer's push AND its thunk, never stride-computed (deltas happened to be uniform 0xc here, but each was read individually). No modernization-layer row / forwarding thunk in this span. No row stopped.
- Type per row from exe: 18 f32 rows + SEVEN i32 rows (#14–20). NO string-pointer rows in this span.
- 0x53-gate: every name starts 'f' (0x66) or 'i' (0x69) — none equals 0x53, gate branch never taken for all 25 rows.
- Next frontier row (verified in exe, NOT implemented): 0x00cb40a0 fBloodSplatterMaxSize, object 0x00f60bfc, bits 0x3e000000 (f32 0.125), thunk 0x00d8e080.
- AGGREGATE VERIFICATION (before testing): first 825 entries of the new 850-entry aggregate are an EXACT prefix of the CA-33 base array, 850 distinct entries, tail = the 25 new block-34 initializer fns in exe VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits (302 added lines across both files).
- VM VERIFICATION (before transfer): flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — **109 passed, 0 failed** (106 unit incl. 2 new thirty-fourth-block tests and 850-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-33 was 107/0, +2 as expected — expectation stated above BEFORE running).
- Stage: transfer to PC + commit done.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **9eea69e12edc434371c83c80e9fca28d88297deb** on port/s2-w05, stacked on f19f8c3 (CA-33). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions — identical shape to CA-33). Post-commit tree verified clean, HEAD = 9eea69e.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: THIRTY_FOURTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 825→850 / 33→34 blocks; lib.rs exports THIRTY_FOURTH_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (added-lines grep: ZERO hits; only hex literals are value-bit patterns). Unit tests in established style: thirty_fourth_block_settings_carry_measured_names_and_value_bits (18 f32 reads + 7 i32 reads: iMessIntactLimbDismemberChance=75, iMessIntactLimbExplodeBonus=50, iMessCrippledLimbExplodeBonus=50, iMessTargetedLimbExplodeBonus=50, iMessTorsoExplodeChance=50, iCombatCrippledTorsoHitStaggerChance=50, iDismemberBloodDecalCount=10) and register_inserts_each_thirty_fourth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 850 with thirty-fourth-block lookup.
- Implemented rows (25, VA order 0x00cb3740–0x00cb4040): fCheckPositionFallDistance, fAICombatSlopeDifference, fPhysicsDamage1Mass, fPhysicsDamage2Mass, fPhysicsDamage3Mass, fPhysicsDamage1Damage, fPhysicsDamage2Damage, fPhysicsDamage3Damage, fPhysicsDamageSpeedBase, fPhysicsDamageSpeedMult, fPhysicsDamageSpeedMin, fGetHitPainMult, fBeamWidthDefault, iMessIntactLimbDismemberChance, iMessIntactLimbExplodeBonus, iMessCrippledLimbExplodeBonus, iMessTargetedLimbExplodeBonus, iMessTorsoExplodeChance, iCombatCrippledTorsoHitStaggerChance, iDismemberBloodDecalCount, fExplodeLimbRemovalDelay, fExplodeLimbRemovalDelayVATS, fBloodSplatterDuration, fBloodSplatterFadeStart, fBloodSplatterMinSize.
- Transferred-file SHA-256 verified on PC before commit (raw CRLF bytes: setting_collection.rs ab2ca2b4…, lib.rs 9b7ae951… — both matched VM-side hashes, re-verified in-place in the worktree after copy).
- Pre-commit PC process check: NO cargo/rustc process running on the PC, and w05 has NO target directory at all (Test-Path False) — no conflict, proceeded per brief.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00cb40a0 (fBloodSplatterMaxSize, object 0x00f60bfc, bits 0x3e000000 f32 0.125, thunk 0x00d8e080 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~11:47 JST.
